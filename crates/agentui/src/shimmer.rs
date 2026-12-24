//! agentui's `shimmer` utility (shadcn's `@utility shimmer`: a running
//! trace's title, an uploading attachment's name, a running message
//! divider), for the components generated from agentui's React source
//!.
//!
//! agentui draws its text with a gradient clipped to the glyphs: the text's
//! own color, and a band of `--shimmer-color` (the text's color, its OKLCH
//! lightness moved away from the page's) that sweeps across from left to
//! right every 2 s, linearly, forever; `motion-reduce:shimmer-none` stops
//! it. nsh has no gradient clipped to text, so the band is nsh's native
//! shader effect over what the text draws: the same colors, positions and
//! cadence, computed per pixel from the glyph's own color. The platform
//! skips hidden shaders. An endless native animation moves the band, with
//! a short rest outside the glyphs so pending GPU frames can drain.
//!
//! The generated components call this module; apps do not need to.

use std::time::Duration;

use crate::components::clamp::ClampScroll;
use nsh_core::prelude::*;
use nsh_core::shader::Shader;

/// The band: `--_spread` is `3ch + 40px` (`spread`, in points), the
/// gradient `background-size: calc(200% + 2 * spread)` sweeping from
/// `background-position: 100%` to `0`, its stops the base at `±spread`, a
/// half mix at `±spread / 2` and the highlight at the center: a weight
/// falling linearly from 1 at the center to 0 at `spread`. The highlight is
/// agentui's `--shimmer-color`: in light, `l - 0.35`, or `l + 0.4` for ink
/// darker than 0.3; in dark, `l + 0.3`, or `l - 0.45` for ink lighter than
/// 0.8 (`round(up, ..)` of each formula), clamped, the hue and chroma kept.
const SOURCE: &str = r#"
struct Uniforms { on: f32, dark: f32, spread: f32 }

fn to_linear(c: vec3f) -> vec3f {
  return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

fn to_srgb(c: vec3f) -> vec3f {
  let x = clamp(c, vec3f(0.0), vec3f(1.0));
  return select(1.055 * pow(x, vec3f(1.0 / 2.4)) - 0.055, x * 12.92, x <= vec3f(0.0031308));
}

fn oklab(c: vec3f) -> vec3f {
  let l = to_linear(c);
  let lms = vec3f(
    0.4122214708 * l.r + 0.5363325363 * l.g + 0.0514459929 * l.b,
    0.2119034982 * l.r + 0.6806995451 * l.g + 0.1073969566 * l.b,
    0.0883024619 * l.r + 0.2817188376 * l.g + 0.6299787005 * l.b,
  );
  let q = sign(lms) * pow(abs(lms), vec3f(1.0 / 3.0));
  return vec3f(
    0.2104542553 * q.x + 0.7936177850 * q.y - 0.0040720468 * q.z,
    1.9779984951 * q.x - 2.4285922050 * q.y + 0.4505937099 * q.z,
    0.0259040371 * q.x + 0.7827717662 * q.y - 0.8086757660 * q.z,
  );
}

fn from_oklab(lab: vec3f) -> vec3f {
  let q = vec3f(
    lab.x + 0.3963377774 * lab.y + 0.2158037573 * lab.z,
    lab.x - 0.1055613458 * lab.y - 0.0638541728 * lab.z,
    lab.x - 0.0894841775 * lab.y - 1.2914855480 * lab.z,
  );
  let lms = q * q * q;
  return to_srgb(vec3f(
    4.0767416621 * lms.x - 3.3077115913 * lms.y + 0.2309699292 * lms.z,
    -1.2684380046 * lms.x + 2.6097574011 * lms.y - 0.3413193965 * lms.z,
    -0.0041960863 * lms.x - 0.7034186147 * lms.y + 1.7076147010 * lms.z,
  ));
}

fn shade(uv: vec2f) -> vec4f {
  let ink = sample_content(uv);
  if (uniforms.on < 0.5 || ink.a <= 0.0) {
    return ink;
  }
  let lab = oklab(ink.rgb);
  var l = lab.x;
  if (uniforms.dark > 0.5) {
    l = select(l + 0.3, l - 0.45, l > 0.8);
  } else {
    l = select(l - 0.35, l + 0.4, l <= 0.3);
  }
  let highlight = from_oklab(vec3f(clamp(l, 0.0, 1.0), lab.y, lab.z));
  let w = max(nsh.size.x, 1.0);
  let s = uniforms.spread;
  let center = -s + nsh.progress * (w + 2.0 * s);
  let weight = max(0.0, 1.0 - abs(uv.x * w - center) / max(s, 1.0));
  return vec4f(mix(ink.rgb, highlight, weight), ink.a);
}
"#;

thread_local! {
    static PROGRAM: Option<Shader> = Shader::compile(SOURCE).ok();
}

/// agentui's shimmer duration (`--shimmer-duration`, 2 s).
const PERIOD_MS: f32 = 2000.0;
// A changing shader slot still schedules a macOS draw callback. Reserve a
// common quiet interval even when several labels mount at different times.
const REST_MS: f32 = 600.0;

/// Follow message scrollers immediately. Periodically remeasure too, since
/// ancestor reflow can change the page position without changing local layout.
fn in_view(
    label: ElementRef,
    layout: Signal<u64>,
    enabled: impl Fn() -> bool + Copy + 'static,
) -> Signal<bool> {
    let visible = signal(false);
    let around = use_context::<ClampScroll>();
    let owner = nsh_core::element::desktop::current_window();
    effect(move || {
        if !enabled() {
            visible.set(false);
            return;
        }
        let _ = layout.get();
        // Measurement.page starts at the content origin of this window.
        let size = owner
            .state()
            .map_or_else(window, |state| state.content_bounds.size);
        let screen = Bounds::new(Point::default(), size);
        if let Some(scroller) = around {
            let _ = scroller.offset.get();
        }
        let task = spawn(async move {
            loop {
                // Queue both reads before awaiting so they share one layout.
                let frame = label.measure();
                let scroller = around.map(|sc| sc.viewport.measure());
                let viewport = match scroller {
                    Some(area) => area.await.map_or_else(Bounds::default, |m| {
                        screen.intersect(&Bounds::new(m.page, m.frame.size))
                    }),
                    None => screen,
                };
                let shown = frame.await.is_some_and(|m| {
                    !viewport
                        .intersect(&Bounds::new(m.page, m.frame.size))
                        .is_empty()
                });
                if shown != visible.get_untracked() {
                    visible.set(shown);
                }
                timer(Duration::from_millis(500)).await;
            }
        });
        cleanup(move || task.cancel());
    });
    visible
}

/// `content` (a text) with agentui's shimmer over it while `on` holds and
/// motion is not reduced; `size` is its text size in points (`ch` of
/// `3ch + 40px`, about half of it). Where the platform has no shaders, the
/// text as it is.
pub fn shimmer(
    on: impl Fn() -> bool + Copy + 'static,
    size: f32,
    content: impl IntoElement,
) -> AnyElement {
    let program = PROGRAM.with(|p| p.clone());
    let Some(program) = program.filter(|_| shaders_available()) else {
        return content.into_element();
    };
    let label = element_ref();
    let enabled = move || {
        on() && !reduce_motion() && lifecycle() != nsh_core::platform::Lifecycle::Background
    };
    let layout = signal(0u64);
    let visible = in_view(label, layout, enabled);
    let active = move || enabled() && visible.get();
    let elapsed = animated_value(0.0);
    let phase = animated_value(0.0);
    // Hold the bound slot constant during the rest. The graph still ticks,
    // but nsh-engine only dirties a shader when the slot actually changes.
    let progress = elapsed
        .add(&phase)
        .modulo(PERIOD_MS)
        .interpolate(&[0.0, REST_MS, PERIOD_MS], &[0.0, 0.0, 1.0]);
    effect(move || {
        if active() {
            phase.set((nsh_core::time::unix_ms() % f64::from(PERIOD_MS)) as f32);
            let sweep =
                Animation::timing(&elapsed, PERIOD_MS, Timing::new(PERIOD_MS, Easing::Linear))
                    .looped(None);
            drop(sweep.start());
            cleanup(move || {
                sweep.reset();
                phase.set(0.0);
            });
        }
    });
    // Workaround for nsh-core 0.8.1 Core::retag (src/core/mod.rs:4717-4727),
    // which omits `node.shader = fresh.shader` when retagging a component's
    // root element to ShaderEffect, silently dropping the shader and logging
    // "shader props are a `<Shader>`'s". Wrapping in a view ensures
    // shader_effect() is never a component's root.
    view()
        .element_ref(&label)
        .on_layout(move |_: &Bounds<Points>| layout.update(|n| *n += 1))
        .min_w_0()
        .child(
            shader_effect()
                .min_w_0()
                .source(program)
                .uniform("on", move || if active() { 1.0f32 } else { 0.0 })
                .uniform("dark", move || if dark() { 1.0f32 } else { 0.0 })
                .uniform("spread", 3.0 * size * 0.5 + 40.0)
                .animated_progress(&progress)
                .paused(move || !active())
                .child(content),
        )
        .into_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_band_is_a_valid_shader() {
        // The checks nsh runs before any platform sees it (naga's validation).
        let compiled = super::Shader::compile(super::SOURCE);
        assert!(compiled.is_ok(), "{:?}", compiled.err().map(|e| e.message));
    }

    #[test]
    fn shimmer_does_not_request_continuous_shader_draws() {
        let shader = super::Shader::compile(super::SOURCE).unwrap();
        assert!(!shader.animated());
    }
}

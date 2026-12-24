//! Typed forms of the class patterns the TSX library repeats
//! (docs/porting-rust.md, "Classes"). Each is named after what it does and
//! says the classes it stands for.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::theme::{color, number};

/// `rounded-(--radius-<name>)`: a radius of the ladder, following the
/// theme.
pub fn radius(token: fn() -> f32) -> impl Fn() -> Length + Copy + 'static {
    move || Length::from(px(token()))
}

/// `rounded-(--radius-lg)`.
pub fn radius_lg() -> impl Fn() -> Length + Copy + 'static {
    radius(number::radius_lg)
}

/// `rounded-(--radius-md)`.
pub fn radius_md() -> impl Fn() -> Length + Copy + 'static {
    radius(number::radius_md)
}

/// `rounded-(--radius-sm)`.
pub fn radius_sm() -> impl Fn() -> Length + Copy + 'static {
    radius(number::radius_sm)
}

/// `rounded-(--radius-xs)`.
pub fn radius_xs() -> impl Fn() -> Length + Copy + 'static {
    radius(number::radius_xs)
}

/// `focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50`:
/// the keyboard's focus ring of a control with a border.
pub fn focus_ring(s: StyleRefinement) -> StyleRefinement {
    s.border_color(color::ring)
        .ring(px(3.0))
        .ring_color(|| color::ring().opacity(0.5))
}

/// `focus-visible:ring-3 focus-visible:ring-ring/50`: the focus ring of a
/// part without a border (a link).
pub fn focus_ring_only(s: StyleRefinement) -> StyleRefinement {
    s.ring(px(3.0)).ring_color(|| color::ring().opacity(0.5))
}

/// A test id the app gives a component for one of its parts (TSX: the
/// `testID` a component passes to an inner element, not its root). Read
/// once, as TSX test ids are fixed.
pub trait PartTestId: Sized {
    /// Sets `id` as its test id when there is one.
    fn part_test_id(self, id: Prop<Option<SharedString>>) -> Self;
}

macro_rules! part_test_id {
    ($($ty:ty: $trait:path),* $(,)?) => {$(
        impl PartTestId for $ty {
            fn part_test_id(self, id: Prop<Option<SharedString>>) -> Self {
                match untracked(|| id.get()) {
                    Some(id) => <$ty as $trait>::test_id(self, &id),
                    None => self,
                }
            }
        }
    )*};
}

part_test_id! {
    View: Interactive,
    nsh_base::ButtonElement: ComponentBuilder,
    nsh_base::LinkElement: ComponentBuilder,
    nsh_base::AccordionTriggerElement: ComponentBuilder,
    nsh_base::TableElement: ComponentBuilder,
    nsh_base::OtpInputElement: ComponentBuilder,
    nsh_base::CarouselContentElement: ComponentBuilder,
    nsh_base::CommandElement: ComponentBuilder,
    crate::ui::TextElement: ComponentBuilder,
    Scroll: Interactive,
}

/// agentui's `shadow-rule` (`inset 0 -1px var(--border)`): a hairline rule
/// along the bottom, inside the box, in the theme's border color (read in a
/// binding: it follows the theme).
pub fn shadow_rule() -> Vec<nsh_core::BoxShadow> {
    vec![nsh_core::BoxShadow {
        offset_x: px(0.0),
        offset_y: px(-1.0),
        blur: px(0.0),
        spread: px(0.0),
        color: {
            let c = crate::theme::color::border();
            (if dark() { c.dark } else { c.light }).into()
        },
        inset: true,
    }]
}

/// `justify-items-<x>` (`place-items-<x>`'s inline half): where a grid's
/// items sit in their columns, `"start"`, `"end"`, `"center"` or
/// `"stretch"`. nsh has no typed method for it, so it is an inline style
/// (React Native's `style`), made only when the value changes.
pub fn justify_items(place: &'static str) -> nsh_core::element::Style {
    match nsh_core::StyleKey::JustifyItems.parse_value(nsh_core::StyleValue::Str(place)) {
        Ok(value) => {
            nsh_core::element::Style::default().with(nsh_core::StyleKey::JustifyItems, value)
        }
        Err(_) => nsh_core::element::Style::default(),
    }
}

/// agentui's `animate-wait-in` (its `wait-in` keyframes: from opacity 0,
/// over `--motion-fade` on `--ease-ui`, after `--motion-wait`, unseen while
/// it waits): something that may be gone at once (a loading placeholder)
/// shows only if it is still there after the wait, so a quick load never
/// flashes it. nsh has no fade-in keyframes: the element is transparent
/// from its first frame and, once the wait is over, its opacity goes to 1
/// by a native transition. Reduced motion (agentui's `--motion-fade: 0s`):
/// the same wait, then at once. Made once per element (a static style
/// function: its state and its timer are the element's).
pub fn wait_in() -> impl Fn(StyleRefinement) -> StyleRefinement + 'static {
    use crate::theme::{ease, motion};
    let shown = signal(false);
    set_timeout(
        std::time::Duration::from_millis(motion::WAIT as u64),
        move || shown.set(true),
    );
    move |s| {
        let [x1, y1, x2, y2] = ease::UI;
        s.transition_opacity()
            .duration(if reduce_motion() { 0.0 } else { motion::FADE })
            .ease_bezier(x1, y1, x2, y2)
            .opacity(if shown.get() { 1.0 } else { 0.0 })
    }
}

/// agentui's `--dialog-safe-top` plus `points` (a screen-filling dialog's
/// close button, `top-[calc(var(--dialog-safe-top)+--spacing(2))]`): the
/// status band's height (the safe area's top) and the points.
pub fn safe_top_plus(points: f32) -> impl Fn() -> Length + Copy + 'static {
    move || px(safe_area().top.0 + points).into()
}

/// agentui's `pb-safe-or-<n>` (`padding-bottom: max(<n>, the safe area's
/// bottom)`): `points`, or the home indicator's inset where it is larger and
/// not under the keyboard the dialog stands on.
pub fn pb_safe_or(points: f32) -> impl Fn() -> Length + Copy + 'static {
    let raised = use_context::<crate::popup::OnKeyboard>();
    move || {
        if raised.is_some_and(|r| r.0.get()) {
            px(points).into()
        } else {
            px(safe_area().bottom.0.max(points)).into()
        }
    }
}

/// CSS's relative color `oklch(from <base> <l> calc(c * <chroma>) h)`
/// (agentui's tinted bubble): the base's hue, the given lightness and its
/// chroma scaled, in each appearance.
pub fn oklch_from(base: AdaptiveColor, l: f32, chroma: f32) -> AdaptiveColor {
    let one = |c: Hsla| -> Hsla {
        let rgb = c.to_rgb();
        let (_, a, b) = oklab(rgb.r, rgb.g, rgb.b);
        let (a, b) = (a * chroma, b * chroma);
        let (r, g, bl) = from_oklab(l, a, b);
        Hsla::from(Rgba {
            r,
            g,
            b: bl,
            a: rgb.a,
        })
    };
    AdaptiveColor {
        light: one(base.light),
        dark: one(base.dark),
    }
}

/// CSS's `color-mix(in oklch, <a>, <b> <share>)` (a hover a step towards
/// the text): `share` of `b`, in each appearance.
pub fn mix(a: AdaptiveColor, b: AdaptiveColor, share: f32) -> AdaptiveColor {
    AdaptiveColor {
        light: b.light.mix_oklab(a.light, share),
        dark: b.dark.mix_oklab(a.dark, share),
    }
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// sRGB → OKLab (Björn Ottosson's matrices, as CSS Color 4).
fn oklab(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (r, g, b) = (to_linear(r), to_linear(g), to_linear(b));
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    (
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    )
}

/// OKLab → sRGB, clamped.
fn from_oklab(l: f32, a: f32, b: f32) -> (f32, f32, f32) {
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    (
        to_srgb(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
        to_srgb(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_),
        to_srgb(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
    )
}

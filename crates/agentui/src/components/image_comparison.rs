//! ImageComparison: agentui's `src/components/image-comparison.tsx`, written
//! by hand: two
//! images over each other, a line between them dragged to see what changed.
//! agentui clips the image before with `clipPath` and reads its pointer
//! against `getBoundingClientRect`; here the image before is in a view as
//! wide as the line is far, clipping it, and the divider is the touch
//! responder (the mouse's too), its finger read in its own box. The images'
//! shapes come from their loads (`naturalWidth`), or nsh's image size where
//! a host reports no load.
// tsx2rs-override: src/components/image-comparison.tsx#ImageComparison
// source-sha256: 28f9f49d2d5462c3a176847be5c4b85b756610fcb0b7728d4834694b9b5525dd
// source-rev: 00d0a93

use std::collections::HashMap;

use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, Cursor, LineHeight, TouchEvent, TouchPhase,
    element::{Idiom, ImageSrc, ResizeMode},
    prelude::*,
};

use crate::{
    theme::{color, number},
    ui::icon::{IconName, glyph_stroked},
};

/// agentui's `ComparedImage`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComparedImage {
    /// Its `src`.
    pub src: SharedString,
    /// Its `alt`: what it shows, for those who do not see it.
    pub alt: SharedString,
}

/// agentui's `ImageComparisonLabels`: each agentui's default unless given.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ImageComparisonLabels {
    /// Its `before` ("Before").
    #[prop(default = ImageComparisonLabels::default().before)]
    pub before: SharedString,
    /// Its `after` ("After").
    #[prop(default = ImageComparisonLabels::default().after)]
    pub after: SharedString,
    /// Its `divider`: the line between them, a slider ("Before and after").
    #[prop(default = ImageComparisonLabels::default().divider)]
    pub divider: SharedString,
    /// Its `position`: where the line is, for a screen reader ("40%").
    #[prop(default = ImageComparisonLabels::default().position)]
    pub position: crate::func::Func<dyn Fn(f64) -> SharedString>,
}

impl Default for ImageComparisonLabels {
    fn default() -> Self {
        Self {
            before: "Before".into(),
            after: "After".into(),
            divider: "Before and after".into(),
            position: crate::func::Func(std::rc::Rc::new(|percent: f64| {
                SharedString::from(format!("{percent}%"))
            }) as std::rc::Rc<dyn Fn(f64) -> SharedString>),
        }
    }
}

/// The props of [`ImageComparison`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageComparisonProps {
    /// agentui's `before`: on the left.
    #[prop(default)]
    pub before: Prop<ComparedImage>,
    /// agentui's `after`: on the right.
    #[prop(default)]
    pub after: Prop<ComparedImage>,
    /// agentui's `position`: where the line is, from the left, in percent;
    /// the app's to keep.
    pub position: Prop<Option<f64>>,
    /// agentui's `defaultPosition` (50).
    #[prop(default = 50.0)]
    pub default_position: Prop<f64>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<ImageComparisonLabels>,
    /// The line's place as a screen reader says it, over `labels.position`
    /// (port-only: a TSX caller cannot give a function label, its face
    /// says it).
    pub position_label: Prop<Option<SharedString>>,
    /// agentui's `className`, on its root.
    pub class: Prop<Option<SharedString>>,
}

/// The events of an [`ImageComparison`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageComparisonEvent {
    /// The line was moved (`onPositionChange`).
    #[args(position)]
    PositionChange(f64),
}

fn clamp(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        50.0
    }
}

/// The size of an inline SVG (`data:image/svg+xml,...`, percent-encoded),
/// as the host reports it for `onLoad` and `Image.getSize`, read here
/// without a round trip to the host.
pub(crate) fn inline_svg_size(src: &str) -> Option<(f64, f64)> {
    let (head, body) = src.strip_prefix("data:image/svg+xml")?.split_once(',')?;
    if head.contains(";base64") {
        return None;
    }
    let bytes = body.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| (b as char).to_digit(16);
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                (Some(a), Some(b)) => {
                    out.push((a * 16 + b) as u8);
                    i += 3;
                    continue;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    let size = nsh_core::svg::reported_size(nsh_core::svg::size(&out).ok()?);
    Some((f64::from(size.width.0), f64::from(size.height.0)))
}

/// A finger's move sideways less than this may be the start of a scroll.
const SLOP: f32 = 4.0;

/// agentui's `neutral-900` at 60%: the labels' ink, the same in both themes
/// as the images are.
fn label_ink() -> Hsla {
    Hsla::from(Rgba {
        r: 23.0 / 255.0,
        g: 23.0 / 255.0,
        b: 23.0 / 255.0,
        a: 0.6,
    })
}

/// agentui's `ComparisonLabel`: "Before", "After" on the images, white on a
/// translucent ink.
fn comparison_label(
    text_of: impl Fn() -> SharedString + 'static,
    id: &str,
    start: bool,
) -> impl IntoElement {
    text(text_of)
        .map(|t| {
            if start {
                t.left(px(8.0))
            } else {
                t.right(px(8.0))
            }
        })
        .test_id(id)
        .absolute()
        .top(px(8.0))
        .px_2()
        .pointer_events(PointerEvents::None)
        .font_weight(FontWeight::MEDIUM)
        .style_with(|s| {
            s.rounded(px(number::radius_sm()))
                .bg(label_ink())
                .text_color(Hsla::white())
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(20.0)))
        })
}

/// agentui's `ImageComparison`: two images over each other, the one before
/// on the left, the one after on the right, each fitted to the frame at its
/// own shape. The line is a slider: the arrow keys move it 5%, Home and End
/// to either side; dragged anywhere on the images, or, with a finger, moved
/// sideways or by a tap (swiped up or down, the page scrolls).
#[component]
pub fn ImageComparison(
    props: ImageComparisonProps,
    cx: Scope<ImageComparisonEvent>,
) -> impl IntoElement {
    let labels = move || props.labels.get();
    let own = signal(untracked(|| props.default_position.get()));
    let position = computed(move || clamp(props.position.get().unwrap_or_else(|| own.get())));
    let set = move |next: f64| {
        let value = clamp(next);
        // Kept here too; where the app keeps it, its own shows.
        own.set(value);
        cx.emit(ImageComparisonEvent::PositionChange(value));
    };
    let phone = matches!(idiom(), Idiom::Phone);

    // Each image's width over its height, once known, by its address.
    let ratios = signal(HashMap::<SharedString, f64>::new());
    let learn = move |src: SharedString, width: f64, height: f64| {
        // An SVG with only a viewBox has no shape of its own: the frame's.
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let ratio = width / height;
        if ratios.with_untracked(|r| r.get(&src) != Some(&ratio)) {
            ratios.update(|r| {
                r.insert(src, ratio);
            });
        }
    };
    effect(move || {
        for src in [
            props.before.with(|i| i.src.clone()),
            props.after.with(|i| i.src.clone()),
        ] {
            if src.is_empty() || ratios.with_untracked(|r| r.contains_key(&src)) {
                continue;
            }
            if let Some((w, h)) = inline_svg_size(&src) {
                learn(src, w, h);
                continue;
            }
            let answer = image_size(src.to_string());
            spawn(async move {
                if let Ok(size) = answer.await {
                    learn(src, f64::from(size.width.0), f64::from(size.height.0));
                }
            });
        }
    });

    // The frame's room, and the box both images fit in: as wide as the
    // wider, as tall as the taller (agentui's `stage`), else the room.
    let room = signal(Size::<Points>::default());
    let stage = computed(move || {
        let r = room.get();
        let (w, h) = (f64::from(r.width.0), f64::from(r.height.0));
        let shapes = ratios.with(|m| {
            (
                props.before.with(|i| m.get(&i.src).copied()),
                props.after.with(|i| m.get(&i.src).copied()),
            )
        });
        match shapes {
            (Some(a), Some(b)) => (w.min(h * a.max(b)), h.min(w / a.min(b))),
            _ => (w, h),
        }
    });
    let width = move || stage.get().0 as f32;
    let height = move || stage.get().1 as f32;
    let at = move |x: f32| set(f64::from(x) / f64::from(width().max(1.0)) * 100.0);

    let picture = move |image_of: Prop<ComparedImage>| {
        image(move || ImageSrc::from(image_of.with(|i| i.src.clone())))
            .label(move || image_of.with(|i| i.alt.clone()))
            .object_fit(ResizeMode::Contain)
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .style_with(move |s| {
                s.w(px(width()))
                    .h(px(height()))
                    .rounded(px(number::radius_md()))
            })
            .on_load(move |size: &Size<DevicePixels>| {
                learn(
                    image_of.with_untracked(|i| i.src.clone()),
                    f64::from(size.width.0),
                    f64::from(size.height.0),
                )
            })
    };

    // Where a finger went down, until it moves sideways (or lifts); a
    // mouse's drag starts where it went down.
    let finger = stored(None::<Point<Points>>);
    let grant_x = stored(0.0f32);
    // agentui's keys: the arrows move it 5%, Home and End to either side;
    // bound while the divider has the focus (nsh's keymap).
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            for (key, by) in [("left", -5.0), ("down", -5.0), ("right", 5.0), ("up", 5.0)] {
                on_key_with(key, keys, move |_| set(position.get_untracked() + by));
            }
            on_key_with("home", keys, move |_| set(0.0));
            on_key_with("end", keys, move |_| set(100.0));
        });
    });
    let action = |name: &str| AccessibilityActionDef {
        name: name.into(),
        label: None,
    };
    let divider = view()
        .test_id(if phone {
            "comparison-touch"
        } else {
            "comparison-divider"
        })
        .absolute()
        .inset_0()
        .group()
        .focusable(true)
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(move || labels().divider)
        .accessibility_value(move || {
            let now = position.get().round();
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(100.0),
                now: Some(now as f32),
                text: Some(
                    props
                        .position_label
                        .get()
                        .unwrap_or_else(|| (labels().position)(now))
                        .to_string()
                        .into(),
                ),
            })
        })
        .accessibility_actions(vec![action("increment"), action("decrement")])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => set(position.get_untracked() + 5.0),
            "decrement" => set(position.get_untracked() - 5.0),
            _ => {}
        })
        .outline_none()
        .cursor(Cursor::ColResize)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .map(|v| {
            if phone {
                // Not yet on the finger's start: it may be the page's scroll.
                // Moved sideways past the slop, more than down, it is ours.
                v.on_touch(move |t: &TouchEvent| {
                    let Some(p) = t.points.iter().find(|p| p.changed) else {
                        return;
                    };
                    match t.phase {
                        TouchPhase::Start => {
                            finger.replace(Some(p.location));
                        }
                        // A tap puts it there.
                        TouchPhase::End => {
                            if finger.get().is_some() {
                                at(p.location.x.0);
                            }
                            finger.replace(None);
                        }
                        TouchPhase::Cancel => {
                            finger.replace(None);
                        }
                        TouchPhase::Move => {
                            if let Some(from) = finger.get() {
                                let (dx, dy) = (
                                    (p.location.x.0 - from.x.0).abs(),
                                    (p.location.y.0 - from.y.0).abs(),
                                );
                                // Swiped up or down: the page's, never a tap.
                                if dy >= SLOP && dy >= dx {
                                    finger.replace(None);
                                }
                            }
                        }
                    }
                })
                .claim_touches(TouchClaim::on_move().ask(
                    move |r: &ClaimRequest| {
                        let d = r.event.gesture.delta;
                        let (dx, dy) = (d.x.0.abs(), d.y.0.abs());
                        if dx >= SLOP && dx > dy {
                            r.claim();
                        }
                    },
                ))
            } else {
                v.claim_touches(TouchClaim::on_start())
            }
        })
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| {
            finger.replace(None);
            let x = e.location.x.0 - e.gesture.delta.x.0;
            grant_x.replace(x);
            at(e.location.x.0);
        })
        .on_responder_move(move |e: &ResponderEvent| at(grant_x.get() + e.gesture.delta.x.0))
        .on_responder_release(|_: &ResponderEvent| {})
        .on_responder_terminate(|_: &ResponderEvent| {})
        .child(
            // The page colour follows the theme; a hairline keeps the line
            // distinct from images in either theme.
            view()
                .accessible(false)
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w_0p5()
                .translate_x(relative(-0.5))
                .left(move || Length::from(relative((position.get() / 100.0) as f32)))
                .style_with(|s| {
                    s.bg(color::background())
                        .ring(px(1.0))
                        .ring_color(|| color::foreground().opacity(0.1))
                })
                .child(
                    // A grip, to show it can be dragged; ringed when focused.
                    view()
                        .test_id("comparison-handle")
                        .absolute()
                        .top(relative(0.5))
                        .left(relative(0.5))
                        .translate_x(relative(-0.5))
                        .translate_y(relative(-0.5))
                        .size_7()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .style_with(|s| {
                            s.bg(color::background())
                                .text_color(color::muted_foreground())
                                .shadow(crate::theme::shadow::FLOAT.layers())
                        })
                        .group_focus_visible(crate::style::focus_ring_only)
                        .child(
                            glyph_stroked(|| IconName::DragDropVertical, None, "2").size(px(14.0)),
                        ),
                ),
        );

    view()
        .relative()
        .flex_1()
        .h_full()
        .min_h_32()
        .w_full()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .p_3()
        .app_class(props.class)
        .child(
            view()
                .test_id("comparison-room")
                .flex_1()
                .w_full()
                .items_center()
                .justify_center()
                .on_layout(move |b: &Bounds<Points>| room.set(b.size))
                .child(
                    view()
                        .test_id("comparison-stage")
                        .relative()
                        .style_with(move |s| s.w(px(width())).h(px(height())))
                        .child(picture(props.after))
                        .child(
                            // The image before, cut where the line is.
                            view()
                                .test_id("comparison-clip")
                                .absolute()
                                .left(px(0.0))
                                .top(px(0.0))
                                .bottom(px(0.0))
                                .overflow_hidden()
                                .style_with(move |s| {
                                    s.w(px(width() * (position.get() / 100.0) as f32))
                                })
                                .child(picture(props.before)),
                        )
                        .child(comparison_label(
                            move || labels().before,
                            "comparison-before-label",
                            true,
                        ))
                        .child(comparison_label(
                            move || labels().after,
                            "comparison-after-label",
                            false,
                        ))
                        .child(divider),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inline_svg_has_its_own_size() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="900"><rect width="100%" height="100%"/></svg>"#;
        let encoded: String = svg
            .bytes()
            .map(|b| match b {
                b'<' | b'>' | b'"' | b' ' | b'%' | b'#' => format!("%{b:02X}"),
                _ => (b as char).to_string(),
            })
            .collect();
        assert_eq!(
            inline_svg_size(&format!("data:image/svg+xml,{encoded}")),
            Some((600.0, 900.0))
        );
        assert_eq!(inline_svg_size("https://example.com/a.png"), None);
        assert_eq!(clamp(140.0), 100.0);
        assert_eq!(clamp(f64::NAN), 50.0);
    }
}

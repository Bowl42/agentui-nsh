//! ComposerShelf, ComposerShelfBar, ComposerShelfTab: agentui's muted cards
//! tucked 16 points under the composer's top edge, 8 points narrower each side
//! (`src/components/composer.tsx#ComposerShelf`, `#ComposerShelfBar`,
//! `#ComposerShelfTab`).
// tsx2rs-override: src/components/composer.tsx#ComposerShelf
// source-sha256: 5fd8585c997b3c7f8aa3f51bdf8f1ef8a3c5b4fee27e65ec3f07cbad385b778b
// source-rev: af666c4
// tsx2rs-override: src/components/composer.tsx#ComposerShelfBar
// source-sha256: 15d2d03960dc9cf1827c490b158005b4cef913adcd4b074bff9d4448bf9fb539
// source-rev: af666c4
// tsx2rs-override: src/components/composer.tsx#ComposerShelfTab
// source-sha256: 6d3fc1a10df211de24e6c828b94796131da4410fde1556f22dd34fbb950d6ac9
// source-rev: af666c4

use std::time::Duration;

use super::*;

/// How wide a [`ComposerShelf`] is (agentui's `size`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerShelfSize {
    /// Full composer width less 8 points each side (default).
    #[default]
    Default,
    /// As wide as its content, at the composer's top-end shoulder.
    Content,
}

/// The props of [`ComposerShelf`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerShelfProps {
    /// Full width (default) or content-sized at the top-end shoulder.
    #[prop(default)]
    pub size: Prop<ComposerShelfSize>,
    /// First shelf in a stack: rounds its top corners (default `true`).
    #[prop(default = true)]
    pub first: Prop<bool>,
    /// Final shelf in a stack: tucks 16 points under the composer (default `true`).
    #[prop(default = true)]
    pub last: Prop<bool>,
    /// Optional test identifier.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Shelf contents (e.g. a [`ComposerShelfBar`]).
    pub children: Prop<Children>,
}

/// agentui's `ComposerShelf`: a muted card tucked 16 points under the
/// composer's top edge, 8 points narrower each side.
#[component]
pub fn ComposerShelf(props: ComposerShelfProps) -> impl IntoElement {
    let tid = untracked(|| props.test_id.get());
    let v = view()
        .relative()
        .border_t_1()
        .border_l_1()
        .border_r_1()
        .border_color(|| color::foreground().opacity(0.05))
        .px_1()
        .pt_1()
        .style_with(move |s| {
            let s = s
                .bg(color::muted().opacity(0.5))
                .dark(|s| s.bg(AdaptiveColor::from(black()).opacity(0.4)));
            let s = if props.first.get() {
                s.rounded_t(px(crate::theme::number::radius_xl()))
            } else {
                s
            };
            let s = if props.last.get() {
                s.mb(px(-16.0)).pb_5()
            } else {
                s.pb_1()
            };
            if props.size.get() == ComposerShelfSize::Content {
                s.self_end().me_2()
            } else {
                s.mx_2()
            }
        })
        .child(props.children);
    match tid {
        Some(id) => v.test_id(&id),
        None => v,
    }
}

/// The props of [`ComposerShelfBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerShelfBarProps {
    /// Leading icon on the composer's 16pt leading line.
    pub icon: Prop<Option<Slot>>,
    /// Primary shelf message text when passed as a plain string.
    pub text: Prop<Option<SharedString>>,
    /// Quieter detail text after the main words.
    pub detail: Prop<Option<SharedString>>,
    /// Secondary control between words and actions.
    pub aside: Prop<Option<Slot>>,
    /// Trailing action controls.
    pub actions: Prop<Option<Slot>>,
    /// Primary shelf message elements (used when `text` is not given).
    pub children: Prop<Children>,
}

/// agentui's `ComposerShelfBar`: a line of a shelf with an optional leading
/// icon on the composer's leading line, words, quiet detail, aside, and
/// trailing actions.
#[component]
pub fn ComposerShelfBar(props: ComposerShelfBarProps) -> impl IntoElement {
    view()
        .flex_row()
        .min_h_8()
        .items_center()
        .gap_2()
        .ps(px(3.0))
        .pe_1()
        .text_size(px(crate::theme::number::text_2sm()))
        .text_color(color::muted_foreground)
        .child(props.icon.place(|e| e))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .flex_col()
                .child(
                    when(
                        move || props.text.with(Option::is_some),
                        move || {
                            text(move || props.text.get().unwrap_or_default())
                                .text_size(px(crate::theme::number::text_2sm()))
                                .text_color(color::muted_foreground)
                        },
                    )
                    .otherwise(move || view().min_w_0().child(props.children)),
                )
                .child(when(
                    move || {
                        props
                            .detail
                            .with(|d| d.as_ref().is_some_and(|s| !s.is_empty()))
                    },
                    move || {
                        text(move || props.detail.get().unwrap_or_default())
                            .text_size(px(crate::theme::number::text_2sm()))
                            .text_color(color::subtle_foreground)
                    },
                )),
        )
        .child(when(
            move || props.aside.with(Option::is_some),
            move || {
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .text_color(color::foreground)
                    .child(props.aside.place(|e| e))
            },
        ))
        .child(when(
            move || props.actions.with(Option::is_some),
            move || {
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .text_color(color::foreground)
                    .child(props.actions.place(|e| e))
            },
        ))
}

fn format_count(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// The props of [`ComposerShelfTab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerShelfTabProps {
    /// Optional leading icon name.
    pub icon: Prop<Option<IconName>>,
    /// Tab words when passed as a plain string.
    pub text: Prop<Option<SharedString>>,
    /// Optional numeric count; changes briefly emphasize the count in
    /// foreground ink (color-only motion).
    pub count: Prop<Option<f64>>,
    /// Optional explicit accessible label (defaults to `text` + `count`).
    pub label: Prop<Option<SharedString>>,
    /// Optional test identifier (defaults to `"composer:shelf-tab"`).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Tab elements (used when `text` is not given).
    pub children: Prop<Children>,
}

/// Events of [`ComposerShelfTab`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerShelfTabEvent {
    /// The shoulder tab was pressed.
    Press,
}

/// agentui's `ComposerShelfTab`: a compact content-sized shoulder tab at the
/// composer's top-end edge (e.g. "Stash 3"). When `count` changes, the count
/// briefly shifts to foreground ink for 150ms without moving content.
#[component]
pub fn ComposerShelfTab(
    props: ComposerShelfTabProps,
    cx: Scope<ComposerShelfTabEvent>,
) -> impl IntoElement {
    let id = untracked(|| {
        props
            .test_id
            .get()
            .unwrap_or_else(|| "composer:shelf-tab".into())
    });
    let pulse_id = format!("{id}:pulse");
    let pulse = signal(false);
    let prev = stored(untracked(|| props.count.get()));
    let timer = stored(None::<Spawned<()>>);
    effect(move || {
        let next = props.count.get();
        let old = prev.replace(next);
        if next != old && next.is_some() {
            if let Some(t) = timer.replace(None) {
                t.cancel();
            }
            pulse.set(true);
            let t = set_timeout(Duration::from_millis(150), move || {
                pulse.try_set(false);
            });
            timer.replace(Some(t));
        }
    });
    cleanup(move || {
        if let Some(t) = timer.replace(None) {
            t.cancel();
        }
    });
    let a11y_label = move || {
        props.label.get().or_else(|| {
            props.text.get().map(|t| match props.count.get() {
                Some(n) => format!("{t} {}", format_count(n)).into(),
                None => t,
            })
        })
    };
    composer_shelf()
        .size(ComposerShelfSize::Content)
        .test_id(Some(id))
        .child(
            nsh_base::button()
                .accessibility_label(a11y_label)
                .on_press(move || cx.emit(ComposerShelfTabEvent::Press))
                .h_7()
                .px_2()
                .flex_row()
                .items_center()
                .justify_center()
                .gap_1()
                .rounded(px(crate::theme::number::radius_lg()))
                .text_size(px(crate::theme::number::text_2sm()))
                .text_color(color::muted_foreground)
                .hover(|s| s.style_with(|s| s.bg(color::muted()).text_color(color::foreground())))
                .focus_visible(|s| {
                    s.ring(px(3.0))
                        .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                })
                .child(when(
                    move || props.icon.with(Option::is_some),
                    move || {
                        glyph_stroked(
                            move || props.icon.get().unwrap_or(IconName::File01),
                            None,
                            "2",
                        )
                        .size(px(14.0))
                        .flex_shrink_0()
                    },
                ))
                .child(
                    when(
                        move || props.text.with(Option::is_some),
                        move || {
                            text(move || props.text.get().unwrap_or_default())
                                .text_size(px(crate::theme::number::text_2sm()))
                                .text_color(color::muted_foreground)
                        },
                    )
                    .otherwise(move || view().child(props.children)),
                )
                .child(when(
                    move || props.count.with(Option::is_some),
                    move || {
                        let pulse_id = pulse_id.clone();
                        dynamic(move || {
                            let label =
                                move || props.count.get().map(format_count).unwrap_or_default();
                            if pulse.get() {
                                text(label)
                                    .test_id(&pulse_id)
                                    .text_size(px(crate::theme::number::text_2sm()))
                                    .tabular_nums()
                                    .text_color(color::foreground)
                                    .into_element()
                            } else {
                                text(label)
                                    .text_size(px(crate::theme::number::text_2sm()))
                                    .tabular_nums()
                                    .text_color(color::subtle_foreground)
                                    .into_element()
                            }
                        })
                    },
                )),
        )
}

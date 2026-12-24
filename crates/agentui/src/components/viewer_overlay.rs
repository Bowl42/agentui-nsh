//! ViewerOverlay: agentui's `src/components/viewer-overlay.tsx`, written by
//! hand: a modal
//! dialog to the window's edges on the crate's popup layer, the strip of
//! items at its start, the stage with the app's viewer and the buttons to
//! the one before and after, and the app's dock under it. agentui finds
//! out after a frame whether the viewer took its tools into its toolbar
//! (`querySelector`); here the tools are a [`crate::node::Node`] the
//! viewer places through `ViewerFrameEnd`, and placing it is what says so.
//! agentui scrolls the current item into view with `scrollIntoView`; here
//! its element is revealed. The arrow keys are bound while the focus is in
//! the overlay and not in a text input; a focused control that uses them
//! (a slider, a menu) keeps them, as agentui's `ownArrows`.
// tsx2rs-override: src/components/viewer-overlay.tsx#ViewerOverlay
// source-sha256: 60013946bf5b2999fe5c884c6661cede74ebf706b23d2cd1665b6c487255d187
// source-rev: 00d0a93

use nsh_core::{
    AccessibilityCurrent, AccessibilityState, RevealOptions, ScrollAlignment,
    element::{Idiom, ImageSrc, ResizeMode},
    prelude::*,
};

use super::viewer::{ViewerFrameEnd, ViewerFrameTitlebar, viewer_tool};
use super::viewer_parts::{ViewerOverlayRow, ViewerOverlaySystemRow, apply_titlebar_row};
use crate::scroll::scroll;
use crate::{
    node::Node,
    popup::{ModalLook, ModalPlace, Popup, PopupParts},
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        icon::{IconName, glyph_stroked},
        spinner::spinner,
    },
};

/// agentui's `ViewerOverlayLabels`: each agentui's default unless given (a
/// TSX caller's partial object, or a Rust caller's `..Default::default()`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ViewerOverlayLabels {
    /// Its `close` ("Close").
    #[prop(default = ViewerOverlayLabels::default().close)]
    pub close: SharedString,
    /// Its `openInPanel`: moves it to the app's side panel ("Open in side
    /// panel").
    #[prop(default = ViewerOverlayLabels::default().open_in_panel)]
    pub open_in_panel: SharedString,
    /// Its `items`: the strip's name ("Images").
    #[prop(default = ViewerOverlayLabels::default().items)]
    pub items: SharedString,
    /// Its `previous` ("Previous image").
    #[prop(default = ViewerOverlayLabels::default().previous)]
    pub previous: SharedString,
    /// Its `next` ("Next image").
    #[prop(default = ViewerOverlayLabels::default().next)]
    pub next: SharedString,
}

impl Default for ViewerOverlayLabels {
    fn default() -> Self {
        Self {
            close: "Close".into(),
            open_in_panel: "Open in side panel".into(),
            items: "Images".into(),
            previous: "Previous image".into(),
            next: "Next image".into(),
        }
    }
}

/// agentui's `ViewerOverlayItem`: one of what there is to view, a
/// thumbnail of it in the strip, or a placeholder where it has none yet.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ViewerOverlayItem {
    /// Its `id`.
    pub id: SharedString,
    /// Its `thumbnail`: a small image of it; without one, a placeholder.
    pub thumbnail: Option<SharedString>,
    /// Its `loading`: it is being loaded, a spinner in its place.
    pub loading: Option<bool>,
    /// Its `label`: its name, the thumbnail's.
    pub label: SharedString,
}

/// The props of [`ViewerOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ViewerOverlayProps {
    /// agentui's `open`.
    pub open: Prop<bool>,
    /// agentui's `label`: what is shown, the overlay's name.
    pub label: Prop<SharedString>,
    /// agentui's `items`: the conversation's images, in order; the strip,
    /// even of one (none: no strip).
    #[prop(default)]
    pub items: Prop<Vec<ViewerOverlayItem>>,
    /// agentui's `value`: the `id` of the one shown.
    pub value: Prop<Option<SharedString>>,
    /// Whether the app listens to `onOpenInPanel` (agentui shows its tool
    /// only then; a TSX face sets it while the handler is given).
    #[prop(default)]
    pub has_open_in_panel: Prop<bool>,
    /// agentui's `dock`: the app's composer, under the viewer.
    pub dock: Prop<Option<Slot>>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<ViewerOverlayLabels>,
    /// Optional host system-row geometry (height, top, start, end insets) for
    /// the overlay's top row (`--agent-app-titlebar*`).
    pub system_row: Prop<Option<ViewerOverlaySystemRow>>,
    /// Extra bottom clearance in points reserved for a host shell bar
    /// (`--agent-app-inset-bottom`), combined by maximum with 12pt and safe area.
    pub bottom_inset: Prop<Option<f64>>,
    /// The viewer: a `ViewerFrame`'s, as a `MediaViewer` is.
    pub children: Prop<Children>,
}

/// The events of a [`ViewerOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ViewerOverlayEvent {
    /// It opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// Another item was picked (`onValueChange`).
    #[args(id)]
    ValueChange(SharedString),
    /// "Open in side panel" was pressed (`onOpenInPanel`).
    OpenInPanel,
}

/// The strip's width less, from where the window's own buttons end: the
/// row's start past them (agentui's `pastWindowButtons`, without the
/// window's titlebar area, which nsh does not report: its 12-point floor).
const PAST_WINDOW_BUTTONS: f32 = 12.0;

/// agentui's `ViewerOverlay`: a viewer over the whole window. The app's
/// viewer fills it, its toolbar the window's top row with this one's tools
/// at its end; the strip of items at the start (gone on a phone); buttons
/// to the one before and after by the stage's sides (with a mouse while it
/// points at the stage); the app's dock under it. ← → go to the one before
/// and after.
#[component]
pub fn ViewerOverlay(props: ViewerOverlayProps, cx: Scope<ViewerOverlayEvent>) -> impl IntoElement {
    let labels = move || props.labels.get();
    let has_strip = move || props.items.with(|i| !i.is_empty());
    let at = computed(move || {
        let value = props.value.get();
        props
            .items
            .with(|i| i.iter().position(|item| Some(&item.id) == value.as_ref()))
    });
    let count = move || props.items.with(Vec::len);
    let go = move |by: isize| {
        let Some(at) = at.get_untracked() else {
            return;
        };
        let n = count();
        if n == 0 {
            return;
        }
        let next = (at as isize + by).clamp(0, n as isize - 1) as usize;
        if next != at
            && let Some(id) = props
                .items
                .with_untracked(|i| i.get(next).map(|x| x.id.clone()))
        {
            cx.emit(ViewerOverlayEvent::ValueChange(id));
        }
    };

    // Its tools, as the viewer's toolbar places them: placed there, they
    // are taken (agentui's `taken`), and the overlay's own row is not shown.
    let placed = signal(0u32);
    let tools = move || {
        [
            when(
                move || props.has_open_in_panel.get(),
                move || {
                    viewer_tool()
                        .label(move || labels().open_in_panel)
                        .test_id("viewer-overlay-panel")
                        .on_press(move || cx.emit(ViewerOverlayEvent::OpenInPanel))
                        .child(glyph_stroked(|| IconName::SidebarRight, None, "2").size(px(16.0)))
                },
            )
            .into_element(),
            viewer_tool()
                .label(move || labels().close)
                .test_id("viewer-overlay-close")
                .on_press(move || cx.emit(ViewerOverlayEvent::OpenChange(false)))
                .child(glyph_stroked(|| IconName::Cancel01, None, "2").size(px(16.0)))
                .into_element(),
        ]
    };
    let end = stored(Node::new(move || {
        untracked(|| placed.update(|n| *n += 1));
        cleanup(move || untracked(|| placed.update(|n| *n = n.saturating_sub(1))));
        tools()
    }));
    let taken = move || placed.get() > 0;

    let popup = Popup::held(
        move || Some(props.open.get()),
        false,
        move |open| cx.emit(ViewerOverlayEvent::OpenChange(open)),
        false,
    );
    let content = element_ref();
    // Read here: the popup layer's content is not the window's (its idiom is not).
    let phone_now = matches!(idiom(), Idiom::Phone);
    let phone = move || phone_now;
    let resolved_row = computed(move || {
        props.system_row.get().map(|mut row| {
            if let Some(start) = row.start {
                row.start = Some(if has_strip() && !phone() {
                    (start - 72.0 + f64::from(PAST_WINDOW_BUTTONS))
                        .max(f64::from(PAST_WINDOW_BUTTONS))
                } else {
                    start.max(0.0) + f64::from(PAST_WINDOW_BUTTONS)
                });
            }
            row
        })
    });
    let tile = move |item: ReadSignal<ViewerOverlayItem>| {
        let id = move || item.with(|i| i.id.clone());
        let is_current = move || props.value.with(|v| v.as_ref() == Some(&id()));
        // The one shown in the strip's view (agentui's `scrollIntoView`).
        let tile_ref = element_ref();
        effect(move || {
            if props.open.get() && is_current() {
                after_answer(move || {
                    let mut options = RevealOptions::default();
                    options.vertical = ScrollAlignment::Nearest;
                    tile_ref.reveal(options)
                });
            }
        });
        view()
            .role(AccessibilityRole::Button)
            .element_ref(&tile_ref)
            .test_id("viewer-overlay-item")
            .optional_label(move || Some(item.with(|i| i.label.clone())))
            .accessibility_state(move || AccessibilityState {
                busy: item.with(|i| i.loading.unwrap_or(false)),
                current: is_current().then_some(AccessibilityCurrent::True),
                ..Default::default()
            })
            .on_press(move || cx.emit(ViewerOverlayEvent::ValueChange(id())))
            .flex_row()
            .size_12()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .ring(px(1.0))
            .outline_none()
            .transition_opacity()
            .style_with(move |s| {
                let s = s
                    .rounded(px(number::radius_md()))
                    .bg(color::muted())
                    .text_color(color::muted_foreground())
                    .opacity(0.6)
                    .ring_color(color::foreground().opacity(0.1));
                if is_current() {
                    s.opacity(1.0).ring(px(2.0)).ring_color(color::foreground())
                } else {
                    s
                }
            })
            .hover(|s| s.opacity(1.0))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(
                when(move || item.with(|i| i.loading.unwrap_or(false)), spinner).otherwise(
                    move || {
                        when(
                            move || item.with(|i| i.thumbnail.is_some()),
                            move || {
                                image(move || {
                                    ImageSrc::from(
                                        item.with(|i| i.thumbnail.clone().unwrap_or_default()),
                                    )
                                })
                                .accessible(false)
                                .w_full()
                                .h_full()
                                .object_fit(ResizeMode::Cover)
                            },
                        )
                        .otherwise(|| glyph_stroked(|| IconName::Image01, None, "2").size_6())
                    },
                ),
            )
    };
    let strip = move || {
        view()
            .role(AccessibilityRole::Navigation)
            .optional_label(move || Some(labels().items))
            .test_id("viewer-overlay-items")
            .w(px(72.0))
            .flex_shrink_0()
            .child(
                view()
                    .test_id("viewer-overlay-items-top")
                    .window_drag(true)
                    .h_11()
                    .flex_shrink_0()
                    .style_with(move |s| match props.system_row.get() {
                        Some(row) => {
                            let top = row.top.unwrap_or(0.0).max(0.0) as f32;
                            let h = if row.height > 0.0 {
                                row.height as f32
                            } else {
                                44.0 + top
                            };
                            s.h(px(h))
                        }
                        None => s,
                    }),
            )
            .child(
                scroll()
                    .min_h_0()
                    .flex_1()
                    .items_center()
                    .gap_2()
                    .py_1()
                    .child(each(
                        move || props.items.get(),
                        |item: &ViewerOverlayItem| item.id.clone(),
                        move |item, _| tile(item),
                    )),
            )
    };
    let side = move |label: fn(&ViewerOverlayLabels) -> SharedString,
                     icon: IconName,
                     by: isize,
                     test_id: &'static str| {
        let disabled = move || match at.get() {
            Some(at) if by < 0 => at == 0,
            Some(at) => at + 1 >= count(),
            None => true,
        };
        button()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .accessibility_label(move || Some(label(&labels())))
            .disabled(disabled)
            .test_id(test_id)
            .on_press(move || go(by))
            .absolute()
            .top(relative(0.5))
            .mt(px(-16.0))
            .z_index(10)
            .rounded_full()
            .transition_opacity()
            .duration(crate::theme::motion::FADE)
            .style_with(move |s| {
                let s = s
                    .bg(color::background().opacity(0.8))
                    .shadow(crate::theme::shadow::FLOAT.layers());
                let s = if (by < 0) != nsh_core::element::layout_rtl() {
                    s.left_3()
                } else {
                    s.right_3()
                };
                if phone() { s } else { s.opacity(0.0) }
            })
            .group_hover(|s| s.opacity(1.0))
            .focus_visible(|s| s.opacity(1.0))
            .child(
                glyph_stroked(move || icon, None, "2")
                    .size(px(16.0))
                    .style_with(|s| {
                        if nsh_core::element::layout_rtl() {
                            s.scale_x(-1.0)
                        } else {
                            s
                        }
                    }),
            )
    };

    crate::popup::modal(
        Some(popup),
        ModalLook {
            alert: false,
            backdrop: "bg-overlay",
            backdrop_id: Prop::new(None),
        },
        // agentui's ViewerOverlay fills to the window's edges on both desktop
        // and phone; top/bottom safe-area clearance lives inside the titlebar
        // row and dock (`viewer-overlay-dock`).
        move || ModalPlace::Fill(0.0),
        move || content.focus(),
        move |place| {
            crate::popup::naming(crate::popup::Naming::Title, move || Some(props.label.get()));
            // ← → while it is shown and the focus is not in a text input; a
            // focused control's own arrows come first (`for_focus`), as
            // agentui's `ownArrows`.
            effect(move || {
                if !has_strip() {
                    return;
                }
                for (key, by) in [("left", -1isize), ("right", 1)] {
                    on_key_with(
                        key,
                        KeyOptions {
                            when: nsh_core::keymap::When::NotEditing,
                            for_focus: true,
                            ..Default::default()
                        },
                        move |_| {
                            go(if nsh_core::element::layout_rtl() {
                                -by
                            } else {
                                by
                            })
                        },
                    );
                }
            });
            view()
                .popup_modal()
                .test_id("viewer-overlay")
                .flex_col()
                .gap_0()
                .p_0()
                .outline_none()
                .style_with(move |s| {
                    crate::popup::place_popup(s, place.get())
                        .bg(color::background())
                        .text_color(color::foreground())
                        .text_size(px(number::text_sm()))
                        .line_height(nsh_core::LineHeight::Points(px(number::leading_sm())))
                })
                .child(
                    view()
                        .element_ref(&content)
                        .focusable(true)
                        .outline_none()
                        .flex_col()
                        .min_h_0()
                        .flex_1()
                        .child(
                            view()
                                .flex_row()
                                .min_h_0()
                                .flex_1()
                                .child(when(move || has_strip() && !phone(), strip))
                                .child(
                                    view()
                                        .test_id("viewer-overlay-stage")
                                        .group()
                                        .relative()
                                        .flex_col()
                                        .min_h_0()
                                        .min_w_0()
                                        .flex_1()
                                        .child(when(
                                            move || !taken(),
                                            move || {
                                                view()
                                                    .test_id("viewer-overlay-bar")
                                                    .window_drag(true)
                                                    .flex_row()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .gap_3()
                                                    .h_11()
                                                    .pe_3()
                                                    .style_with(move |s| {
                                                        let s = if has_strip() {
                                                            s.ps(px(PAST_WINDOW_BUTTONS))
                                                        } else {
                                                            s.ps_3()
                                                        };
                                                        apply_titlebar_row(s, Some(resolved_row))
                                                    })
                                                    .child(
                                                        view()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .truncate()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .child(text(move || props.label.get())),
                                                    )
                                                    .child(
                                                        view()
                                                            .flex_row()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .gap_0p5()
                                                            .child(tools()),
                                                    )
                                            },
                                        ))
                                        .child(crate::node::provided(
                                            move || {
                                                provide_context(ViewerFrameTitlebar(computed(
                                                    || true,
                                                )));
                                                provide_context(ViewerFrameEnd(computed(
                                                    move || end.get(),
                                                )));
                                                provide_context(ViewerOverlayRow(resolved_row));
                                            },
                                            move || view().min_h_0().flex_1().child(props.children),
                                        ))
                                        .child(when(
                                            move || count() > 1,
                                            move || {
                                                [
                                                    side(
                                                        |l| l.previous.clone(),
                                                        IconName::ArrowLeft01,
                                                        -1,
                                                        "viewer-overlay-previous",
                                                    )
                                                    .into_element(),
                                                    side(
                                                        |l| l.next.clone(),
                                                        IconName::ArrowRight01,
                                                        1,
                                                        "viewer-overlay-next",
                                                    )
                                                    .into_element(),
                                                ]
                                            },
                                        )),
                                ),
                        )
                        .child(when(
                            move || props.dock.with(Option::is_some),
                            move || {
                                view()
                                    .test_id("viewer-overlay-dock")
                                    .self_center()
                                    .w_full()
                                    .max_w(px(784.0))
                                    .flex_shrink_0()
                                    .px_4()
                                    .pt_2()
                                    .style_with(move |s| {
                                        if keyboard_height().0 > 0.0 {
                                            s.pb_3()
                                        } else {
                                            let inset =
                                                props.bottom_inset.get().unwrap_or(0.0).max(0.0)
                                                    as f32;
                                            let bottom =
                                                12.0f32.max(inset).max(safe_area().bottom.0);
                                            s.pb(px(bottom))
                                        }
                                    })
                                    .child(props.dock.place(|e| e))
                            },
                        )),
                )
                .into_element()
        },
    )
}

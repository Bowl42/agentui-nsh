//! agentui's `ViewerEditBar` (viewer.tsx): the floating bar of ways to
//! change what a viewer shows, at the foot of what it shows, in its middle:
//! a handle to drag it aside by, then the kind's own (its portal target,
//! `ViewerEditSlot`) and the app's `edits`. Not there while it has none.
//!
//! Written for nsh: agentui drags it with
//! pointer capture and keeps it inside by reading both boxes from the DOM
//! (`getBoundingClientRect`); here the handle is the touch responder (the
//! mouse's too) and the boxes come from layout, reported before the frame
//! is drawn. The bar is in a layer over what the viewer shows that takes no
//! presses of its own.

use nsh_core::prelude::*;

use crate::node::Target;
use crate::theme::{color, number};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// Where it is moved to from its place, in points.
#[derive(Clone, Copy, Default, PartialEq)]
struct Offset {
    x: f32,
    y: f32,
}

/// The bar: `slot` the kind's target, `edits` the app's (placed by the
/// frame), `has_edits` whether the app gives any; `label` names it,
/// `move_label` its handle.
pub fn edit_bar(
    slot: Target,
    has_edits: impl Fn() -> bool + 'static,
    edits: impl IntoElement,
    label: impl Fn() -> SharedString + 'static,
    move_label: impl Fn() -> SharedString + 'static,
) -> impl IntoElement {
    // Keep the portal target mounted so edits can arrive after the first frame.
    let empty = computed(move || !slot.filled() && !has_edits());
    let offset = signal(Offset::default());
    // Its place before it is moved, and the room it is kept in (the layer's).
    let place = signal(Bounds::<Points>::default());
    let room = signal(Size::<Points>::default());
    let drag = stored(None::<(Point<Points>, Offset)>);
    let hovered = signal(false);
    let handle = element_ref();
    // Kept within what the viewer shows.
    let clamp = move |next: Offset| {
        let (p, r) = (place.get_untracked(), room.get_untracked());
        // Its place before it was moved: where it is laid out, less the offset it has.
        let at = offset.get_untracked();
        let (left, top) = (p.origin.x.0 - at.x, p.origin.y.0 - at.y);
        let (w, h) = (p.size.width.0, p.size.height.0);
        Offset {
            x: next.x.max(-left).min(r.width.0 - w - left),
            y: next.y.max(-top).min(r.height.0 - h - top),
        }
    };
    // agentui's keys on its handle: arrows move it 16 points (64 with shift), Escape and Home
    // put it back; bound while the handle has the focus (nsh's keymap).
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
            let step = move |dx: f32, dy: f32| {
                let at = offset.get_untracked();
                offset.set(clamp(Offset {
                    x: at.x + dx,
                    y: at.y + dy,
                }));
            };
            for k in ["escape", "home"] {
                on_key_with(k, keys, move |_| offset.set(Offset::default()));
            }
            for (k, by) in [("", 16.0), ("shift+", 64.0)] {
                on_key_with(&format!("{k}left"), keys, move |_| step(-by, 0.0));
                on_key_with(&format!("{k}right"), keys, move |_| step(by, 0.0));
                on_key_with(&format!("{k}up"), keys, move |_| step(0.0, -by));
                on_key_with(&format!("{k}down"), keys, move |_| step(0.0, by));
            }
        });
    });
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .justify_end()
        .items_center()
        .p_3()
        .z_index(10)
        .on_layout(move |b: &Bounds<Points>| room.set(b.size))
        .child(
            view()
                .accessibility_elements_hidden(empty)
                .role(move || {
                    if empty.get() {
                        AccessibilityRole::None
                    } else {
                        AccessibilityRole::Toolbar
                    }
                })
                .test_id("viewer-edit-bar")
                .optional_label(move || (!empty.get()).then(&label))
                .flex_row()
                .items_center()
                .gap_0p5()
                .max_w(relative(1.0))
                .overflow_hidden()
                .p(px(if is_desktop() { 4.0 } else { 8.0 }))
                // Moved by relative insets, not a transform: layout (and so the clamp and a
                // test's reading) sees where it is.
                .relative()
                .left(move || Length::from(px(offset.get().x)))
                .top(move || Length::from(px(offset.get().y)))
                .on_layout(move |b: &Bounds<Points>| place.set(*b))
                .style_with(move |s| {
                    s.rounded(px(number::radius_xl()))
                        .bg(color::popover())
                        .text_color(color::popover_foreground())
                        .shadow(crate::theme::shadow::FLOAT.layers())
                })
                .style_when(empty, |s| s.hidden())
                .child(
                    // agentui's `<button>`: named, focusable, pressed by its drag.
                    view()
                        .role(move || {
                            if empty.get() {
                                AccessibilityRole::None
                            } else {
                                AccessibilityRole::Button
                            }
                        })
                        .focusable(move || !empty.get())
                        .element_ref(&handle)
                        .optional_label(move || (!empty.get()).then(&move_label))
                        .flex_row()
                        .h_8()
                        .w_5()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .outline_none()
                        .style_with(move |s| s.rounded(px(number::radius_md())))
                        .focus_visible(crate::style::focus_ring_only)
                        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                        .claim_touches(TouchClaim::on_start())
                        .on_responder_grant(move |e: &ResponderEvent| {
                            drag.replace(Some((e.page, offset.get_untracked())));
                            handle.focus();
                        })
                        .on_responder_move(move |e: &ResponderEvent| {
                            let Some((from, at)) = drag.get() else { return };
                            offset.set(clamp(Offset {
                                x: at.x + e.page.x.0 - from.x.0,
                                y: at.y + e.page.y.0 - from.y.0,
                            }));
                        })
                        .on_responder_release(move |_: &ResponderEvent| {
                            drag.replace(None);
                            // As a browser focuses the button a press lands on.
                            handle.focus();
                        })
                        .on_responder_terminate(move |_: &ResponderEvent| {
                            drag.replace(None);
                        })
                        .on_focus(move || focused.set(true))
                        .on_blur(move || focused.set(false))
                        .child(
                            glyph_stroked(move || IconName::DragDropVertical, None, "2")
                                .size(px(16.0))
                                .style_with(move |s| {
                                    s.tint_color(
                                        if hovered.get() {
                                            IconTone::Muted
                                        } else {
                                            IconTone::Subtle
                                        }
                                        .color(),
                                    )
                                }),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap_0p5()
                        .child(slot.place()),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_shrink_0()
                        .items_center()
                        .gap_0p5()
                        .child(edits),
                ),
        )
}

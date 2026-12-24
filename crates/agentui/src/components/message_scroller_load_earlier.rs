//! MessageScrollerLoadEarlier: agentui's
//! `src/components/message-scroller-load-earlier.tsx`, written by hand
//!: agentui reads whether the reader is at the
//! scroller's start from the scroller around it. Here it reads the Rust
//! `MessageScroller` around it, or the one its `scroller` names (a TSX
//! caller's `instance`); outside one, the app says it (`at_start`:
//! `MessageScrollerState`'s `atStart`, or `MessageScrollerHandle::is_at_start`).
//! Hidden while it has the focus, it hands the focus to that scroller's
//! viewport, as agentui's does.
// tsx2rs-override: src/components/message-scroller-load-earlier.tsx#MessageScrollerLoadEarlier
// source-sha256: f0ad8610d71fbd2d4599a5fda21f3269ad32a53480bc3852006ee76d3bf22dbb
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{element::ComponentBuilder, prelude::*};

use crate::{
    theme::{ease, motion},
    ui::message_scroller::ScrollerLink,
};

/// The props of [`MessageScrollerLoadEarlier`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerLoadEarlierProps {
    /// The reader is at the scroller's start: it shows. Needed only
    /// outside a scroller; inside one (or naming it by `scroller`), its
    /// own start counts too.
    #[prop(default)]
    pub at_start: Prop<bool>,
    /// The scroller's `instance` (TSX); without one, the scroller around it.
    pub scroller: Prop<Option<f64>>,
    /// The earlier messages are on their way: a spinner, and no second load.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Its words while they load (default "Loading earlier messages").
    pub loading_label: Prop<Option<SharedString>>,
    /// Its words (default "Load earlier messages").
    pub children: Prop<Option<SharedString>>,
    /// The button's test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`MessageScrollerLoadEarlier`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerLoadEarlierEvent {
    /// Load them (`onClick`); not while `loading`.
    Press,
}

/// agentui's `MessageScrollerLoadEarlier`: loads the messages before those
/// a long conversation shows. A button floating at the top of the scroller,
/// shown while the reader is at its start or while they load, sliding up
/// and fading away otherwise; the scroller keeps what is read in place as
/// they come in above. Make it only while there are earlier ones.
#[component]
pub fn MessageScrollerLoadEarlier(
    props: MessageScrollerLoadEarlierProps,
    cx: Scope<MessageScrollerLoadEarlierEvent>,
) -> impl IntoElement {
    let loading = move || props.loading.get();
    // The scroller: the one around, or the one `scroller` names. That one
    // follows the prop (another conversation's), and is looked up again
    // whenever a scroller under its `instance` is made (after this button,
    // a sibling below it), replaced or dropped.
    let around = ScrollerLink::of(None);
    let link = signal(None::<ScrollerLink>);
    effect(move || match props.scroller.get() {
        None => link.set(around.clone()),
        Some(instance) => {
            link.set(ScrollerLink::of(Some(instance)));
            let changed: Rc<dyn Fn()> = Rc::new(move || {
                let next = ScrollerLink::of(Some(instance));
                if link.with_untracked(|l| *l != next) {
                    link.set(next);
                }
            });
            ScrollerLink::watch(instance, &changed);
            cleanup(move || drop(changed));
        }
    });
    let active = computed(move || {
        props.at_start.get()
            || loading()
            || link.with(|l| l.as_ref().is_some_and(ScrollerLink::at_start))
    });
    let active = move || active.get();
    // Hidden once the messages came in above, it hands the focus to the
    // viewport, where the keyboard scrolls on, not to the page.
    let row = element_ref();
    let focused = signal(false);
    row.on_focus_in(move || focused.set(true));
    row.on_focus_out(move || focused.set(false));
    effect(move || {
        if !active()
            && focused.get_untracked()
            && let Some(s) = link.get_untracked()
        {
            s.focus();
        }
    });
    let mut button = crate::components::floating_button()
        .disabled(move || !active())
        // Away, gone rather than dimmed as a disabled button is.
        .disabled_style(move |s| s.style_with(move |s| if active() { s } else { s.opacity(0.0) }))
        .on_press(move || {
            if !loading() {
                cx.emit(MessageScrollerLoadEarlierEvent::Press)
            }
        })
        .style_with(move |s| {
            let s = s.duration(motion::FADE).ease_bezier(
                ease::ENTER[0],
                ease::ENTER[1],
                ease::ENTER[2],
                ease::ENTER[3],
            );
            let s = if reduce_motion() {
                s.transition_opacity()
            } else {
                s.transition_all()
            };
            if active() {
                s.opacity(1.0).translate_y(px(0.0))
            } else {
                let s = s.pointer_events(PointerEvents::None).opacity(0.0);
                if reduce_motion() {
                    s
                } else {
                    s.translate_y(relative(-1.0))
                }
            }
        })
        .child(when(loading, crate::ui::spinner::spinner))
        .child(text(move || {
            if loading() {
                props
                    .loading_label
                    .get()
                    .unwrap_or_else(|| "Loading earlier messages".into())
            } else {
                props
                    .children
                    .get()
                    .unwrap_or_else(|| "Load earlier messages".into())
            }
        }));
    if let Some(id) = untracked(|| props.test_id.get()) {
        button = button.test_id(&id);
    }
    // Centered over the scroller's top, the row itself letting presses through.
    view()
        .element_ref(&row)
        .absolute()
        .left_0()
        .right_0()
        .top_4()
        .flex_row()
        .justify_center()
        .pointer_events(PointerEvents::BoxNone)
        .child(button)
}

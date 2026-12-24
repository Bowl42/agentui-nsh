//! agentui's MessageScroller (`src/components/ui/message-scroller.tsx` over
//! `src/lib/message-scroller-primitive.tsx`) on nsh's virtualized List
//!. agentui keeps
//! the reader's place by hand: a pin that holds the end, windowing that
//! unmounts far messages and keeps their heights, scroll compensation when
//! history comes above. nsh's List does each natively:
//!
//! - only the rows near the viewport exist (`virtual_list`), recycled;
//! - `keys` keep rows' cells and sizes when rows come before them, so a
//!   page of history prepended leaves what is read where it is;
//! - `follow_end` holds the end while the reader is within its threshold
//!   (a reply streaming in, a message appended), and stops when they
//!   scroll up; back at the end, it follows again;
//! - `scroll_to_index` takes the reader to a message.
//!
//! A row reads its message through a memo of its place, so an append or a
//! prepend wakes no row whose message did not change, and a message's own
//! signals (its streaming text) wake only what reads them.

use nsh_core::prelude::*;

use crate::scroll::virtual_list;
use crate::theme::{color, ease, motion};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, glyph_stroked};

/// agentui's gap between messages (`gap-6`).
const GAP: f32 = 24.0;
/// Within this of the end, the end is followed (and the end button hides).
const AT_END: f32 = 16.0;

/// A conversation's scroller, as `useMessageScroller()` gives it: where the
/// reader is, and the ways to take them somewhere.
#[derive(Clone, Copy)]
pub struct MessageScrollerHandle {
    list: ElementRef,
    at_end: Signal<bool>,
    at_start: Signal<bool>,
}

impl MessageScrollerHandle {
    /// A scroller's handle, made where the scroller is made.
    pub fn new() -> Self {
        Self {
            list: element_ref(),
            at_end: signal(true),
            at_start: signal(true),
        }
    }

    /// The reader is at the end (the end is followed).
    pub fn is_at_end(&self) -> bool {
        self.at_end.get()
    }

    /// The reader is at the start.
    pub fn is_at_start(&self) -> bool {
        self.at_start.get()
    }

    /// To the end (agentui's `scrollToEnd`): the end is followed again.
    pub fn scroll_to_end(&self, animated: bool) {
        self.list.scroll_to_end(animated);
    }

    /// To the start (agentui's `scrollToStart`).
    pub fn scroll_to_start(&self, animated: bool) {
        self.list
            .scroll_to_index(0, Percentage(0.0), px(0.0), animated);
    }

    /// To the message at `index`, its start at the viewport's start
    /// (agentui's `scrollToMessage(id)`, the app's id read to its place).
    pub fn scroll_to_message(&self, index: usize, animated: bool) {
        self.list
            .scroll_to_index(index as u32, Percentage(0.0), px(0.0), animated);
    }
}

impl Default for MessageScrollerHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// agentui's MessageScroller, its viewport and content: `count` messages,
/// keyed by `keys` (the app's message ids, in order), each made by `row`
/// from its place, read again as the place shows another message. Opens at
/// the end and follows it; scrolled up, what is read stays where it is.
pub fn message_scroller<K: std::hash::Hash, I: IntoIterator<Item = K>, R: IntoElement>(
    handle: MessageScrollerHandle,
    count: impl Fn() -> usize + 'static,
    keys: impl Fn() -> I + 'static,
    row: impl Fn(Position) -> R + 'static,
) -> View {
    let scroller_width = signal(0.0f32);
    provide_context(crate::ui::message_scroller::MessageScrollerWidth(
        scroller_width,
    ));
    provide_context(crate::ui::code_chunks::ParentList(Some(handle.list)));
    let list = virtual_list(count, row)
        .keys(keys)
        .element_ref(&handle.list)
        .initial_scroll_at_end()
        .follow_end(px(AT_END))
        .row_gap(px(GAP))
        .on_layout(move |b: &Bounds<Points>| {
            let w = b.size.width.0;
            if (scroller_width.get_untracked() - w).abs() > 0.5 {
                scroller_width.set(w);
            }
        })
        .on_scroll(move |e: &ScrollEvent| {
            let end = e.content_size.height.0 - e.size.height.0;
            handle
                .at_end
                .set(e.offset.y.0 >= end - AT_END || end <= 0.0);
            handle.at_start.set(e.offset.y.0 <= 1.0);
        })
        .flex_1()
        .min_h_0()
        .min_w_0();
    view()
        .relative()
        .flex_col()
        .size_full()
        .min_h_0()
        .overflow_hidden()
        .child(list)
}

/// A MessageScrollerButton's `direction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MessageScrollerDirection {
    /// `"end"`: under the messages, shown while the reader is above the end.
    #[default]
    End,
    /// `"start"`: over them, shown while the reader is below the start.
    Start,
}

/// agentui's `MessageScrollerButtonLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MessageScrollerButtonLabels {
    /// The end button's name.
    #[prop(default = MessageScrollerButtonLabels::default().scroll_to_end)]
    pub scroll_to_end: SharedString,
    /// The start button's name.
    #[prop(default = MessageScrollerButtonLabels::default().scroll_to_start)]
    pub scroll_to_start: SharedString,
}

impl Default for MessageScrollerButtonLabels {
    fn default() -> Self {
        Self {
            scroll_to_end: "Scroll to end".into(),
            scroll_to_start: "Scroll to start".into(),
        }
    }
}

/// agentui's MessageScrollerButton: round and raised, floating over the
/// messages while the reader is away from its end (its start), fading,
/// shrinking and sliding away there; pressed, to the end (animated unless
/// less motion is asked) or the start (at once). With a `summary` (what
/// waits past it: "2 queued"), a pill naming both.
pub fn message_scroller_button(
    handle: MessageScrollerHandle,
    direction: MessageScrollerDirection,
    labels: impl Fn() -> MessageScrollerButtonLabels + 'static,
    summary: impl Fn() -> Option<SharedString> + Copy + 'static,
) -> View {
    let end = direction == MessageScrollerDirection::End;
    let active = move || {
        if end {
            !handle.at_end.get()
        } else {
            !handle.at_start.get()
        }
    };
    let label = computed(move || {
        let l = labels();
        if end {
            l.scroll_to_end
        } else {
            l.scroll_to_start
        }
    });
    let pill = move || summary().is_some();
    // Centered across the scroller, the row itself letting presses through.
    view()
        .absolute()
        .left_0()
        .right_0()
        .flex_row()
        .justify_center()
        .pointer_events(PointerEvents::BoxNone)
        .style_with(move |s| if end { s.bottom_4() } else { s.top_4() })
        .child(
            crate::ui::button::button()
                .variant(ButtonVariant::Secondary)
                .size(move || {
                    if pill() {
                        ButtonSize::Sm
                    } else {
                        ButtonSize::IconSm
                    }
                })
                .accessibility_label(move || match summary() {
                    Some(s) => SharedString::from(format!("{} · {s}", label.get())),
                    None => label.get(),
                })
                .on_press(move || {
                    if end {
                        handle.scroll_to_end(!reduce_motion());
                    } else {
                        handle.scroll_to_start(false);
                    }
                })
                .rounded_full()
                .style_with(move |s| {
                    let s = s
                        .bg(color::background())
                        .text_color(color::foreground())
                        .shadow(crate::theme::shadow::FLOAT.layers())
                        .dark(|s| s.bg(color::muted()))
                        .duration(motion::FADE)
                        .ease_bezier(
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
                    let s = if pill() { s.gap_2().px_3() } else { s };
                    if active() {
                        s.opacity(1.0).scale(1.0).translate_y(px(0.0))
                    } else {
                        let s = s.pointer_events(PointerEvents::None).opacity(0.0);
                        if reduce_motion() {
                            s
                        } else {
                            s.scale(0.95)
                                .translate_y(relative(if end { 1.0 } else { -1.0 }))
                        }
                    }
                })
                .hover(|s| {
                    s.style_with(|s| {
                        s.bg(color::muted())
                            .text_color(color::foreground())
                            .dark(|s| s.bg(color::accent()))
                    })
                })
                .child(
                    glyph_stroked(|| IconName::ArrowDown02, None, "2")
                        .size(px(16.0))
                        .style_with(move |s| if end { s } else { s.rotate(deg(180.0)) }),
                )
                .child(when(pill, move || {
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .child(text(move || label.get()).flex_shrink_0())
                        .child(
                            text("·")
                                .accessible(false)
                                .style_with(|s| s.text_color(color::muted_foreground())),
                        )
                        .child(
                            text(move || summary().unwrap_or_default())
                                .min_w_0()
                                .truncate()
                                .style_with(|s| s.text_color(color::muted_foreground())),
                        )
                })),
        )
}

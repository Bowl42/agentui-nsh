//! MessageError: agentui's `src/components/message-error.tsx`, written by
//! hand.
// tsx2rs-override: src/components/message-error.tsx#MessageError
// source-sha256: e02ed4392d611d73885dbfd2e937e2cc10270c3c0a6f1f9e52c4cd76e0a4c47a
// source-rev: 00d0a93

use std::time::Duration;

use nsh_core::{LineHeight, prelude::*};

use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, glyph_stroked};

/// agentui's `MessageErrorStatus`: where a failed request is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MessageErrorStatus {
    /// `"waiting"`: to try again, counting down.
    Waiting,
    /// `"retrying"`: trying again.
    Retrying,
    /// `"exhausted"`: given up after its attempts.
    Exhausted,
    /// `"failed"`.
    #[default]
    Failed,
    /// `"cancelled"`.
    Cancelled,
    /// `"unknown"`: no answer came, so it may have gone through.
    Unknown,
}

/// agentui's `retry`: the next try the app planned, or how many there were.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageErrorRetry {
    /// When it is tried again (a time in ms since the epoch).
    pub at: Option<f64>,
    /// Which try that is.
    pub attempt: Option<f64>,
    /// How many tries there are.
    pub attempts: Option<f64>,
}

/// A label of one number.
type Said1 = crate::func::Func<dyn Fn(f64) -> SharedString>;
/// A label of a number and one that may be absent.
type Said2 = crate::func::Func<dyn Fn(f64, Option<f64>) -> SharedString>;
/// A label of a number that may be absent.
type SaidOpt = crate::func::Func<dyn Fn(Option<f64>) -> SharedString>;

/// agentui's `MessageErrorLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MessageErrorLabels {
    /// `"Retry now"`.
    #[prop(default = MessageErrorLabels::default().retry_now)]
    pub retry_now: SharedString,
    /// While it waits to try again: `"Retrying in 8s"`.
    #[prop(default = MessageErrorLabels::default().retrying_in)]
    pub retrying_in: Said1,
    /// Once the wait is over: `"Retrying…"`.
    #[prop(default = MessageErrorLabels::default().retrying)]
    pub retrying: SharedString,
    /// Which try is next: `"attempt 2 of 5"`.
    #[prop(default = MessageErrorLabels::default().attempt)]
    pub attempt: Said2,
    /// Given up: `"Gave up after 5 attempts"`.
    #[prop(default = MessageErrorLabels::default().exhausted)]
    pub exhausted: SaidOpt,
    /// `"Cancelled"`.
    #[prop(default = MessageErrorLabels::default().cancelled)]
    pub cancelled: SharedString,
    /// No answer came: what it means.
    #[prop(default = MessageErrorLabels::default().unknown)]
    pub unknown: SharedString,
}

impl Default for MessageErrorLabels {
    fn default() -> Self {
        use std::rc::Rc;
        Self {
            retry_now: "Retry now".into(),
            retrying_in: crate::func::Func(Rc::new(|s: f64| {
                SharedString::from(format!("Retrying in {s}s"))
            }) as Rc<dyn Fn(f64) -> SharedString>),
            retrying: "Retrying…".into(),
            attempt: crate::func::Func(Rc::new(|a: f64, n: Option<f64>| {
                SharedString::from(match n {
                    None => format!("attempt {a}"),
                    Some(n) => format!("attempt {a} of {n}"),
                })
            })
                as Rc<dyn Fn(f64, Option<f64>) -> SharedString>),
            exhausted: crate::func::Func(Rc::new(|n: Option<f64>| {
                SharedString::from(match n {
                    None => "Gave up retrying".to_string(),
                    Some(n) => {
                        format!(
                            "Gave up after {n} {}",
                            if n == 1.0 { "attempt" } else { "attempts" }
                        )
                    }
                })
            }) as Rc<dyn Fn(Option<f64>) -> SharedString>),
            cancelled: "Cancelled".into(),
            unknown: "No answer came: it may have gone through. Check before trying again.".into(),
        }
    }
}

/// The props of [`MessageError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageErrorProps {
    /// What went wrong, in a line.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Custom title element, over `title`.
    pub title_slot: Prop<Option<Slot>>,
    /// What it means or what to do, under it.
    pub description: Prop<Option<SharedString>>,
    /// Custom description element, over `description`.
    pub description_slot: Prop<Option<Slot>>,
    /// Where it is; by default waiting while `retry` counts down, then
    /// retrying, else failed.
    pub status: Prop<Option<MessageErrorStatus>>,
    /// The tries.
    pub retry: Prop<Option<MessageErrorRetry>>,
    /// A "Retry now" button (agentui's `onRetry` given: a TSX face sets it).
    #[prop(default)]
    pub retryable: Prop<bool>,
    /// The app's actions in its place, e.g. a "Continue" button.
    pub action: Prop<Option<Slot>>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<MessageErrorLabels>,
    /// Pre-formatted `labels.retrying_in(seconds)` override for TSX faces.
    pub retrying_in_label: Prop<Option<SharedString>>,
    /// Pre-formatted `labels.attempt(attempt, attempts)` override for TSX faces.
    pub attempt_label: Prop<Option<SharedString>>,
    /// Pre-formatted `labels.exhausted(attempts)` override for TSX faces.
    pub exhausted_label: Prop<Option<SharedString>>,
    /// Its test id; `<id>:words` is its words block.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`MessageError`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageErrorEvent {
    /// "Retry now" was pressed.
    Retry,
    /// Remaining countdown seconds changed (`retrying_in` input).
    #[args(seconds)]
    Countdown(f64),
}

/// agentui's narrow card (`@max-md/alert`): under 448 points, the actions
/// go to a line of their own.
const NARROW: f32 = 448.0;

fn now_ms() -> f64 {
    nsh_core::time::unix_ms()
}

/// agentui's `MessageError`: why a turn failed and what comes next, an
/// outlined card in the page's greys: its mark (a clock, a spinner, a
/// warning, a crossed circle, a question), its reason in a line and under
/// it what it means or a countdown to the next try; its actions at its end.
#[component]
pub fn MessageError(props: MessageErrorProps, cx: Scope<MessageErrorEvent>) -> impl IntoElement {
    let now = signal(now_ms());
    effect(move || {
        let at = props.retry.with(|r| r.as_ref().and_then(|r| r.at));
        now.set(now_ms());
        let Some(at) = at else { return };
        if at <= now_ms() {
            return;
        }
        let task = set_interval(Duration::from_millis(250), move || {
            now.set(now_ms());
        });
        cleanup(move || task.cancel());
    });
    let seconds = computed(move || {
        props
            .retry
            .with(|r| r.as_ref().and_then(|r| r.at))
            .map_or(0.0, |at| ((at - now.get()) / 1000.0).ceil().max(0.0))
    });
    effect(move || {
        cx.emit(MessageErrorEvent::Countdown(seconds.get()));
    });
    let status = computed(move || {
        props.status.get().unwrap_or_else(|| {
            match props.retry.with(|r| r.as_ref().and_then(|r| r.at)) {
                None => MessageErrorStatus::Failed,
                Some(_) if seconds.get() > 0.0 => MessageErrorStatus::Waiting,
                Some(_) => MessageErrorStatus::Retrying,
            }
        })
    });
    let counting = move || {
        matches!(
            status.get(),
            MessageErrorStatus::Waiting | MessageErrorStatus::Retrying
        )
    };
    let attempt = move || {
        let (attempt, attempts) = props
            .retry
            .with(|r| r.as_ref().map_or((None, None), |r| (r.attempt, r.attempts)));
        attempt.map_or(String::new(), |a| {
            let text = props
                .attempt_label
                .get()
                .unwrap_or_else(|| (props.labels.get().attempt)(a, attempts));
            format!(" · {text}")
        })
    };
    let said = move || {
        let l = props.labels.get();
        match status.get() {
            MessageErrorStatus::Exhausted => {
                Some(props.exhausted_label.get().unwrap_or_else(|| {
                    (l.exhausted)(
                        props
                            .retry
                            .with(|r| r.as_ref().and_then(|r| r.attempts.or(r.attempt))),
                    )
                }))
            }
            MessageErrorStatus::Cancelled => Some(l.cancelled),
            MessageErrorStatus::Unknown => Some(l.unknown),
            _ => None,
        }
    };
    let narrow = signal(false);
    let detail = |t: Text| {
        t.style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(20.0)))
                .text_color(color::subtle_foreground())
        })
    };
    let base_tid = untracked(|| props.test_id.get());
    let spinner_tid = base_tid.as_ref().map(|id| format!("{id}:spinner"));
    let mark = when(
        move || status.get() == MessageErrorStatus::Retrying,
        move || {
            let spinner_tid = spinner_tid.clone();
            crate::ui::spinner::spinner()
                .size_4()
                .flex_shrink_0()
                .when_some(spinner_tid, |e, id| e.test_id(&id))
        },
    )
    .otherwise(move || {
        let base_tid = base_tid.clone();
        dynamic(move || {
            let (icon, icon_name) = match status.get() {
                MessageErrorStatus::Waiting => (IconName::Clock01, "Clock01"),
                MessageErrorStatus::Cancelled => (IconName::CancelCircle, "CancelCircle"),
                MessageErrorStatus::Unknown => (IconName::HelpCircle, "HelpCircle"),
                _ => (IconName::Alert02, "Alert02"),
            };
            let tid = base_tid.as_ref().map(|id| format!("{id}:mark:{icon_name}"));
            glyph_stroked(move || icon, None, "2")
                .size_4()
                .flex_shrink_0()
                .when_some(tid, |e, id| e.test_id(&id))
        })
    });
    let words_tid = untracked(|| props.test_id.get()).map(|id| format!("{id}:words"));
    let words = view()
        .when_some(words_tid, |e, id| e.test_id(&id))
        .flex_1()
        .min_w_0()
        .child(
            when(
                move || props.title_slot.with(Option::is_some),
                move || {
                    view()
                        .font_weight(FontWeight::MEDIUM)
                        .child(props.title_slot.place(|e| e))
                },
            )
            .otherwise(move || text(move || props.title.get()).font_weight(FontWeight::MEDIUM)),
        )
        .child(
            when(counting, move || {
                // The countdown is for the eye; read once, as retrying.
                detail(text(move || {
                    let l = props.labels.get();
                    let s = seconds.get();
                    let word = if status.get() == MessageErrorStatus::Waiting && s > 0.0 {
                        props
                            .retrying_in_label
                            .get()
                            .unwrap_or_else(|| (l.retrying_in)(s))
                    } else {
                        l.retrying.clone()
                    };
                    SharedString::from(format!("{word}{}", attempt()))
                }))
                .tabular_nums()
                .optional_label(move || {
                    Some(SharedString::from(format!(
                        "{}{}",
                        props.labels.get().retrying,
                        attempt()
                    )))
                })
            })
            .otherwise(move || {
                view()
                    .child(when(
                        move || said().is_some(),
                        move || detail(text(move || said().unwrap_or_default())),
                    ))
                    .child(when(
                        move || props.description_slot.with(Option::is_some),
                        move || {
                            view()
                                .style_with(|s| {
                                    s.text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(20.0)))
                                        .text_color(color::subtle_foreground())
                                })
                                .child(props.description_slot.place(|e| e))
                        },
                    ))
                    .child(when(
                        move || {
                            props.description_slot.with(Option::is_none)
                                && props.description.with(|d| d.is_some())
                        },
                        move || detail(text(move || props.description.get().unwrap_or_default())),
                    ))
            }),
        );
    let actions = move || {
        view()
            .flex_row()
            .flex_shrink_0()
            .flex_wrap()
            .gap_2()
            .style_with(move |s| {
                if narrow.get() {
                    s.w_full().pl_6().justify_start()
                } else {
                    s.justify_end()
                }
            })
            .child(
                when(
                    move || props.action.with(|a| a.is_some()),
                    move || props.action.get().map(|a| a.element()),
                )
                .otherwise(move || {
                    crate::ui::button::button()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(move || cx.emit(MessageErrorEvent::Retry))
                        .child(text(move || props.labels.get().retry_now))
                }),
            )
    };
    view()
        .part_test_id(props.test_id)
        .role(AccessibilityRole::Alert)
        .flex_row()
        .flex_wrap()
        .items_start()
        .gap_2()
        .p_3()
        .border_1()
        .on_layout(move |b: &Bounds<Points>| narrow.set(b.size.width.0 < NARROW))
        .style_with(|s| {
            s.rounded(px(number::radius_lg()))
                .border_color(color::border())
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .text_color(color::foreground())
        })
        .child(view().accessible(false).child(mark))
        .child(words)
        .child(when(
            move || props.action.with(|a| a.is_some()) || props.retryable.get(),
            actions,
        ))
}

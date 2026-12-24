//! ComposerTakeover: agentui's request in the composer's place (an agent's
//! question, an approval). The composer stays mounted under it, its draft
//! kept; a bar over it says what waits, with "Chat instead" (the request
//! set aside, the composer back) and Stop. A request that comes while the
//! user types waits for a pause (`hold_while_typing`), the bar saying so;
//! as it shows it takes the focus, and as it goes the text takes it back.
// tsx2rs-override: src/components/composer.tsx#ComposerTakeover
// source-sha256: 04294095c8fffd4d6cc961ba9b75519919a8395006fffba25f70443ffdd1ea99
// source-rev: 00d0a93

use super::*;
use crate::ui::button::ButtonSize;

/// What a composer inside a takeover tells it (agentui's
/// `TakeoverContext`).
#[derive(Clone, Copy)]
pub(super) struct TakeoverCx {
    /// The user typed: a request waits for a pause.
    pub(super) typed: Stored<Rc<dyn Fn()>>,
    /// The wait ends (a send; `true` when the text lost the focus).
    pub(super) release: Stored<Rc<dyn Fn(bool)>>,
    /// The composer's focus, for when the request goes.
    pub(super) focus: Stored<Option<Rc<dyn Fn()>>>,
}

impl TakeoverCx {
    pub(super) fn typed(self) {
        let f = self.typed.with(|f| f.clone());
        f();
    }

    pub(super) fn release(self, blur: bool) {
        let f = self.release.with(|f| f.clone());
        f(blur);
    }
}

/// agentui's `ComposerTakeoverLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerTakeoverLabels {
    /// A request waits for a pause (`"A request is waiting · it shows when
    /// you pause"`).
    #[prop(default = ComposerTakeoverLabels::default().held)]
    pub held: SharedString,
    /// Stop (`"Stop"`).
    #[prop(default = ComposerTakeoverLabels::default().stop)]
    pub stop: SharedString,
    /// Sets the request aside (`"Chat instead"`).
    #[prop(default = ComposerTakeoverLabels::default().set_aside)]
    pub set_aside: SharedString,
    /// Back to it (`"Back to question"`).
    #[prop(default = ComposerTakeoverLabels::default().resume)]
    pub resume: SharedString,
}

impl Default for ComposerTakeoverLabels {
    fn default() -> Self {
        Self {
            held: "A request is waiting · it shows when you pause".into(),
            stop: "Stop".into(),
            set_aside: "Chat instead".into(),
            resume: "Back to question".into(),
        }
    }
}

/// The props of [`ComposerTakeover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerTakeoverProps {
    /// The request in the composer's place; none, the composer.
    pub request: Prop<Option<Slot>>,
    /// Reactive slots given from Rust (`Nodes::of([("request", ...)])`).
    #[prop(default)]
    pub slot_nodes: Prop<crate::node::Nodes>,
    /// The request's identity: another one takes the focus again.
    pub request_id: Prop<Option<SharedString>>,
    /// What the bar says.
    pub status: Prop<Option<SharedString>>,
    /// The bar offers Stop (TSX: whether `onStop` is given).
    #[prop(default)]
    pub stoppable: Prop<bool>,
    /// The request is set aside: the composer shows.
    #[prop(default)]
    pub aside: Prop<bool>,
    /// The bar offers "Chat instead" (TSX: whether `onAsideChange` is
    /// given).
    #[prop(default)]
    pub can_set_aside: Prop<bool>,
    /// How long a pause in typing a request waits for, in milliseconds;
    /// 0, none (default 1500).
    #[prop(default = 1500.0)]
    pub hold_while_typing: Prop<f64>,
    /// The request's area takes the focus as it shows (default); unset,
    /// the app focuses what it wants on `Reveal`.
    #[prop(default = true)]
    pub focuses_request: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ComposerTakeoverLabels>,
    /// The composer.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerTakeover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerTakeoverEvent {
    /// Stop was pressed.
    Stop,
    /// "Chat instead" or "Back to question": whether it is set aside now.
    #[args(aside)]
    AsideChange(bool),
    /// The request shows (again, or another one).
    Reveal,
    /// The request went: a composer it does not hold through Rust (a JS
    /// child) takes the focus back.
    Hide,
}

/// What a composer it holds tells a [`ComposerTakeover`] when they cannot
/// meet through Rust (a JS composer between them).
pub struct ComposerTakeoverMethods {
    cx: TakeoverCx,
}

#[methods]
impl ComposerTakeoverMethods {
    /// The user typed in its composer.
    pub fn typed(&self) {
        self.cx.typed();
    }

    /// Its composer sent: a held request shows.
    pub fn release(&self) {
        self.cx.release(false);
    }
}

/// agentui's `ComposerTakeover`.
#[component(methods = ComposerTakeoverMethods)]
pub fn ComposerTakeover(
    props: ComposerTakeoverProps,
    cx: Scope<ComposerTakeoverEvent>,
) -> impl IntoElement {
    let touch = idiom() != Idiom::Desktop;
    let has_request =
        computed(move || crate::node::given(props.request, props.slot_nodes, "request"));
    let typing = signal(false);
    let held = signal(false);
    let wait = stored(0u64);
    let by_blur = stored(false);
    let pending = computed(move || has_request.get() && !props.aside.get());
    let visible = computed(move || pending.get() && !held.get());
    let area = element_ref();
    let release = move |blur: bool| {
        if blur && held.get_untracked() {
            by_blur.replace(true);
        }
        wait.replace(wait.with(|w| *w + 1));
        typing.set(false);
        held.set(false);
    };
    let t = TakeoverCx {
        typed: stored(Rc::new(move || {
            typing.set(true);
            let n = wait.with(|w| *w + 1);
            wait.replace(n);
            let ms = untracked(|| props.hold_while_typing.get()).max(0.0);
            set_timeout(std::time::Duration::from_millis(ms as u64), move || {
                if wait.with(|w| *w) == n {
                    release(false);
                }
            });
        }) as Rc<dyn Fn()>),
        release: stored(Rc::new(release) as Rc<dyn Fn(bool)>),
        focus: stored(None),
    };
    provide_context(t);
    cx.methods(ComposerTakeoverMethods { cx: t });
    // A request arriving while the user types waits for a pause.
    let was_pending = stored(false);
    effect(move || {
        let now = pending.get();
        if now && !was_pending.with(|w| *w) {
            held.set(typing.get_untracked() && props.hold_while_typing.get_untracked() > 0.0);
        }
        was_pending.replace(now);
    });
    // Shown, it takes the focus; gone, the text has it again.
    let was_visible = stored(false);
    let was_id = stored(None::<SharedString>);
    effect(move || {
        let now = visible.get();
        let id = props.request_id.get();
        let changed = now != was_visible.with(|w| *w) || (now && id != was_id.with(|w| w.clone()));
        if changed {
            if now && !by_blur.with(|b| *b) {
                request_animation_frame(move |_| {
                    if visible.get_untracked() {
                        if untracked(|| props.focuses_request.get()) {
                            area.focus();
                        }
                        cx.emit(ComposerTakeoverEvent::Reveal);
                    }
                });
            } else if !now {
                request_animation_frame(move |_| {
                    if visible.get_untracked() {
                        return;
                    }
                    match t.focus.with(|f| f.clone()) {
                        Some(f) => f(),
                        None => cx.emit(ComposerTakeoverEvent::Hide),
                    }
                });
            }
            by_blur.replace(false);
        }
        was_visible.replace(now);
        was_id.replace(id);
    });
    let labels = move || props.labels.get();
    let size = if touch {
        ButtonSize::Lg
    } else {
        ButtonSize::Sm
    };
    view()
        .min_w_0()
        .flex_col()
        .gap_2()
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            if held.get_untracked() {
                by_blur.replace(true);
                release(false);
            }
        })
        .child(when(
            move || has_request.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .ps_3()
                    .min_h(px(if touch { 40.0 } else { 28.0 }))
                    .child(
                        text(move || {
                            if held.get() {
                                labels().held
                            } else {
                                props.status.get().unwrap_or_default()
                            }
                        })
                        .flex_1()
                        .min_w_0()
                        .number_of_lines(1)
                        .text_size(px(crate::theme::number::text_xs()))
                        .text_color(color::muted_foreground)
                        .accessibility_live_region(|| nsh_core::LiveRegion::Polite),
                    )
                    .child(when(
                        move || props.can_set_aside.get() && !held.get(),
                        move || {
                            button()
                                .variant(ButtonVariant::Ghost)
                                .size(size)
                                .on_press(move || {
                                    cx.emit(ComposerTakeoverEvent::AsideChange(
                                        !props.aside.get_untracked(),
                                    ))
                                })
                                .child(text(move || {
                                    if props.aside.get() {
                                        labels().resume
                                    } else {
                                        labels().set_aside
                                    }
                                }))
                        },
                    ))
                    .child(when(
                        move || props.stoppable.get(),
                        move || {
                            button()
                                .variant(ButtonVariant::Ghost)
                                .size(size)
                                .on_press(move || cx.emit(ComposerTakeoverEvent::Stop))
                                // A filled stop square.
                                .child(view().size(px(10.0)).rounded(px(2.0)).bg(color::foreground))
                                .child(text(move || labels().stop))
                        },
                    ))
            },
        ))
        .child(
            view()
                .element_ref(&area)
                .focusable(true)
                .min_w_0()
                .style_when(move || !visible.get(), |s| s.hidden())
                .child(crate::node::place(
                    props.request,
                    props.slot_nodes,
                    "request",
                )),
        )
        .child(
            view()
                .min_w_0()
                .style_when(move || visible.get(), |s| s.hidden())
                .child(props.children),
        )
}

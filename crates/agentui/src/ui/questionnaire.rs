//! Questionnaire and its parts: agentui's `src/components/ui/questionnaire.tsx`
//! (over `@shadcn/react/questionnaire`), written by hand (tools/tsx2rs
//!, "Command and questionnaire: the mapping" and
//! "Questionnaire"). nsh-base has no stepper: the Root is the state (the
//! current question, the answers by question, the questions skipped, the
//! error) in a context its parts read. The questions are given in order
//! (`items`: name, required, multiple; agentui's primitive finds them in the
//! DOM). Each part tells the Root it is there as it is made (its question,
//! its kind, its element), so the keys find the current question's choices
//! and their shortcuts. Every question is made once and hidden while it is
//! not the current one, so a field keeps its words through Previous.
//! Choices are nsh-base's radios (one answer) or checkboxes (several) at
//! agentui's look; Other is a choice row holding a text field. agentui's
//! advance on a chosen single option (150 ms, then Enter's way) is a timer
//! on the choice's change, not a synthetic key.
// tsx2rs-override: src/components/ui/questionnaire.tsx#Questionnaire
// source-sha256: baaa40e90909481a6e6718601d001e5a80e5aa9bf80adfc3222018b9d9c8a3c3
// source-rev: 00d0a93

use std::{rc::Rc, time::Duration};

use nsh_core::{
    AccessibilityValue, LineHeight, SubmitBehavior,
    element::{Idiom, StyleRefinement, input},
    keymap::{OverFocused, When},
    prelude::*,
};

use super::{
    button::{ButtonSize, ButtonVariant, button},
    icon::{IconName, IconTone, glyph_stroked},
};
use crate::{
    components::request_questionnaire_layout,
    platform::idiom,
    theme::{color, number},
};

/// How long a chosen single option shows before the next question
/// (agentui's 150 ms).
const ADVANCE: Duration = Duration::from_millis(150);

/// What a required question left unanswered says (agentui's primitive).
const REQUIRED: &str = "Choose an answer to continue.";

/// What an optional question neither answered nor skipped says (agentui's
/// primitive).
const OPTIONAL: &str = "Choose an answer or skip this question.";

/// A question of a [`Questionnaire`] (agentui's primitive reads these from
/// its Items; here they are given in order).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct QuestionnaireItemDefinition {
    /// The question's name: its QuestionnaireItem's and its answer's.
    pub name: SharedString,
    /// It must be answered before going on (no Skip).
    pub required: Option<bool>,
    /// Several answers (checkboxes), else one (radios).
    pub multiple: Option<bool>,
    /// What its error says while it is left unanswered (port-only: the TSX
    /// library's `labels.required(name)`, which the face says); without
    /// it, agentui's.
    pub required_label: Option<SharedString>,
}

impl QuestionnaireItemDefinition {
    /// A question named `name`, optional, with one answer.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// It must be answered.
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// It takes several answers.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = Some(multiple);
        self
    }

    fn is_required(&self) -> bool {
        self.required.unwrap_or(false)
    }

    fn is_multiple(&self) -> bool {
        self.multiple.unwrap_or(false)
    }
}

/// A question's answer: its values (the chosen options' values, an Other
/// field's words).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct QuestionnaireAnswer {
    /// The question's name.
    pub name: SharedString,
    /// Its values, in the order they were given.
    pub values: Vec<SharedString>,
}

/// The keys that choose a question's options (agentui's `shortcuts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum QuestionnaireShortcuts {
    /// None.
    #[default]
    None,
    /// 1 to 9.
    Numbers,
    /// A to Z.
    Letters,
}

impl QuestionnaireShortcuts {
    /// The key of the option at `at` among its question's.
    fn key(self, at: usize) -> Option<char> {
        match self {
            Self::None => None,
            Self::Numbers => (at < 9).then(|| char::from(b'1' + at as u8)),
            Self::Letters => (at < 26).then(|| char::from(b'A' + at as u8)),
        }
    }

    fn count(self) -> usize {
        match self {
            Self::None => 0,
            Self::Numbers => 9,
            Self::Letters => 26,
        }
    }
}

/// What a part of a question is, for the keys.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Radio,
    Checkbox,
    /// The Other field among the choices.
    Other,
    /// A question that is a field.
    Field,
}

impl Kind {
    fn choice(self) -> bool {
        matches!(self, Kind::Radio | Kind::Checkbox)
    }
}

/// A part of a question, as the Root knows it.
struct Control {
    id: u64,
    name: SharedString,
    kind: Kind,
    value: Option<SharedString>,
    disabled: Prop<bool>,
    el: ElementRef,
    /// A choice's press (a radio checked, a checkbox toggled); a field
    /// takes the focus.
    activate: Rc<dyn Fn()>,
    /// It holds an answer (a checked choice, a field with words).
    answered: Rc<dyn Fn() -> bool>,
}

/// The Root's state, provided to its parts.
#[derive(Clone, Copy)]
struct Q {
    items: Prop<Vec<QuestionnaireItemDefinition>>,
    advance: Prop<bool>,
    shortcuts: Prop<QuestionnaireShortcuts>,
    index: Signal<usize>,
    answers: Signal<Vec<QuestionnaireAnswer>>,
    skipped: Signal<Vec<SharedString>>,
    error: Signal<Option<SharedString>>,
    controls: Stored<Vec<Control>>,
    revision: Signal<u64>,
    next_id: Stored<u64>,
    /// The part with the keyboard focus.
    focused: Signal<Option<u64>>,
    /// The radio Tab stops at (the one focused or chosen last).
    stop: Signal<Option<u64>>,
    timer: Stored<Option<Spawned<()>>>,
    arrow: Stored<bool>,
    owner: Owner,
    cx: Scope<QuestionnaireEvent>,
}

impl Q {
    fn current() -> Self {
        use_context::<Self>().expect("Questionnaire parts are made in a Questionnaire")
    }

    fn definition(self, name: &str) -> Option<QuestionnaireItemDefinition> {
        self.items
            .with(|items| items.iter().find(|i| i.name == name).cloned())
    }

    fn current_definition(self) -> Option<QuestionnaireItemDefinition> {
        let at = self.index.get();
        self.items.with(|items| items.get(at).cloned())
    }

    fn total(self) -> usize {
        self.items.with(Vec::len)
    }

    fn last(self) -> bool {
        self.index.get() + 1 >= self.total()
    }

    fn values(self, name: &str) -> Vec<SharedString> {
        self.answers.with(|a| {
            a.iter()
                .find(|x| x.name == name)
                .map(|x| x.values.clone())
                .unwrap_or_default()
        })
    }

    fn answered(self, name: &str) -> bool {
        self.answers.with(|a| {
            a.iter()
                .find(|x| x.name == name)
                .is_some_and(|x| x.values.iter().any(|v| !v.trim().is_empty()))
        })
    }

    /// agentui's item validation: answered, or optional and skipped.
    fn satisfied(self, item: &QuestionnaireItemDefinition) -> bool {
        self.answered(&item.name)
            || (!item.is_required() && self.skipped.with(|s| s.contains(&item.name)))
    }

    fn set(self, name: &SharedString, values: Vec<SharedString>) {
        let mut next = self.answers.get_untracked();
        let answered = values.iter().any(|v| !v.trim().is_empty());
        match next.iter_mut().find(|a| a.name == *name) {
            Some(a) => a.values = values,
            None => next.push(QuestionnaireAnswer {
                name: name.clone(),
                values,
            }),
        }
        self.answers.set(next.clone());
        if answered && self.skipped.with_untracked(|s| s.contains(name)) {
            self.skipped.update(|s| s.retain(|n| n != name));
        }
        self.error.set(None);
        self.cx.emit(QuestionnaireEvent::ValueChange(next));
    }

    /// The advance waiting, if any, is dropped (also as the questionnaire
    /// goes, when its state may be gone first).
    fn cancel(self) {
        if let Some(task) = self.timer.try_with(Option::take).flatten() {
            task.cancel();
        }
    }

    /// The current question's parts that can be reached, in order.
    fn active(self) -> Vec<(u64, Kind)> {
        self.revision.get();
        let Some(item) = self.current_definition() else {
            return Vec::new();
        };
        let list = self.controls.with(|c| {
            c.iter()
                .filter(|c| c.name == item.name)
                .map(|c| (c.id, c.kind, c.disabled))
                .collect::<Vec<_>>()
        });
        list.into_iter()
            .filter(|(_, _, disabled)| !disabled.get())
            .map(|(id, kind, _)| (id, kind))
            .collect()
    }

    fn with_control<R>(self, id: u64, f: impl FnOnce(&Control) -> R) -> Option<R> {
        self.controls
            .try_with(|c| c.iter().find(|c| c.id == id).map(f))
            .flatten()
    }

    /// The key a part shows: a choice its place among the question's
    /// choices, Other the key after the choices before it (agentui's).
    fn shortcut(self, id: u64) -> Option<char> {
        let mode = self.shortcuts.get();
        let mut choices = 0;
        for (c, kind) in self.active() {
            if c == id {
                return mode.key(choices);
            }
            if kind.choice() {
                choices += 1;
            }
        }
        None
    }

    /// The part a shortcut key chooses.
    fn by_shortcut(self, key: char) -> Option<u64> {
        let mode = self.shortcuts.get_untracked();
        untracked(|| self.active())
            .into_iter()
            .find(|(id, _)| untracked(|| self.shortcut(*id)) == Some(key))
            .filter(|_| mode != QuestionnaireShortcuts::None)
            .map(|(id, _)| id)
    }

    fn focus(self, id: u64) {
        if self.with_control(id, |c| c.kind) == Some(Kind::Radio) {
            // The stop first, so the radio is focusable when the focus
            // comes.
            self.stop.set(Some(id));
        }
        if let Some(el) = self.with_control(id, |c| c.el) {
            el.focus();
        }
    }

    fn activate(self, id: u64) {
        if let Some(f) = self.with_control(id, |c| c.activate.clone()) {
            f();
        }
    }

    /// The radio of `name` Tab stops at: the one focused or chosen last,
    /// else the checked one, else the first.
    fn is_stop(self, id: u64, name: &str) -> bool {
        self.revision.get();
        let radios = self.controls.with(|c| {
            c.iter()
                .filter(|c| c.name == name && c.kind == Kind::Radio)
                .map(|c| (c.id, c.value.clone(), c.disabled))
                .collect::<Vec<_>>()
        });
        let stop = self.stop.get();
        if let Some(s) = stop.filter(|s| radios.iter().any(|(r, ..)| r == s)) {
            return s == id;
        }
        let values = self.values(name);
        let checked = radios
            .iter()
            .find(|(_, v, d)| !d.get() && v.as_ref().is_some_and(|v| values.contains(v)));
        let first = radios.iter().find(|(.., d)| !d.get());
        checked.or(first).is_some_and(|(r, ..)| *r == id)
    }

    /// The current question's first part takes the focus (its checked
    /// radio, if it has one), once it shows.
    fn focus_first(self) {
        self.owner.run(|| {
            set_timeout(Duration::ZERO, move || {
                let active = untracked(|| self.active());
                let checked = active.iter().find(|(id, kind)| {
                    *kind == Kind::Radio
                        && self
                            .with_control(*id, |c| c.answered.clone())
                            .is_some_and(|a| untracked(|| a()))
                });
                if let Some((id, _)) = checked.or(active.first()) {
                    self.focus(*id);
                }
            });
        });
    }

    /// The current question may be left going on; else its error shows.
    fn validate(self) -> bool {
        let Some(item) = untracked(|| self.current_definition()) else {
            return true;
        };
        if untracked(|| self.satisfied(&item)) {
            self.error.set(None);
            return true;
        }
        self.error.set(Some(error_for(&item)));
        false
    }

    fn go_to(self, at: usize) {
        self.cancel();
        self.index.set(at);
        self.error.set(None);
        self.focus_first();
    }

    fn previous(self) {
        self.cancel();
        let at = self.index.get_untracked();
        if at > 0 {
            self.go_to(at - 1);
        }
    }

    /// agentui's Next: on to the next question once this one may be left.
    fn next(self) {
        self.cancel();
        let at = self.index.get_untracked();
        if untracked(|| self.last()) || !self.validate() {
            return;
        }
        self.go_to(at + 1);
    }

    /// Enter's way: the next question, or Submit on the last.
    fn go_on(self) {
        self.cancel();
        if !self.validate() {
            return;
        }
        if untracked(|| self.last()) {
            self.submit();
        } else {
            self.go_to(self.index.get_untracked() + 1);
        }
    }

    /// agentui's Skip: an optional question's answer cleared, then on (or
    /// submitted from the last).
    fn skip(self) {
        self.cancel();
        let Some(item) = untracked(|| self.current_definition()) else {
            return;
        };
        if item.is_required() {
            return;
        }
        if !untracked(|| self.values(&item.name)).is_empty() {
            self.set(&item.name, Vec::new());
        }
        if !self.skipped.with_untracked(|s| s.contains(&item.name)) {
            self.skipped.update(|s| s.push(item.name.clone()));
        }
        self.error.set(None);
        if untracked(|| self.last()) {
            self.submit();
        } else {
            self.go_to(self.index.get_untracked() + 1);
        }
    }

    /// Every question may be left: the answers go out; else the first that
    /// may not shows with its error.
    fn submit(self) {
        self.cancel();
        let missing = self.items.with_untracked(|items| {
            items
                .iter()
                .position(|q| !untracked(|| self.satisfied(q)))
                .map(|at| (at, items[at].clone()))
        });
        if let Some((at, item)) = missing {
            if at != self.index.get_untracked() {
                self.go_to(at);
            }
            self.error.set(Some(error_for(&item)));
            return;
        }
        self.cx
            .emit(QuestionnaireEvent::Submit(self.answers.get_untracked()));
    }

    /// A single option was chosen: after a moment, Enter's way (not by an
    /// arrow, not on the last).
    fn schedule(self) {
        self.cancel();
        let at = self.index.get_untracked();
        if self.arrow.get() || !self.advance.get_untracked() || untracked(|| self.last()) {
            return;
        }
        let task = self.owner.run(|| {
            set_timeout(ADVANCE, move || {
                self.timer.replace(None);
                let still = untracked(|| {
                    self.current_definition()
                        .is_some_and(|i| self.answered(&i.name))
                });
                if self.index.get_untracked() == at && still {
                    self.go_on();
                }
            })
        });
        self.timer.replace(Some(task));
    }

    /// Tells the Root a part is there, until it goes.
    #[allow(clippy::too_many_arguments)]
    fn register(
        self,
        name: SharedString,
        kind: Kind,
        value: Option<SharedString>,
        disabled: Prop<bool>,
        el: ElementRef,
        activate: Rc<dyn Fn()>,
        answered: Rc<dyn Fn() -> bool>,
    ) -> u64 {
        let id = self.next_id.with(|n| {
            *n += 1;
            *n
        });
        self.controls.with(|c| {
            c.push(Control {
                id,
                name,
                kind,
                value,
                disabled,
                el,
                activate,
                answered,
            })
        });
        self.revision.update(|r| *r += 1);
        cleanup(move || {
            if self
                .controls
                .try_with(|c| c.retain(|c| c.id != id))
                .is_some()
                && let Some(r) = self.revision.try_get()
            {
                self.revision.try_set(r + 1);
            }
        });
        id
    }

    /// The part `id` takes or loses the keyboard focus.
    fn focus_changed(self, id: u64, on: bool) {
        // The focus also leaves as the questionnaire goes: its state may be
        // gone by then.
        if on {
            self.focused.try_set(Some(id));
            if self.with_control(id, |c| c.kind) == Some(Kind::Radio) {
                self.stop.try_set(Some(id));
            }
        } else if self.focused.try_get().flatten() == Some(id) {
            self.focused.try_set(None);
        }
    }

    /// agentui's Up and Down: the focus to the question's next or previous
    /// part, round the ends; a radio it reaches is chosen, without going on.
    fn step_focus(self, from: u64, delta: isize) {
        self.cancel();
        let parts = untracked(|| self.active());
        let Some(at) = parts.iter().position(|(id, _)| *id == from) else {
            return;
        };
        let n = parts.len() as isize;
        let (to, kind) = parts[((at as isize + delta).rem_euclid(n)) as usize];
        if to == from {
            return;
        }
        self.focus(to);
        if kind == Kind::Radio {
            self.arrow.replace(true);
            self.activate(to);
            self.arrow.replace(false);
        }
    }
}

fn error_for(item: &QuestionnaireItemDefinition) -> SharedString {
    item.required_label.clone().unwrap_or_else(|| {
        if item.is_required() {
            REQUIRED.into()
        } else {
            OPTIONAL.into()
        }
    })
}

/// The props of [`Questionnaire`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireProps {
    /// The questions, in order (agentui's Items: name, required, multiple).
    #[prop(default)]
    pub items: Prop<Vec<QuestionnaireItemDefinition>>,
    /// The answers at first.
    #[prop(default)]
    pub default_answers: Prop<Vec<QuestionnaireAnswer>>,
    /// Choosing an option of a single-choice question (a press, its key,
    /// Space) goes on to the next after a moment, as Enter does; not on
    /// the last, not by the arrows (agentui's `advance`, default true).
    #[prop(default = true)]
    pub advance: Prop<bool>,
    /// The keys that choose the options (agentui's `shortcuts`).
    #[prop(default)]
    pub shortcuts: Prop<QuestionnaireShortcuts>,
    /// Its parts.
    pub children: Prop<Children>,
}

/// The events of a [`Questionnaire`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionnaireEvent {
    /// Submitted, every question answered or skipped: the answers.
    #[args(answers)]
    Submit(Vec<QuestionnaireAnswer>),
    /// An answer changed: the answers.
    #[args(answers)]
    ValueChange(Vec<QuestionnaireAnswer>),
}

/// agentui's `Questionnaire`: one question at a time, its options chosen by
/// a press, the arrows or their keys, Enter going on.
#[component]
pub fn Questionnaire(props: QuestionnaireProps, cx: Scope<QuestionnaireEvent>) -> impl IntoElement {
    let q = Q {
        items: props.items,
        advance: props.advance,
        shortcuts: props.shortcuts,
        index: signal(0),
        answers: signal(untracked(|| props.default_answers.get())),
        skipped: signal(Vec::new()),
        error: signal(None),
        controls: stored(Vec::new()),
        revision: signal(0),
        next_id: stored(0),
        focused: signal(None),
        stop: signal(None),
        timer: stored(None),
        arrow: stored(false),
        owner: Owner::current(),
        cx,
    };
    provide_context(q);
    cleanup(move || q.cancel());
    q.focus_first();

    // The keys, while the focus is in it (agentui's root keydown).
    let within = signal(false);
    effect(move || {
        if !within.get() {
            return;
        }
        let focused = q.focused.get();
        let kind = focused.and_then(|id| untracked(|| q.with_control(id, |c| c.kind)));
        let options = KeyOptions {
            when: When::NotEditing,
            for_focus: true,
            over_focused: OverFocused::Always,
            ..Default::default()
        };
        on_key_with(
            "mod+enter",
            KeyOptions {
                when: When::Always,
                ..options
            },
            move |_| q.go_on(),
        );
        on_key_with("left", options, move |_| q.previous());
        on_key_with("right", options, move |_| {
            // agentui's: on from an answered (or skipped) question only.
            let on = untracked(|| q.current_definition().is_some_and(|i| q.satisfied(&i)));
            if on {
                q.next();
            }
        });
        if let (Some(id), Some(true)) = (focused, kind.map(Kind::choice)) {
            on_key_with("enter", options, move |_| {
                // Enter on a chosen option goes on (agentui's).
                let answered = q
                    .with_control(id, |c| c.answered.clone())
                    .is_some_and(|a| untracked(|| a()));
                if answered {
                    q.go_on();
                }
            });
            on_key_with("up", options, move |_| q.step_focus(id, -1));
            on_key_with("down", options, move |_| q.step_focus(id, 1));
        }
        let mode = q.shortcuts.get();
        for at in 0..mode.count() {
            let Some(key) = mode.key(at) else { break };
            on_key_with(&key.to_ascii_lowercase().to_string(), options, move |_| {
                q.cancel();
                if let Some(id) = q.by_shortcut(key) {
                    q.focus(id);
                    q.activate(id);
                }
            });
        }
    });

    view()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap_4()
        // Another key (Tab, Escape) keeps the question: the advance waits
        // for no more (agentui's keydown capture).
        .on_key_down(move |e: &KeyEvent| {
            if e.key.chars().count() != 1 {
                q.cancel();
            }
        })
        .on(EventKind::FocusIn, move |_: &EventPayload| within.set(true))
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            within.set(false)
        })
        .child(props.children)
}

/// The question its parts are in.
#[derive(Clone)]
struct ItemCtx {
    name: SharedString,
    /// How many descriptions it has (its title's margin).
    descriptions: Signal<u32>,
}

fn item_ctx() -> Option<ItemCtx> {
    use_context::<ItemCtx>()
}

fn item_name() -> SharedString {
    item_ctx().map(|i| i.name).unwrap_or_default()
}

/// The props of [`QuestionnaireItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireItemProps {
    /// The question's name (its definition's in the Questionnaire's
    /// `items`).
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its parts.
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireItem`: a question, shown while it is the
/// current one.
#[component]
pub fn QuestionnaireItem(props: QuestionnaireItemProps) -> impl IntoElement {
    let q = Q::current();
    let name = untracked(|| props.name.get());
    provide_context(ItemCtx {
        name: name.clone(),
        descriptions: signal(0),
    });
    let compact = request_questionnaire_layout();
    let shown = computed(move || q.current_definition().is_some_and(|i| i.name == name));
    view()
        .flex_col()
        .min_w_0()
        .when(!compact, |v| v.gap_4())
        .style_when(move || !shown.get(), |s| s.hidden())
        .child(props.children)
}

/// The props of [`QuestionnaireTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireTitleProps {
    /// Its words.
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireTitle`: the question, 16 points (14 in a
/// request), its description right under it, 16 points over what follows
/// (8 in a request).
#[component]
pub fn QuestionnaireTitle(props: QuestionnaireTitleProps) -> impl IntoElement {
    let item = item_ctx();
    let compact = request_questionnaire_layout();
    text("")
        .font_weight(FontWeight::MEDIUM)
        .style_with(move |s| {
            let described = item.as_ref().is_some_and(|i| i.descriptions.get() > 0);
            let s = s
                .text_color(color::foreground())
                .line_height(LineHeight::Points(px(24.0)));
            if compact {
                // agentui's request: 14pt, `mb-2` unless a description follows.
                let s = s.text_size(px(number::text_sm()));
                if described { s } else { s.mb_2() }
            } else {
                // A legend is outside its fieldset's gap: right over its
                // description, 16 points over the rest (`mb-4`).
                let s = s.text_size(px(number::text_base()));
                if described { s.mb(px(-16.0)) } else { s }
            }
        })
        .child(props.children)
}

/// The props of [`QuestionnaireDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireDescriptionProps {
    /// Its words.
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireDescription`: what the question is about, muted.
#[component]
pub fn QuestionnaireDescription(props: QuestionnaireDescriptionProps) -> impl IntoElement {
    if let Some(item) = item_ctx() {
        item.descriptions.update(|n| *n += 1);
        cleanup(move || {
            if let Some(n) = item.descriptions.try_get() {
                item.descriptions.try_set(n.saturating_sub(1));
            }
        });
    }
    let compact = request_questionnaire_layout();
    text("")
        .style_with(move |s| {
            let s = s.text_color(color::muted_foreground());
            if compact {
                s.text_size(px(number::text_2sm()))
                    .line_height(LineHeight::Points(px(number::leading_2sm())))
                    .mb_2()
            } else {
                small(s)
            }
        })
        .child(props.children)
}

fn small(s: StyleRefinement) -> StyleRefinement {
    s.text_size(px(number::text_sm()))
        .line_height(LineHeight::Points(px(number::leading_sm())))
}

/// The props of [`QuestionnaireProgress`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireProgressProps {}

/// agentui's `QuestionnaireProgress`: "Question 2 of 3", a progress bar to
/// screen readers; nothing for one question.
#[component]
pub fn QuestionnaireProgress(_props: QuestionnaireProgressProps) -> impl IntoElement {
    progress(Q::current())
}

fn progress(q: Q) -> View {
    let compact = request_questionnaire_layout();
    let label = move || format!("Question {} of {}", q.index.get() + 1, q.total());
    view()
        .role(AccessibilityRole::Progressbar)
        .label("Questionnaire progress")
        .accessibility_value(move || {
            Some(AccessibilityValue {
                min: Some(1.0),
                max: Some(q.total() as f32),
                now: Some(q.index.get() as f32 + 1.0),
                text: Some(label().into()),
            })
        })
        .min_w_0()
        .style_when(move || q.total() <= 1, |s| s.hidden())
        .child(
            text(move || SharedString::from(label()))
                .tabular_nums()
                .style_with(move |s| {
                    let s = s
                        .text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())));
                    if compact {
                        // agentui's request footer: a quiet status.
                        s.text_color(color::subtle_foreground())
                    } else {
                        s.font_weight(FontWeight::MEDIUM)
                            .text_color(color::muted_foreground())
                    }
                }),
        )
}

/// Inside a question's choices: an Input is their Other row.
#[derive(Clone, Copy)]
struct InChoices;

/// The props of [`QuestionnaireChoices`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireChoicesProps {
    /// What screen readers call them.
    pub label: Prop<Option<SharedString>>,
    /// The choices (and an Other row).
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireChoices`: the question's options, a radio group
/// (one answer) or a group of checkboxes (several), 8 points apart.
#[component]
pub fn QuestionnaireChoices(props: QuestionnaireChoicesProps) -> impl IntoElement {
    let q = Q::current();
    provide_context(InChoices);
    let name = item_name();
    let multiple = untracked(|| q.definition(&name).is_some_and(|i| i.is_multiple()));
    let compact = request_questionnaire_layout();
    view()
        .role(if multiple {
            AccessibilityRole::Group
        } else {
            AccessibilityRole::Radiogroup
        })
        .optional_label(props.label)
        .flex_col()
        .min_w_0()
        .when(compact, |v| v.mx(px(-8.0)).gap(px(2.0)))
        .when(!compact, |v| v.gap_2())
        .child(props.children)
}

/// A choice's key (agentui's QuestionnaireChoiceShortcut): a 16-point box
/// leading the row, filled once checked; in a request a grey number,
/// bold once checked or focused by the keyboard.
fn shortcut_box(
    key: impl Fn() -> Option<char> + Copy + 'static,
    checked: impl Fn() -> bool + Copy + 'static,
    compact: bool,
) -> View {
    let face = text(move || key().map(String::from).unwrap_or_default())
        .tabular_nums()
        .style_with(move |s| {
            if compact {
                let s = s
                    .text_size(px(number::text_xs()))
                    .line_height(LineHeight::Points(px(20.0)));
                if checked() {
                    s.font_weight(FontWeight::SEMIBOLD)
                        .text_color(color::foreground())
                } else {
                    s.text_color(color::subtle_foreground())
                }
            } else {
                s.text_size(px(number::text_2xs()))
                    .line_height(LineHeight::Points(px(number::text_2xs())))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(super::text::mono_family())
                    .text_color(if checked() {
                        color::background()
                    } else {
                        color::muted_foreground()
                    })
            }
        });
    let face = if compact {
        face.group_focus_visible(|s| {
            s.font_weight(FontWeight::SEMIBOLD)
                .style_with(|s| s.text_color(color::foreground()))
        })
    } else {
        face
    };
    view()
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
        .when(compact, |v| v.h_5().w_3().justify_start())
        .when(!compact, |v| {
            v.size_4()
                .translate_y(px(1.0))
                .items_center()
                .justify_center()
                .border_1()
        })
        .style_with(move |s| {
            if compact {
                s
            } else {
                let s = s.rounded(px(number::radius_sm()));
                if checked() {
                    s.border_color(color::foreground()).bg(color::foreground())
                } else {
                    s.border_color(color::border())
                }
            }
        })
        .style_when(move || key().is_none(), |s| s.hidden())
        .child(face)
}

/// A choice's look (agentui's QuestionnaireChoice): 44 points, 12 in, an
/// 8-point radius, grey while hovered and once checked; in a request a
/// 13-point row bleeding to the card's edge.
fn row_style(s: StyleRefinement, compact: bool, checked: bool) -> StyleRefinement {
    let s = s
        .relative()
        .flex_row()
        .items_start()
        .gap_2()
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .bg(AdaptiveColor::TRANSPARENT);
    let s = if compact {
        s.min_h_0().rounded(px(number::radius_md())).px_2().py_1()
    } else {
        s.min_h_11().rounded(px(number::radius_lg())).px_3().py_3()
    };
    if checked {
        s.bg(color::muted()).dark(|s| s.bg(color::accent()))
    } else {
        s
    }
}

fn row_hover(s: StyleRefinement, checked: bool) -> StyleRefinement {
    if checked {
        s.bg(color::muted()).dark(|s| s.bg(color::accent()))
    } else {
        s.bg(color::muted().opacity(0.6))
    }
}

/// What a choice's parts read of it.
#[derive(Clone, Copy)]
struct ChoiceCtx {
    checked: Memo<bool>,
}

/// The props of [`QuestionnaireChoice`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireChoiceProps {
    /// Its value, the answer it gives.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Its words.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// It cannot be chosen.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its test id; its indicator's is `<testID>:indicator`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// More under its words (a QuestionnaireChoiceDescription).
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireChoice`: an option, a radio or a checkbox row,
/// led by its key when the questionnaire has keys, else by its indicator.
#[component]
pub fn QuestionnaireChoice(props: QuestionnaireChoiceProps) -> impl IntoElement {
    let q = Q::current();
    let name = item_name();
    let compact = request_questionnaire_layout();
    let multiple = untracked(|| q.definition(&name).is_some_and(|i| i.is_multiple()));
    let checked = {
        let name = name.clone();
        computed(move || q.values(&name).contains(&props.value.get()))
    };
    provide_context(ChoiceCtx { checked });
    let id_cell = stored(0u64);
    let change = {
        let name = name.clone();
        move |on: bool| {
            q.cancel();
            let value = props.value.get_untracked();
            let mut values = untracked(|| q.values(&name));
            if multiple {
                values.retain(|v| *v != value);
                if on {
                    values.push(value);
                }
            } else {
                // A single answer: this option (an Other's words give way).
                values = vec![value];
                q.stop.set(Some(id_cell.get()));
            }
            q.set(&name, values);
            if !multiple {
                q.schedule();
            }
        }
    };
    let change = Rc::new(change);
    let el = element_ref();
    let activate: Rc<dyn Fn()> = {
        let change = change.clone();
        Rc::new(move || {
            if multiple {
                change(!checked.get_untracked());
            } else {
                change(true);
            }
        })
    };
    let id = q.register(
        name.clone(),
        if multiple {
            Kind::Checkbox
        } else {
            Kind::Radio
        },
        Some(untracked(|| props.value.get())),
        props.disabled,
        el,
        activate,
        Rc::new(move || checked.get()),
    );
    id_cell.replace(id);
    let key = move || q.shortcut(id);

    // The indicator: a circle with a dot (radio) or a box with a tick
    // (checkbox), filled once checked; out of sight while a key leads the
    // row, but a request's checkbox, which follows its number.
    let test_id = untracked(|| props.test_id.get());
    let indicator = view()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .border_1()
        .accessibility_elements_hidden(true)
        .when(compact, |v| v.mt(px(2.0)))
        .when(!compact, |v| v.translate_y(px(1.8)))
        .style_with(move |s| {
            let s = if multiple {
                s.rounded(px(4.0))
            } else {
                s.rounded_full()
            };
            if checked.get() {
                s.border_color(color::primary()).bg(color::primary())
            } else {
                s.border_color(color::input())
                    .dark(|s| s.bg(color::input().opacity(0.3)))
            }
        })
        .style_when(
            move || key().is_some() && !(compact && multiple),
            |s| s.hidden(),
        )
        .child(when(
            move || checked.get() && !multiple,
            || {
                view()
                    .size_2()
                    .rounded_full()
                    .style_with(|s| s.bg(color::primary_foreground()))
            },
        ))
        .child(when(
            move || checked.get() && multiple,
            || {
                glyph_stroked(|| IconName::Tick02, Some(IconTone::PrimaryForeground), "2")
                    .size_3p5()
            },
        ));
    let indicator = match &test_id {
        Some(t) => indicator.test_id(&format!("{t}:indicator")),
        None => indicator,
    };
    let label = view()
        .flex_1()
        .min_w_0()
        .flex_col()
        .when(!compact, |v| v.gap(px(2.0)))
        .child(text(move || props.label.get()).style_with(move |s| {
            let s = s
                .text_color(color::foreground())
                .line_height(LineHeight::Points(px(20.0)));
            if compact {
                s.text_size(px(number::text_2sm()))
            } else {
                s.text_size(px(number::text_sm()))
            }
        }))
        .child(props.children);
    let shortcut = shortcut_box(key, move || checked.get(), compact);

    let row = if multiple {
        let change = change.clone();
        nsh_base::checkbox()
            .indicator_class(Some(SharedString::from("hidden")))
            .checked(move || checked.get())
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .on_change(move |v: &bool| change(*v))
            .element_ref(&el)
            .group()
            .style_with(move |s| row_style(s, compact, checked.get()))
            .hover(|s| s.style_with(move |s| row_hover(s, checked.get())))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .disabled_style(|s| s.opacity(0.5))
            .when_some(test_id.clone(), |e, t| e.test_id(&t))
            .child(shortcut)
            .child(indicator)
            .child(label)
            .into_element()
    } else {
        let name = name.clone();
        let change = change.clone();
        nsh_base::radio()
            .checked(move || checked.get())
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .on_change(move |_: &bool| change(true))
            .element_ref(&el)
            // One stop of Tab for the question's radios (a browser's radio
            // group): the one focused or chosen last, else the checked one.
            .focusable(move || q.is_stop(id, &name))
            .group()
            .style_with(move |s| row_style(s, compact, checked.get()))
            .hover(|s| s.style_with(move |s| row_hover(s, checked.get())))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .disabled_style(|s| s.opacity(0.5))
            .when_some(test_id.clone(), |e, t| e.test_id(&t))
            .child(shortcut)
            .child(indicator)
            .child(label)
            .into_element()
    };
    view()
        .min_w_0()
        .on(EventKind::FocusIn, move |_: &EventPayload| {
            q.focus_changed(id, true)
        })
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            q.focus_changed(id, false)
        })
        .child(row)
}

/// The props of [`QuestionnaireChoiceDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireChoiceDescriptionProps {
    /// Its words.
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireChoiceDescription`: more of a choice, muted,
/// under its words; in a request 12 points in the lighter grey (the darker
/// on a grey row).
#[component]
pub fn QuestionnaireChoiceDescription(
    props: QuestionnaireChoiceDescriptionProps,
) -> impl IntoElement {
    let compact = request_questionnaire_layout();
    let checked = use_context::<ChoiceCtx>().map(|c| c.checked);
    let t = text("").style_with(move |s| {
        if compact {
            let s = s
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(16.0)));
            if checked.is_some_and(|c| c.get()) {
                s.text_color(color::muted_foreground())
            } else {
                s.text_color(color::subtle_foreground())
            }
        } else {
            s.text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(20.0)))
                .text_color(color::muted_foreground())
        }
    });
    let t = if compact {
        t.group_hover(|s| s.style_with(|s| s.text_color(color::muted_foreground())))
    } else {
        t
    };
    t.child(props.children)
}

/// The props of [`QuestionnaireInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireInputProps {
    /// What screen readers call it.
    pub label: Prop<Option<SharedString>>,
    /// What it shows while empty (agentui's Other row: "Something else…").
    pub placeholder: Prop<Option<SharedString>>,
    /// No changes, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `QuestionnaireInput`: among the choices their "Other" row (led
/// by the key after theirs, which types in it, grey once it has words),
/// else the question's text field; Return with words in it goes on.
#[component]
pub fn QuestionnaireInput(props: QuestionnaireInputProps) -> impl IntoElement {
    let q = Q::current();
    let name = item_name();
    let other = use_context::<InChoices>().is_some();
    let compact = request_questionnaire_layout();
    let multiple = untracked(|| q.definition(&name).is_some_and(|i| i.is_multiple()));
    // Its words at first: an answer no choice of the question gives.
    let first = untracked(|| {
        let known = q.controls.with(|c| {
            c.iter()
                .filter(|c| c.name == name)
                .filter_map(|c| c.value.clone())
                .collect::<Vec<_>>()
        });
        q.values(&name)
            .into_iter()
            .find(|v| !known.contains(v))
            .unwrap_or_default()
    });
    let words = signal(first);
    let filled = computed(move || !words.get().trim().is_empty());
    let el = element_ref();
    let id = q.register(
        name.clone(),
        if other { Kind::Other } else { Kind::Field },
        None,
        props.disabled,
        el,
        Rc::new(move || el.focus()),
        Rc::new(move || filled.get()),
    );
    let change = {
        let name = name.clone();
        move |v: &str| {
            q.cancel();
            let before = words.get_untracked();
            let now = SharedString::from(v.to_owned());
            words.set(now.clone());
            let has = !now.trim().is_empty();
            let values = if other && multiple {
                let mut values = untracked(|| q.values(&name));
                values.retain(|x| *x != before);
                if has {
                    values.push(now);
                }
                values
            } else if has {
                vec![now]
            } else if other && !untracked(|| q.values(&name)).contains(&before) {
                // A choice took its place: emptied, it leaves it there.
                return;
            } else {
                Vec::new()
            };
            q.set(&name, values);
        }
    };
    let field = input()
        .element_ref(&el)
        .value(move || words.get().to_string())
        .on_change(change)
        .disabled(props.disabled)
        .optional_label(props.label)
        .placeholder(move || props.placeholder.get().unwrap_or_default().to_string())
        .submit_behavior(SubmitBehavior::Submit)
        .on_submit(move |v: &str| {
            // agentui: Return on a field with words is Enter's way on.
            if !v.trim().is_empty() {
                q.go_on();
            }
        })
        .on_focus(move || q.focus_changed(id, true))
        .on_blur(move || q.focus_changed(id, false))
        .when_some(untracked(|| props.test_id.get()), |e, t| e.test_id(&t))
        .disabled_style(|s| s.opacity(0.5));
    let phone = matches!(idiom(), Idiom::Phone);
    if other {
        let key = move || q.shortcut(id);
        let field = field.flex_1().min_w_0().p_0().style_with(move |s| {
            let s = s
                .bg(AdaptiveColor::TRANSPARENT)
                .text_color(color::foreground())
                .placeholder_color(color::subtle_foreground())
                .line_height(LineHeight::Points(px(20.0)));
            if phone {
                s.text_size(px(number::text_base()))
            } else if compact {
                s.text_size(px(number::text_2sm()))
            } else {
                s.text_size(px(number::text_sm()))
            }
        });
        view()
            .accessibility_elements_hidden(false)
            .style_with(move |s| row_style(s, compact, filled.get()))
            .hover(|s| s.style_with(move |s| row_hover(s, filled.get())))
            .focus_within(|s| s.style_with(move |s| row_hover(s, filled.get())))
            .child(shortcut_box(key, move || filled.get(), compact))
            .child(field)
            .into_element()
    } else {
        view()
            .w_full()
            .min_w_0()
            .child(
                field
                    .w_full()
                    .min_w_0()
                    .h_8()
                    .px_3()
                    .py_1()
                    .border_1()
                    .when(!is_desktop(), |e| e.min_h_11())
                    .style_with(move |s| {
                        let s = s
                            .rounded(px(number::radius_lg()))
                            .border_color(color::field())
                            .bg(AdaptiveColor::TRANSPARENT)
                            .text_color(color::foreground())
                            .placeholder_color(color::muted_foreground())
                            .dark(|s| s.bg(color::input().opacity(0.3)));
                        if phone {
                            s.text_size(px(number::text_base()))
                                .line_height(LineHeight::Points(px(number::leading_base())))
                        } else {
                            small(s)
                        }
                    })
                    .focus_visible(|s| {
                        s.ring(px(3.0)).style_with(|s| {
                            s.border_color(color::ring())
                                .ring_color(color::ring().opacity(0.5))
                        })
                    }),
            )
            .into_element()
    }
}

/// The props of [`QuestionnaireError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireErrorProps {}

/// agentui's `QuestionnaireError`: why the question cannot be left yet, an
/// icon and its words, the one place in red; an alert while it shows.
#[component]
pub fn QuestionnaireError(_props: QuestionnaireErrorProps) -> impl IntoElement {
    let q = Q::current();
    let shown = computed(move || q.error.with(Option::is_some));
    view()
        .role(move || {
            if shown.get() {
                AccessibilityRole::Alert
            } else {
                AccessibilityRole::None
            }
        })
        .flex_row()
        .items_start()
        .gap_2()
        .mt_2()
        .style_when(move || !shown.get(), |s| s.hidden())
        .child(
            glyph_stroked(|| IconName::Alert02, Some(IconTone::Destructive), "2")
                .size_4()
                .mt(px(2.0)),
        )
        .child(
            text(move || q.error.get().unwrap_or_default())
                .flex_1()
                .min_w_0()
                .style_with(|s| small(s).text_color(color::destructive())),
        )
}

/// What a QuestionnaireActions tells the buttons in it.
#[derive(Clone, Copy)]
struct ActionsCtx {
    declines: Signal<u32>,
}

/// The props of [`QuestionnaireActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireActionsProps {
    /// The buttons.
    pub children: Prop<Children>,
}

/// agentui's `QuestionnaireActions`: a row of the ways through, at its end;
/// Previous at its start, or a Decline there and Previous with the rest.
#[component]
pub fn QuestionnaireActions(props: QuestionnaireActionsProps) -> impl IntoElement {
    provide_context(ActionsCtx {
        declines: signal(0),
    });
    view()
        .flex_row()
        .flex_wrap()
        .w_full()
        .items_center()
        .justify_end()
        .gap_2()
        .when(is_desktop(), |v| v.min_h_8())
        .when(!is_desktop(), |v| v.min_h_11())
        .child(props.children)
}

fn is_desktop() -> bool {
    matches!(idiom(), Idiom::Desktop)
}

/// Which way through a button is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Previous,
    Skip,
    Next,
    Submit,
}

impl Way {
    fn shown(self, q: Q) -> bool {
        let total = q.total();
        let at = q.index.get();
        match self {
            Way::Previous => total > 1 && at > 0,
            Way::Skip => q.current_definition().is_some_and(|i| !i.is_required()),
            Way::Next => total > 1 && at + 1 < total,
            Way::Submit => total > 0 && at + 1 >= total,
        }
    }

    fn run(self, q: Q) {
        match self {
            Way::Previous => q.previous(),
            Way::Skip => q.skip(),
            Way::Next => q.next(),
            Way::Submit => q.submit(),
        }
    }

    fn default_variant(self) -> ButtonVariant {
        match self {
            Way::Previous | Way::Skip => ButtonVariant::Outline,
            Way::Next | Way::Submit => ButtonVariant::Default,
        }
    }
}

/// A way through: agentui's button, shown where it applies.
fn way_button(
    q: Q,
    way: Way,
    size: Prop<ButtonSize>,
    variant: Prop<Option<ButtonVariant>>,
    label: impl Fn() -> SharedString + 'static,
    style: impl Fn(StyleRefinement) -> StyleRefinement + 'static,
) -> impl IntoElement {
    button()
        .size(size)
        .variant(move || variant.get().unwrap_or(way.default_variant()))
        .on_press(move || way.run(q))
        .style_with(style)
        .style_when(move || !way.shown(q), |s| s.hidden())
        .child(text(label))
}

macro_rules! way_component {
    ($props:ident, $name:ident, $way:expr, $default:literal, $doc:literal) => {
        /// The props of the way through of the same name.
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct $props {
            /// agentui's button `size` (default `"default"`).
            #[prop(default)]
            pub size: Prop<ButtonSize>,
            /// agentui's button `variant` (its own by default).
            pub variant: Prop<Option<ButtonVariant>>,
            /// Its words (default agentui's).
            pub label: Prop<Option<SharedString>>,
        }

        #[doc = $doc]
        #[component]
        pub fn $name(props: $props) -> impl IntoElement {
            let q = Q::current();
            let actions = use_context::<ActionsCtx>();
            way_button(
                q,
                $way,
                props.size,
                props.variant,
                move || props.label.get().unwrap_or_else(|| $default.into()),
                move |s| {
                    // A Previous leads the row, unless a Decline does.
                    if $way == Way::Previous && actions.is_some_and(|a| a.declines.get() == 0) {
                        s.mr(Length::Auto)
                    } else {
                        s
                    }
                },
            )
        }
    };
}

way_component!(
    QuestionnairePreviousProps,
    QuestionnairePrevious,
    Way::Previous,
    "Previous",
    "agentui's `QuestionnairePrevious`: back to the question before, but on the first."
);
way_component!(
    QuestionnaireSkipProps,
    QuestionnaireSkip,
    Way::Skip,
    "Skip",
    "agentui's `QuestionnaireSkip`: on from an optional question, its answer cleared."
);
way_component!(
    QuestionnaireNextProps,
    QuestionnaireNext,
    Way::Next,
    "Next",
    "agentui's `QuestionnaireNext`: on to the next question once this one is answered, but on the last."
);
way_component!(
    QuestionnaireSubmitProps,
    QuestionnaireSubmit,
    Way::Submit,
    "Submit",
    "agentui's `QuestionnaireSubmit`: on the last question, the answers go out."
);

/// The props of [`QuestionnaireDecline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireDeclineProps {
    /// agentui's button `size` (default `"default"`).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// agentui's button `variant` (default `"ghost"`).
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// Its words (default "Decline").
    pub label: Prop<Option<SharedString>>,
}

/// The events of a [`QuestionnaireDecline`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionnaireDeclineEvent {
    /// It was pressed: the reader answers none of it.
    Press,
}

/// agentui's `QuestionnaireDecline`: the way out of the whole
/// questionnaire, a quiet button on any question; at the start of its
/// actions.
#[component]
pub fn QuestionnaireDecline(
    props: QuestionnaireDeclineProps,
    cx: Scope<QuestionnaireDeclineEvent>,
) -> impl IntoElement {
    if let Some(a) = use_context::<ActionsCtx>() {
        a.declines.update(|n| *n += 1);
        cleanup(move || {
            if let Some(n) = a.declines.try_get() {
                a.declines.try_set(n.saturating_sub(1));
            }
        });
    }
    button()
        .size(props.size)
        .variant(props.variant)
        .on_press(move || cx.emit(QuestionnaireDeclineEvent::Press))
        .style_with(|s| s.mr(Length::Auto))
        .child(text(move || {
            props.label.get().unwrap_or_else(|| "Decline".into())
        }))
}

/// The words of a [`QuestionnaireNavigation`] (agentui's
/// `QuestionnaireNavigationLabels`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct QuestionnaireNavigationLabels {
    /// The way out of the whole questionnaire.
    #[prop(default = QuestionnaireNavigationLabels::default().decline)]
    pub decline: SharedString,
    /// Back to the question before.
    #[prop(default = QuestionnaireNavigationLabels::default().previous)]
    pub previous: SharedString,
    /// On from an optional question.
    #[prop(default = QuestionnaireNavigationLabels::default().skip)]
    pub skip: SharedString,
    /// On to the next question.
    #[prop(default = QuestionnaireNavigationLabels::default().next)]
    pub next: SharedString,
    /// The answers go out.
    #[prop(default = QuestionnaireNavigationLabels::default().submit)]
    pub submit: SharedString,
}

impl Default for QuestionnaireNavigationLabels {
    fn default() -> Self {
        Self {
            decline: "Decline".into(),
            previous: "Previous".into(),
            skip: "Skip".into(),
            next: "Next".into(),
            submit: "Submit".into(),
        }
    }
}

/// The props of [`QuestionnaireNavigation`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QuestionnaireNavigationProps {
    /// agentui's button `size` (default `"default"`).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// A Decline first (agentui's `onDecline` given; the TSX face sets it).
    #[prop(default)]
    pub declinable: Prop<bool>,
    /// The progress first, among the buttons (port-only, the TSX
    /// library's `showProgress`).
    #[prop(default)]
    pub show_progress: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<QuestionnaireNavigationLabels>,
}

/// The events of a [`QuestionnaireNavigation`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionnaireNavigationEvent {
    /// Decline was pressed: the reader answers none of it.
    Decline,
}

/// agentui's `QuestionnaireNavigation`: the way through, whatever the
/// question: Previous but on the first, Skip on an optional one, Next but
/// on the last and Submit on it, each only where it applies; a quiet
/// Decline first when `declinable`. On a touch screen the way on goes
/// across first, the others a finger's size on the line under it.
#[component]
pub fn QuestionnaireNavigation(
    props: QuestionnaireNavigationProps,
    cx: Scope<QuestionnaireNavigationEvent>,
) -> impl IntoElement {
    let q = Q::current();
    let touch = !is_desktop();
    let labels = props.labels;
    let declinable = props.declinable;
    let show_progress = props.show_progress;
    let finger = move |s: StyleRefinement| if touch { s.min_h_11().h_11() } else { s };
    let progress_part = move || {
        view()
            .when(!touch, |v| v.mr(Length::Auto))
            .style_when(move || !show_progress.get(), |s| s.hidden())
            .child(progress(q))
    };
    let decline = move || {
        button()
            .size(props.size)
            .variant(ButtonVariant::Ghost)
            .on_press(move || cx.emit(QuestionnaireNavigationEvent::Decline))
            .style_with(move |s| {
                let s = finger(s);
                if show_progress.get() || touch {
                    s
                } else {
                    s.mr(Length::Auto)
                }
            })
            .style_when(move || !declinable.get(), |s| s.hidden())
            .child(text(move || labels.with(|l| l.decline.clone())))
    };
    let secondary_way =
        move |way: Way, label: fn(&QuestionnaireNavigationLabels) -> SharedString| {
            way_button(
                q,
                way,
                props.size,
                Prop::new(None),
                move || labels.with(label),
                move |s| {
                    let s = finger(s);
                    // Previous leads the row with nothing before it.
                    if way == Way::Previous && !touch && !declinable.get() && !show_progress.get() {
                        s.mr(Length::Auto)
                    } else {
                        s
                    }
                },
            )
        };
    let primary_way = move |way: Way, label: fn(&QuestionnaireNavigationLabels) -> SharedString| {
        way_button(
            q,
            way,
            props.size,
            Prop::new(None),
            move || labels.with(label),
            move |s| {
                if touch {
                    s.w_full().min_h_11().h_11()
                } else {
                    s
                }
            },
        )
    };
    if touch {
        view()
            .w_full()
            .flex_col()
            .items_stretch()
            .gap_2()
            .child(primary_way(Way::Next, |l| l.next.clone()))
            .child(primary_way(Way::Submit, |l| l.submit.clone()))
            .child(
                view()
                    .w_full()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(progress_part().flex_1())
                    .child(decline())
                    .child(secondary_way(Way::Previous, |l| l.previous.clone()))
                    .child(secondary_way(Way::Skip, |l| l.skip.clone())),
            )
    } else {
        view()
            .flex_1()
            .min_w_0()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap_2()
            .child(progress_part())
            .child(decline())
            .child(secondary_way(Way::Previous, |l| l.previous.clone()))
            .child(secondary_way(Way::Skip, |l| l.skip.clone()))
            .child(primary_way(Way::Next, |l| l.next.clone()))
            .child(primary_way(Way::Submit, |l| l.submit.clone()))
    }
}

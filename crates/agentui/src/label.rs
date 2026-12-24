//! HTML's label/id association on nsh: the platform mapping of the id
//! namespace agentui's fields rely on (`<label htmlFor="x">` and
//! `<input id="x">`, or a label around its control).
//!
//! nsh names a control by its own label and has no labelled-by, and a
//! component cannot read its children's text. So, per id, a Label registers
//! its text and a control its activation (a checkbox's toggle, an input's
//! focus) and its disabled state: the control reads the text as its name
//! unless it has its own, a press on the Label activates the control, and
//! the Label reads the control's disabled state (CSS's `peer-disabled:`).
//! In a Field (agentui's, [`direct`]) the control is also described, as
//! the TSX library's `fieldAccessibility` did (agentui's plain HTML sets no
//! `aria-describedby`): its own description first, else the Field's error
//! while one shows, else the Field's description ([`describes`],
//! [`described_by`]).
//!
//! The generated components call this module; apps do not need to.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use nsh_core::{element::ElementTarget, prelude::*};

/// What one id has registered.
#[derive(Clone, Copy)]
struct Entry {
    /// The text of the Label naming it.
    text: Signal<Option<SharedString>>,
    /// Whether the control with the id is disabled.
    disabled: Signal<bool>,
}

type Activation = (u64, Rc<dyn Fn()>);

/// The ids of one app (a runtime's global).
#[derive(Clone, Default)]
struct Registry {
    /// Per id its signals and the owner they were made under, disposed with
    /// the entry once neither a Label nor a control holds the id.
    entries: Rc<RefCell<HashMap<SharedString, (Entry, Owner)>>>,
    actions: Rc<RefCell<HashMap<SharedString, Activation>>>,
    /// Who last set an entry's text and disabled state (a registration's token).
    owners: Rc<RefCell<HashMap<(SharedString, Part), u64>>>,
    next: Rc<Cell<u64>>,
}

/// A part of an entry its registrations set.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Text,
    Disabled,
}

/// Sets a part of an entry for a registration, and returns how to reset it
/// once the registration ends. The reset waits for the turn to end and
/// skips an entry set since: a label and its control usually go together,
/// and a write while they are disposed would wake bindings that are going.
fn hold(id: SharedString, part: Part, set: impl FnOnce(Entry)) -> impl FnOnce() + 'static {
    let token = next_token();
    registry()
        .owners
        .borrow_mut()
        .insert((id.clone(), part), token);
    let e = entry(&id);
    untracked(|| set(e));
    move || {
        Owner::detached().run(|| {
            set_timeout(Duration::ZERO, move || {
                let r = registry();
                let current = r.owners.borrow().get(&(id.clone(), part)).copied();
                if current != Some(token) {
                    return;
                }
                r.owners.borrow_mut().remove(&(id.clone(), part));
                match part {
                    Part::Text => e.text.set(None),
                    Part::Disabled => e.disabled.set(false),
                }
                release_if_idle(&id);
            })
        });
    }
}

fn registry() -> Registry {
    untracked(|| global::<Registry>().get())
}

/// The entry of an id, made the first time it is named (its signals live as
/// long as the app: an id is a name, not an owner).
fn entry(id: &SharedString) -> Entry {
    let r = registry();
    if let Some((e, _)) = r.entries.borrow().get(id) {
        return *e;
    }
    let (owner, e) = Owner::detached().run(|| {
        nsh_core::element::create_root(|| Entry {
            text: signal(None),
            disabled: signal(false),
        })
    });
    r.entries.borrow_mut().insert(id.clone(), (e, owner));
    e
}

/// Drops the entry of `id` once no Label, control or activation holds it:
/// nothing reads it then (a control holds its id's disabled state), and a
/// list of fields that come and go does not keep every id it ever had.
fn release_if_idle(id: &SharedString) {
    let r = registry();
    let held = {
        let owners = r.owners.borrow();
        owners.contains_key(&(id.clone(), Part::Text))
            || owners.contains_key(&(id.clone(), Part::Disabled))
    } || r.actions.borrow().contains_key(id);
    if held {
        return;
    }
    let gone = r.entries.borrow_mut().remove(id);
    if let Some((_, owner)) = gone {
        owner.dispose();
    }
}

fn next_token() -> u64 {
    let r = registry();
    let n = r.next.get() + 1;
    r.next.set(n);
    n
}

/// The id a Label without `htmlFor` gives the control it wraps (HTML: a
/// label's labeled control is the one inside it).
#[derive(Clone)]
struct Around(SharedString);

/// A field that names its control directly (agentui's Field, the shape
/// that costs least): a Label in it without `htmlFor` and a control in it
/// without an `id` are associated through it, with no id and no registry
/// (rules.md, "Fields").
#[derive(Clone, Copy)]
struct Direct {
    text: Signal<Option<SharedString>>,
    disabled: Signal<bool>,
    activate: Stored<Option<Rc<dyn Fn()>>>,
    /// The FieldDescription's element.
    description: Signal<Option<ElementRef>>,
    /// The FieldError's element while it shows an error.
    error: Signal<Option<ElementRef>>,
}

/// Makes this component a field whose Label names its control directly.
pub fn direct() {
    provide_context(Direct {
        text: signal(None),
        disabled: signal(false),
        activate: stored(None),
        description: signal(None),
        error: signal(None),
    });
}

/// What describes a Field's control ([`describes`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Description {
    /// A FieldDescription.
    Description,
    /// A FieldError.
    Error,
}

/// Registers a FieldDescription's or a FieldError's element with the Field
/// around it while `shown` holds (an error shows only with a message), so
/// the Field's control is described by it ([`described_by`]). `node` is
/// the element's ref if it has one (its place's); returns the ref to put
/// on the element when it has none. Outside a Field, nothing.
pub fn describes(
    kind: Description,
    node: Option<ElementRef>,
    shown: impl Fn() -> bool + 'static,
) -> Option<ElementRef> {
    let d = use_context::<Direct>()?;
    let own = node.is_none().then(element_ref);
    let node = node.or(own)?;
    let slot = match kind {
        Description::Description => d.description,
        Description::Error => d.error,
    };
    effect(move || {
        let on = shown();
        untracked(|| {
            if on {
                slot.set(Some(node));
            } else if slot.get() == Some(node) {
                slot.set(None);
            }
        });
    });
    cleanup(move || {
        if untracked(|| slot.try_get()).flatten() == Some(node) {
            slot.try_set(None);
        }
    });
    own
}

/// What describes a control in a Field (the TSX library's
/// `fieldAccessibility`): `own` (the control's `accessibilityDescribedBy`)
/// first, else the Field's error while one shows, else its description.
pub fn described_by(
    own: impl Fn() -> Option<ElementTarget> + 'static,
) -> Memo<Option<ElementTarget>> {
    let d = use_context::<Direct>();
    computed(move || {
        own().or_else(|| {
            let d = d?;
            d.error
                .get()
                .or_else(|| d.description.get())
                .and_then(Option::<ElementTarget>::from)
        })
    })
}

/// A Label's side of the association, made in the Label's body: it names
/// the control with `html_for` (else the one inside it) with `text`.
#[derive(Clone, Copy)]
pub struct LabelFor {
    id: Memo<SharedString>,
    direct: Option<Direct>,
}

impl LabelFor {
    /// Activates the control it names (a press on the label).
    pub fn activate(&self) {
        if let Some(d) = self.direct {
            if d.disabled.get_untracked() {
                return;
            }
            if let Some(a) = d.activate.with(|a| a.clone()) {
                a();
            }
            return;
        }
        let id = self.id.get_untracked();
        if entry(&id).disabled.get_untracked() {
            return;
        }
        let action = registry().actions.borrow().get(&id).map(|(_, a)| a.clone());
        if let Some(action) = action {
            action();
        }
    }

    /// Whether the control it names is disabled.
    pub fn disabled(&self) -> bool {
        match self.direct {
            Some(d) => d.disabled.get(),
            None => entry(&self.id.get()).disabled.get(),
        }
    }
}

/// Registers a Label: its text names the control with `html_for`, or,
/// without one, the control inside it.
pub fn label(
    html_for: impl Fn() -> Option<SharedString> + 'static,
    text: impl Fn() -> Option<SharedString> + 'static,
) -> LabelFor {
    // In a field that names its control directly, without `htmlFor`: no id.
    if let Some(d) = use_context::<Direct>().filter(|_| untracked(&html_for).is_none()) {
        effect(move || {
            let t = text();
            untracked(|| d.text.set(t));
        });
        return LabelFor {
            id: computed(SharedString::default),
            direct: Some(d),
        };
    }
    let own: SharedString = format!("agentui-label-{}", next_token()).into();
    let around = untracked(&html_for).unwrap_or_else(|| own.clone());
    provide_context(Around(around));
    let id = computed(move || html_for().unwrap_or_else(|| own.clone()));
    effect(move || {
        let t = text();
        cleanup(hold(id.get(), Part::Text, move |e| e.text.set(t)));
    });
    LabelFor { id, direct: None }
}

/// Registers a control under its `id` (else the Label around it's): what
/// activating it does and whether it is disabled. Returns the text of the
/// Label naming it, its name unless it has its own.
pub fn control(
    id: impl Fn() -> Option<SharedString> + 'static,
    disabled: impl Fn() -> bool + 'static,
    activate: impl Fn() + 'static,
) -> Memo<Option<SharedString>> {
    let around = use_context::<Around>().map(|a| a.0);
    // In a field that names its control directly, without an id or a Label around it: no registry.
    if let Some(d) =
        use_context::<Direct>().filter(|_| around.is_none() && untracked(&id).is_none())
    {
        d.activate.replace(Some(Rc::new(activate)));
        effect(move || {
            let v = disabled();
            untracked(|| d.disabled.set(v));
        });
        return computed(move || d.text.get());
    }
    let key = computed(move || id().or_else(|| around.clone()));
    let activate: Rc<dyn Fn()> = Rc::new(activate);
    effect(move || {
        let Some(k) = key.get() else { return };
        let token = next_token();
        registry()
            .actions
            .borrow_mut()
            .insert(k.clone(), (token, activate.clone()));
        cleanup(move || {
            let r = registry();
            let mut actions = r.actions.borrow_mut();
            if actions.get(&k).is_some_and(|(t, _)| *t == token) {
                actions.remove(&k);
            }
        });
    });
    effect(move || {
        let Some(k) = key.get() else { return };
        let d = disabled();
        cleanup(hold(k, Part::Disabled, move |e| e.disabled.set(d)));
    });
    computed(move || key.get().and_then(|k| entry(&k).text.get()))
}

/// The name HTML's fieldset takes from its legend.
#[derive(Clone, Copy)]
struct Legend(Signal<Option<SharedString>>);

#[derive(Clone, Copy)]
pub(crate) struct FieldSibling {
    pub child: nsh_core::element::Child,
    pub position: nsh_core::element::Position,
    pub legends: Signal<Vec<usize>>,
}

impl FieldSibling {
    pub(crate) fn direct(host: nsh_core::NodeId) -> Option<Self> {
        use_context::<Self>().filter(|part| crate::node::is_child_host(part.child, host))
    }

    pub(crate) fn mark_legend(self, enabled: impl Fn() -> bool + 'static) {
        effect(move || {
            if enabled() {
                let index = self.position.index();
                self.legends.update(|indices| indices.push(index));
                cleanup(move || {
                    if let Some(mut indices) = self.legends.try_get()
                        && let Some(at) = indices.iter().position(|i| *i == index)
                    {
                        indices.swap_remove(at);
                        self.legends.try_set(indices);
                    }
                });
            }
        });
    }

    pub(crate) fn follows_legend(self) -> bool {
        self.position
            .index()
            .checked_sub(1)
            .is_some_and(|previous| self.legends.with(|indices| indices.contains(&previous)))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FieldDisabled(pub(crate) Prop<bool>);

pub(crate) fn balance_description(
    run: nsh_core::element::Text,
    available: Signal<f32>,
    horizontal: impl Fn() -> bool + Copy + 'static,
) -> nsh_core::element::Text {
    let width = signal(None::<f32>);
    let trial = stored(None::<(usize, u32)>);
    effect(move || {
        let _ = (available.get(), horizontal());
        trial.replace(None);
        width.set(None);
    });
    run.on_text_layout(move |geometry| {
        if !horizontal() {
            return;
        }
        let lines = geometry.lines();
        let end = lines.last().map_or(0, |line| line.end);
        if let Some((count, previous_end)) = trial.get() {
            if previous_end == end {
                if lines.len() > count {
                    width.set(None);
                }
                return;
            }
            trial.replace(None);
            width.set(None);
            return;
        }
        if (2..=6).contains(&lines.len()) {
            let total: f32 = lines.iter().map(|line| line.width.0).sum();
            let longest = lines.iter().map(|line| line.width.0).fold(0.0, f32::max);
            let average = total / lines.len() as f32;
            trial.replace(Some((lines.len(), end)));
            width.set(Some(((average + longest) / 2.0).ceil()));
        }
    })
    .style_with(move |style| match width.get() {
        Some(points) => style.max_w(px(points)),
        None => style,
    })
}

/// A fieldset (agentui's FieldSet): the name its legend gives it, a
/// context its FieldLegend sets while mounted.
pub fn fieldset() -> Signal<Option<SharedString>> {
    let name = signal(None);
    provide_context(Legend(name));
    name
}

/// A legend (agentui's FieldLegend): its text names the fieldset around it
/// while it is mounted.
pub fn legend(text: impl Fn() -> Option<SharedString> + 'static) {
    let Some(Legend(name)) = use_context::<Legend>() else {
        return;
    };
    effect(move || {
        let t = text();
        name.try_set(t);
    });
    cleanup(move || {
        name.try_set(None);
    });
}

/// How many checked controls an element holds (CSS's `has-data-checked:`
/// on a FieldLabel around a choice card's checkbox or radio).
#[derive(Clone, Copy)]
struct CheckedInside(Signal<u32>);

/// Makes this component an element whose classes test a checked control
/// inside it: the count of those, which the controls keep.
pub fn checked_inside() -> Signal<u32> {
    let count = signal(0u32);
    provide_context(CheckedInside(count));
    count
}

/// A control with a checked state (a checkbox, a radio, a switch) counts
/// itself in the element around it that tests one ([`checked_inside`])
/// while `checked` holds. Nothing where no such element is around.
pub fn report_checked(checked: impl Fn() -> bool + 'static) {
    let Some(CheckedInside(count)) = use_context::<CheckedInside>() else {
        return;
    };
    let counted = stored(false);
    effect(move || {
        let now = checked();
        if counted.replace(now) != now
            && let Some(n) = untracked(|| count.try_get())
        {
            count.try_set(if now { n + 1 } else { n.saturating_sub(1) });
        }
    });
    cleanup(move || {
        if counted.get()
            && let Some(n) = count.try_get()
        {
            count.try_set(n.saturating_sub(1));
        }
    });
}

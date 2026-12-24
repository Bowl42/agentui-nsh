//! The ref of agentui's text fields (Input, Textarea): React's `ref`
//! forwarded to the `<input>`, as the component's methods. The surface is
//! React Native TextInput's (`focus`, `blur`, `clear`, `isFocused`,
//! `setSelection`) plus nsh's input methods (`insertText`, `selectAll`).
//!
//! The generated components make it; apps call it through their ref.

use std::rc::Rc;

use nsh_core::prelude::*;

/// Backing target of a [`TextInputMethods`] handle.
#[derive(Clone)]
struct TextInputTarget {
    field: ElementRef,
    focused: Signal<bool>,
    clear: Rc<dyn Fn()>,
}

/// Slot context provided by a component wrapping a text field
/// (`InputGroupInput`, `InputGroupTextarea`, `ViewerFilter`) so its
/// descendant [`Input`] or [`Textarea`] forwards its [`TextInputMethods`]
/// through the wrapper's ref. Nested slots chain to their parent so
/// multi-level wrappers (`ViewerFilter` → `InputGroupInput` → `Input`)
/// all receive the field.
#[derive(Clone)]
pub struct TextInputSlot {
    target: Stored<Option<TextInputTarget>>,
    parent: Option<Rc<TextInputSlot>>,
}

impl TextInputSlot {
    fn fill(&self, target: &TextInputTarget) {
        self.target.replace(Some(target.clone()));
        if let Some(parent) = &self.parent {
            parent.fill(target);
        }
    }
}

/// Provides a [`TextInputSlot`] for a wrapper component around a text field.
pub fn provide_slot() -> TextInputSlot {
    let parent = use_context::<TextInputSlot>().map(Rc::new);
    let slot = TextInputSlot {
        target: stored(None),
        parent,
    };
    provide_context(slot.clone());
    slot
}

enum TextInputHandle {
    Direct(TextInputTarget),
    Slot(Stored<Option<TextInputTarget>>),
}

/// The methods of a text field's ref (React Native TextInput's).
pub struct TextInputMethods {
    handle: TextInputHandle,
}

impl TextInputMethods {
    /// The methods of `field`, whose focus `focused` follows; `clear`
    /// empties its text. Also fills any enclosing [`TextInputSlot`].
    pub fn new(field: ElementRef, focused: Signal<bool>, clear: impl Fn() + 'static) -> Self {
        let target = TextInputTarget {
            field,
            focused,
            clear: Rc::new(clear),
        };
        if let Some(slot) = use_context::<TextInputSlot>() {
            slot.fill(&target);
        }
        Self {
            handle: TextInputHandle::Direct(target),
        }
    }

    /// Forwarded methods backed by a [`TextInputSlot`] populated by a
    /// descendant `Input` or `Textarea`.
    pub fn from_slot(slot: TextInputSlot) -> Self {
        Self {
            handle: TextInputHandle::Slot(slot.target),
        }
    }

    fn with_target<R>(&self, f: impl FnOnce(&TextInputTarget) -> R) -> Option<R> {
        match &self.handle {
            TextInputHandle::Direct(t) => Some(f(t)),
            TextInputHandle::Slot(slot) => slot.try_with(|t| t.as_ref().map(f)).flatten(),
        }
    }
}

#[methods]
impl TextInputMethods {
    /// Takes the keyboard focus (React Native's `focus`).
    pub fn focus(&self) {
        self.with_target(|t| t.field.focus());
    }

    /// Gives up the keyboard focus (React Native's `blur`).
    pub fn blur(&self) {
        self.with_target(|t| t.field.blur());
    }

    /// Empties its text (React Native's `clear`); a controlled field shows
    /// its value again once the app passes one.
    pub fn clear(&self) {
        self.with_target(|t| (t.clear)());
    }

    /// Whether it has the keyboard focus (React Native's `isFocused`).
    pub fn is_focused(&self) -> bool {
        self.with_target(|t| t.focused.get_untracked())
            .unwrap_or(false)
    }

    /// Selects from `start` to `end`, in characters; equal, the caret
    /// (React Native's `setSelection`).
    pub fn set_selection(&self, start: u32, end: u32) {
        self.with_target(|t| t.field.set_selection(start, end));
    }

    /// Types `text` at the caret, over the selection (nsh's `insertText`).
    pub fn insert_text(&self, text: String) {
        self.with_target(|t| t.field.insert_text(text));
    }

    /// Selects all its text (nsh's `selectAll`).
    pub fn select_all(&self) {
        self.with_target(|t| t.field.select_all());
    }
}

/// The keyboard an `<input>`'s `type` and `inputMode` ask for (HTML's
/// mapping of both to a virtual keyboard; `inputMode` wins).
pub fn keyboard(kind: Option<&str>, input_mode: Option<&str>) -> KeyboardType {
    match input_mode.or(kind) {
        Some("numeric") => KeyboardType::Numeric,
        Some("decimal") => KeyboardType::Decimal,
        Some("number") => KeyboardType::Number,
        Some("email") => KeyboardType::Email,
        Some("tel") => KeyboardType::Phone,
        Some("url") => KeyboardType::Url,
        _ => KeyboardType::Default,
    }
}

/// What the Return key says for HTML's `enterKeyHint`.
pub fn return_key(hint: Option<&str>) -> ReturnKeyType {
    match hint {
        Some("done") => ReturnKeyType::Done,
        Some("go") => ReturnKeyType::Go,
        Some("next") => ReturnKeyType::Next,
        Some("search") => ReturnKeyType::Search,
        Some("send") => ReturnKeyType::Send,
        _ => ReturnKeyType::Default,
    }
}

/// What HTML's `autoCapitalize` capitalizes (sentences without one).
pub fn capitalize(mode: Option<&str>) -> AutoCapitalize {
    match mode {
        Some("none" | "off") => AutoCapitalize::None,
        Some("words") => AutoCapitalize::Words,
        Some("characters") => AutoCapitalize::Characters,
        _ => AutoCapitalize::Sentences,
    }
}

/// A group around a text field (agentui's InputGroup): its add-ons focus
/// the field when pressed (no DOM query: the field joins the group where
/// it is made), and the group's classes read the field's state
/// (`has-[[data-slot=input-group-control]:disabled]`, an invalid field)
/// and what the group holds (an add-on by its `align`, a textarea).
#[derive(Clone, Copy)]
pub struct FieldGroup {
    field: Stored<Option<ElementRef>>,
    disabled: Signal<u32>,
    invalid: Signal<u32>,
    held: Signal<Vec<(&'static str, u32)>>,
}

impl FieldGroup {
    /// Moves the keyboard focus to the group's field, if it has one.
    pub fn focus(self) {
        if let Some(field) = self.field.get() {
            field.focus();
        }
    }

    /// Its field is disabled (bound).
    pub fn disabled(self) -> bool {
        self.disabled.get() > 0
    }

    /// A field in it is invalid (bound).
    pub fn invalid(self) -> bool {
        self.invalid.get() > 0
    }

    /// It holds a part of kind `what` (`"align=block-end"`, `"textarea"`; bound).
    pub fn holds(self, what: &str) -> bool {
        self.held
            .with(|h| h.iter().any(|(k, n)| *k == what && *n > 0))
    }

    /// Counts a part of kind `what` in while this component is mounted.
    pub fn hold(self, what: &'static str) {
        let held = self.held;
        let add = move |d: i64| {
            let Some(mut h) = held.try_get() else { return };
            match h.iter_mut().find(|(k, _)| *k == what) {
                Some((_, n)) => *n = (i64::from(*n) + d).max(0) as u32,
                None if d > 0 => h.push((what, 1)),
                None => return,
            }
            held.try_set(h);
        };
        untracked(|| add(1));
        cleanup(move || add(-1));
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Addon {
    buttons: Signal<u32>,
    keys: Signal<u32>,
}

impl Addon {
    pub(crate) fn margin(self) -> f32 {
        if self.keys.get() > 0 {
            -0.15 * crate::theme::rem()
        } else if self.buttons.get() > 0 {
            -0.3 * crate::theme::rem()
        } else {
            0.0
        }
    }
}

pub(crate) fn addon() -> Addon {
    Addon {
        buttons: signal(0),
        keys: signal(0),
    }
}

#[derive(Clone, Copy)]
struct AddonChild(Addon, nsh_core::element::Child);

impl Addon {
    pub(crate) fn place(self, child: nsh_core::element::Child) -> AnyElement {
        crate::node::provided(move || provide_context(AddonChild(self, child)), || child)
    }
}

pub(crate) fn addon_child(button: bool, host: nsh_core::NodeId) {
    let Some(AddonChild(addon, child)) = use_context::<AddonChild>() else {
        return;
    };
    if !crate::node::is_child_host(child, host) {
        return;
    }
    let count = if button { addon.buttons } else { addon.keys };
    count.update(|n| *n += 1);
    cleanup(move || {
        if let Some(n) = count.try_get() {
            count.try_set(n.saturating_sub(1));
        }
    });
}

/// Makes this component a field group.
pub fn provide_group() -> FieldGroup {
    let group = FieldGroup {
        field: stored(None),
        disabled: signal(0),
        invalid: signal(0),
        held: signal(Vec::new()),
    };
    provide_context(group);
    group
}

/// The field group around this component, if any.
pub fn group() -> Option<FieldGroup> {
    use_context::<FieldGroup>()
}

/// Joins the field group around it, if any: `field` is what its add-ons
/// focus, `disabled` and `invalid` its states the group's classes read,
/// `textarea` whether it is one (`has-[>textarea]`). It joins the form
/// around it too (crate::form: a dialog focuses its first field).
pub fn join_group(
    field: ElementRef,
    textarea: bool,
    disabled: impl Fn() -> bool + 'static,
    invalid: impl Fn() -> bool + 'static,
) {
    if let Some(form) = crate::form::current() {
        form.join(field);
    }
    let Some(g) = group() else { return };
    g.field.replace(Some(field));
    if textarea {
        g.hold("textarea");
    }
    let count = |n: Signal<u32>, on: Memo<bool>| {
        effect(move || {
            if on.get() {
                untracked(|| n.update(|n| *n += 1));
                cleanup(move || {
                    if let Some(v) = n.try_get() {
                        n.try_set(v.saturating_sub(1));
                    }
                });
            }
        });
    };
    count(g.disabled, computed(disabled));
    count(g.invalid, computed(invalid));
}

//! agentui's `use-fold`: what the reader opened and closed, by key
//! (`"<id>:project"`, `"<id>:children"`, `"<id>:group"`), kept for the
//! folds under a [`FoldStore`] so a row that unmounts (scrolled out of a
//! virtualized list) and mounts again is as the reader left it. One signal
//! of the choices: its readers are the lists' row memos, which read every
//! fold they show in one run, never a row each.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes};
use nsh_core::{JsonValue, prelude::*};

/// Ordered map of disclosure choices (`Record<string, boolean>` in JS),
/// preserving insertion order so persistence callbacks emit deterministic JSON.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoldChoices(pub Vec<(SharedString, bool)>);

impl FoldChoices {
    /// Converts to a lookup map.
    pub fn into_map(self) -> HashMap<SharedString, bool> {
        self.0.into_iter().collect()
    }
}

impl From<HashMap<SharedString, bool>> for FoldChoices {
    fn from(map: HashMap<SharedString, bool>) -> Self {
        Self(map.into_iter().collect())
    }
}

impl JsValue for FoldChoices {
    fn ts_type(_types: &mut TsTypes) -> String {
        "Record<string, boolean>".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Self::default());
        }
        if value.kind() != JsKind::Object {
            return Err(value.expected("an object of booleans"));
        }
        let JsonValue::Object(fields) = value.to_json()? else {
            return Err(value.expected("an object of booleans"));
        };
        let mut out = Vec::with_capacity(fields.len());
        for (key, v) in fields {
            match v {
                JsonValue::Bool(b) => out.push((SharedString::from(key), b)),
                other => return Err(PropError::expected("a boolean", &other)),
            }
        }
        Ok(Self(out))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, value) in &self.0 {
            let v = value.to_js(host)?.into_raw();
            host.set_field(object.get().raw(), key.as_str(), v)?;
        }
        Ok(object)
    }
}

/// Told the reader's choices when they change.
type OnFoldChange = Rc<dyn Fn(FoldChoices)>;

/// The reader's choices by key (agentui's `FoldStore`), provided by
/// [`provide_fold_store`] or [`FoldProvider`], or made by the first reader
/// without one.
#[derive(Clone, Copy)]
pub struct FoldStore {
    choices: Signal<HashMap<SharedString, bool>>,
    order: Stored<RefCell<Vec<SharedString>>>,
    on_change: Stored<Option<OnFoldChange>>,
}

impl FoldStore {
    /// A store holding `initial` (agentui's `FoldProvider` `defaultValue`).
    pub fn new(initial: HashMap<SharedString, bool>) -> Self {
        let order = initial.keys().cloned().collect();
        Self {
            choices: signal(initial),
            order: stored(RefCell::new(order)),
            on_change: stored(None),
        }
    }

    /// A store holding ordered `initial` choices and notifying `on_change`
    /// whenever a choice changes.
    pub fn with_listener(initial: FoldChoices, on_change: impl Fn(FoldChoices) + 'static) -> Self {
        let mut order = Vec::with_capacity(initial.0.len());
        let mut map = HashMap::with_capacity(initial.0.len());
        for (k, v) in initial.0 {
            if !map.contains_key(&k) {
                order.push(k.clone());
            }
            map.insert(k, v);
        }
        Self {
            choices: signal(map),
            order: stored(RefCell::new(order)),
            on_change: stored(Some(Rc::new(on_change))),
        }
    }

    /// The reader's choice for `key`, if they made one (tracked).
    pub fn get(&self, key: &str) -> Option<bool> {
        self.choices.with(|c| c.get(key).copied())
    }

    /// `key`'s fold, the reader's choice or else `open` (agentui's `useFold`).
    pub fn open(&self, key: &str, open: bool) -> bool {
        self.get(key).unwrap_or(open)
    }

    /// Sets `key`'s choice; nothing where it is already so.
    pub fn set(&self, key: impl Into<SharedString>, open: bool) {
        let key = key.into();
        if self
            .choices
            .with_untracked(|c| c.get(&key).copied() == Some(open))
        {
            return;
        }
        self.choices.update(|c| {
            if !c.contains_key(&key) {
                self.order.with(|o| o.borrow_mut().push(key.clone()));
            }
            c.insert(key, open);
        });
        let snapshot = self.ordered_choices();
        let cb = self.on_change.with(|cb| cb.clone());
        if let Some(cb) = cb {
            cb(snapshot);
        }
    }

    /// Every choice made (agentui's `onValueChange`'s value).
    pub fn choices(&self) -> HashMap<SharedString, bool> {
        self.choices.get()
    }

    /// Choices in insertion order.
    pub fn ordered_choices(&self) -> FoldChoices {
        let map = self.choices.get_untracked();
        let entries = self.order.with(|order| {
            order
                .borrow()
                .iter()
                .filter_map(|k| map.get(k).copied().map(|v| (k.clone(), v)))
                .collect()
        });
        FoldChoices(entries)
    }
}

/// Provides a store for the folds under it.
pub fn provide_fold_store(initial: HashMap<SharedString, bool>) -> FoldStore {
    let store = FoldStore::new(initial);
    provide_context(store);
    store
}

/// The store around, or one of the caller's own (agentui's `useFold`
/// without a provider: choices last as long as the component).
pub fn use_fold_store() -> FoldStore {
    use_context::<FoldStore>().unwrap_or_else(|| FoldStore::new(HashMap::new()))
}

#[derive(Clone, Copy)]
pub(crate) struct FoldFind {
    pub current: Memo<Option<crate::components::ConversationMatch>>,
    pub query: Memo<SharedString>,
}

/// Only the identified conversation item may reveal its current match.
pub(crate) fn use_fold_match()
-> impl Fn(Option<&str>) -> Option<crate::components::ConversationMatch> + Copy {
    let scope = use_context::<FoldFind>();
    move |id| {
        let id = id?;
        scope?.current.get().filter(|found| found.id.as_str() == id)
    }
}

/// Read the active query for the selected conversation item.
pub fn use_fold_find() -> impl Fn(Option<&str>) -> Option<SharedString> + Copy {
    let scope = use_context::<FoldFind>();
    let selected = use_fold_match();
    move |id| {
        selected(id)?;
        Some(scope?.query.get())
    }
}

/// The props of [`FoldProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FoldProviderProps {
    /// Initial choices by key (`defaultValue`).
    #[prop(default)]
    pub default_value: Prop<FoldChoices>,
    /// Subtree whose folds share this store.
    pub children: Prop<Children>,
}

/// The events of [`FoldProvider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FoldProviderEvent {
    /// A fold choice changed (`onValueChange`).
    ValueChange(FoldChoices),
}

/// Imperative handle on [`FoldProvider`] so callers (and JS hooks) can read
/// and update the Rust [`FoldStore`] directly.
#[derive(Clone, Copy)]
pub struct FoldProviderMethods {
    store: FoldStore,
}

#[methods]
impl FoldProviderMethods {
    /// Sets `key`'s fold choice on the provider's store.
    pub fn set(&self, key: String, open: bool) {
        self.store.set(SharedString::from(key), open);
    }

    /// Reads `key`'s current fold choice (untracked snapshot).
    pub fn get(&self, key: String) -> Option<bool> {
        self.store
            .choices
            .with_untracked(|c| c.get(key.as_str()).copied())
    }

    /// Snapshot of all fold choices in insertion order.
    pub fn choices(&self) -> FoldChoices {
        self.store.ordered_choices()
    }
}

/// Remembers disclosure choices for its subtree (`FoldProvider`), keeping
/// keyed choices across unmounts and reporting changes via `onValueChange`.
#[component(methods = FoldProviderMethods)]
pub fn FoldProvider(props: FoldProviderProps, cx: Scope<FoldProviderEvent>) -> impl IntoElement {
    let initial = untracked(|| props.default_value.get());
    let store = FoldStore::with_listener(initial, move |choices| {
        cx.emit(FoldProviderEvent::ValueChange(choices));
    });
    provide_context(store);
    cx.methods(FoldProviderMethods { store });
    view().child(props.children)
}

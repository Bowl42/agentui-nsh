//! Functions a struct of labels holds: agentui's `more: (n: number) =>
//! string` beside its text labels.
//!
//! A [`Func`] is Rust's closure behind an `Rc`, compared by pointer, so a
//! labels struct stays `Clone + PartialEq` (a prop's value) and a caller
//! that keeps one struct does not wake its readers. It is called as the
//! function it holds: `(labels.more)(3.0)`.
//!
//! TSX adapters pass function labels separately through [`FormatLabels`].
//! While the JS callback resolves, the label stays empty.

use std::{collections::VecDeque, fmt, ops::Deref, rc::Rc};

use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::prelude::*;

/// A function of a struct of labels: `Func<dyn Fn(f64) -> SharedString>`.
pub struct Func<F: ?Sized>(pub Rc<F>);

impl<F: ?Sized> Clone for Func<F> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<F: ?Sized> PartialEq for Func<F> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<F: ?Sized> fmt::Debug for Func<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Func")
    }
}

impl<F: ?Sized> Deref for Func<F> {
    type Target = F;

    fn deref(&self) -> &F {
        &self.0
    }
}

impl<F: ?Sized + 'static> JsValue for Func<F> {
    fn ts_type(_types: &mut TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Err(PropError(
            "a function label is given in Rust; TSX keeps its default".into(),
        ))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// An optional function a context gives its readers (agentui's `onX:
/// ((v: T) => void) | undefined`): a memo of it while the app gives one,
/// `None` while it does not.
pub type MaybeFunc<F> = Memo<Option<Func<F>>>;

type FormatCallback = nsh_core::element::Callback<(String, String, String), SharedString>;

/// A JS label function called on the next script turn.
#[derive(Clone, Debug)]
pub struct LabelCallback(Rc<FormatCallback>);

type LabelKey = (&'static str, String, String);

const LABEL_CAPACITY: usize = 128;

enum LabelLookup {
    Ready(SharedString),
    Waiting,
    Request(u64),
}

#[derive(Default, Debug)]
struct LabelCache {
    completed: VecDeque<(LabelKey, SharedString)>,
    pending: Vec<(u64, LabelKey, Option<SharedString>)>,
    sequence: u64,
    last_obsolete: u64,
    callback: std::rc::Weak<FormatCallback>,
}

impl LabelCache {
    fn lookup(&mut self, key: &LabelKey) -> LabelLookup {
        if let Some(index) = self.completed.iter().position(|entry| &entry.0 == key) {
            let entry = self.completed.remove(index).unwrap();
            let label = entry.1.clone();
            self.completed.push_back(entry);
            return LabelLookup::Ready(label);
        }
        // Reserve room for every reply in this batch. A reader waiting for
        // capacity retries on the same notification as the pending readers.
        if self.pending.len() == LABEL_CAPACITY
            || self
                .pending
                .iter()
                .any(|(id, k, _)| *id > self.last_obsolete && k == key)
        {
            return LabelLookup::Waiting;
        }
        self.sequence += 1;
        self.pending.push((self.sequence, key.clone(), None));
        LabelLookup::Request(self.sequence)
    }

    fn finish(&mut self, request: u64, label: SharedString) -> bool {
        let Some(entry) = self.pending.iter_mut().find(|entry| entry.0 == request) else {
            return false;
        };
        entry.2 = Some(label);
        if self.pending.iter().any(|entry| entry.2.is_none()) {
            return false;
        }
        // Publish the whole batch together. Even a cache hit during the
        // batch cannot promote an old label over a still unread reply.
        for (id, key, value) in self.pending.drain(..) {
            if id <= self.last_obsolete {
                continue;
            }
            if self.completed.len() == LABEL_CAPACITY {
                self.completed.pop_front();
            }
            self.completed.push_back((key, value.unwrap()));
        }
        true
    }
}

/// One notification per mounted consumer, shared across all its label functions.
#[derive(Clone, Copy)]
pub(crate) struct LabelUpdates {
    owner: Owner,
    revision: Signal<u64>,
    cache: Stored<Rc<std::cell::RefCell<LabelCache>>>,
}

impl LabelUpdates {
    pub(crate) fn new() -> Self {
        Self {
            owner: Owner::current(),
            revision: signal(0),
            cache: stored(Default::default()),
        }
    }
}

impl PartialEq for LabelCallback {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl JsValue for LabelCallback {
    fn ts_type(types: &mut TsTypes) -> String {
        <FormatCallback as nsh_core::element::Arg>::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        <FormatCallback as nsh_core::element::Arg>::from_js(value)
            .map(|callback| Self(Rc::new(callback)))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// Function labels supplied by a viewer adapter.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct FormatLabels {
    /// Names for which the caller provided a formatter.
    pub names: Vec<SharedString>,
    /// Formats one or two arguments encoded as strings.
    pub format: LabelCallback,
}

impl FormatLabels {
    pub(crate) fn formatter(
        &self,
        updates: LabelUpdates,
        name: &'static str,
    ) -> Option<impl Fn(String, String, SharedString) -> SharedString + use<>> {
        if !self.names.iter().any(|key| key.as_str() == name) {
            return None;
        }
        let callback = self.format.0.clone();
        let cache = updates.cache.get();
        let identity = Rc::downgrade(&callback);
        if !cache.borrow().callback.ptr_eq(&identity) {
            let mut state = cache.borrow_mut();
            state.completed.clear();
            state.last_obsolete = state.sequence;
            state.callback = identity;
        }
        Some(
            move |first: String, second: String, fallback: SharedString| {
                let key = (name, first, second);
                let lookup = cache.borrow_mut().lookup(&key);
                let request = match lookup {
                    LabelLookup::Ready(label) => return label,
                    LabelLookup::Waiting => {
                        updates.revision.get();
                        return SharedString::default();
                    }
                    LabelLookup::Request(id) => id,
                };
                updates.revision.get();
                let pending = Rc::downgrade(&cache);
                updates.owner.run(|| {
                    let reply = callback.call_async((name.to_string(), key.1, key.2));
                    spawn(async move {
                        let label = reply.await.unwrap_or(fallback);
                        let Some(cache) = pending.upgrade() else {
                            return;
                        };
                        let publish = cache.borrow_mut().finish(request, label);
                        if publish {
                            updates.revision.update(|version| *version += 1);
                        }
                    });
                });
                SharedString::default()
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_page_labels_survive_capacity_and_out_of_order_replies() {
        let mut cache = LabelCache::default();
        let count = LABEL_CAPACITY * 2 + 7;
        let mut waiting = (1..=count).collect::<Vec<_>>();
        let mut requests = 0;
        for _ in 0..=count.div_ceil(LABEL_CAPACITY) {
            let mut batch = Vec::new();
            waiting.retain(|page| {
                let key = ("pageName", page.to_string(), count.to_string());
                match cache.lookup(&key) {
                    LabelLookup::Ready(label) => {
                        assert_eq!(label.as_str(), format!("Sheet {page}"));
                        false
                    }
                    LabelLookup::Request(id) => {
                        assert!(matches!(cache.lookup(&key), LabelLookup::Waiting));
                        batch.push((id, *page));
                        true
                    }
                    LabelLookup::Waiting => true,
                }
            });
            assert!(batch.len() <= LABEL_CAPACITY);
            requests += batch.len();
            while let Some((id, page)) = batch.pop() {
                let notify = cache.finish(id, format!("Sheet {page}").into());
                assert_eq!(notify, batch.is_empty());
                assert!(cache.completed.len() <= LABEL_CAPACITY);
            }
        }
        assert!(waiting.is_empty());
        assert!(cache.pending.is_empty());
        assert_eq!(requests, count);
    }

    #[test]
    fn replacing_a_formatter_ignores_late_replies_for_the_same_key() {
        let mut cache = LabelCache::default();
        let key = ("pageName", "1".to_owned(), "2".to_owned());
        let LabelLookup::Request(old) = cache.lookup(&key) else {
            panic!("expected the first formatter request");
        };
        cache.last_obsolete = cache.sequence;
        let LabelLookup::Request(new) = cache.lookup(&key) else {
            panic!("expected the replacement formatter request");
        };
        assert!(!cache.finish(new, "Sheet 1".into()));
        assert!(cache.finish(old, "Page 1".into()));
        assert!(matches!(cache.lookup(&key), LabelLookup::Ready(s) if s.as_str() == "Sheet 1"));
    }

    #[test]
    fn called_as_its_function_and_equal_by_pointer() {
        let more: Func<dyn Fn(f64) -> SharedString> =
            Func(Rc::new(|n: f64| SharedString::from(format!("{n} more"))));
        assert_eq!((more)(3.0), SharedString::from("3 more"));
        assert_eq!(more, more.clone());
        let other: Func<dyn Fn(f64) -> SharedString> =
            Func(Rc::new(|n: f64| SharedString::from(format!("{n} more"))));
        assert_ne!(more, other);
    }
}

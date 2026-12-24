//! A list the app gives a component, shared rather than copied: the
//! sidebar's projects, groups and conversations (tools/tsx2rs rules.md
//! 11.5, "AgentAppSidebar"). nsh keeps a prop the parent binds in a signal
//! of the instance's own, which takes a copy of each new value: a `Vec` of
//! 1,000 sessions is cloned, compared and dropped twice per change. A
//! [`Shared`] is the app's `Vec` behind an `Rc`: cloned by its pointer,
//! equal when it is the same list (the app gives a new one when anything in
//! it changes, as agentui's React props do), read as a slice.

use std::{fmt, ops::Deref, rc::Rc};

use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::prelude::*;

/// A list of `T` the app gave, shared: `Shared::from(vec)`, read as `&[T]`.
pub struct Shared<T>(Rc<Vec<T>>);

impl<T> Shared<T> {
    /// The app's list, taken as it is (no copy).
    pub fn new(items: Vec<T>) -> Self {
        Self(Rc::new(items))
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// The same list (a new one from the app is a change, as a new array is
/// to React).
impl<T> PartialEq for Shared<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Default for Shared<T> {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl<T: fmt::Debug> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T> Deref for Shared<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T> From<Vec<T>> for Shared<T> {
    fn from(items: Vec<T>) -> Self {
        Self::new(items)
    }
}

/// A JS array, as a `Vec`'s.
impl<T: JsValue> JsValue for Shared<T> {
    fn ts_type(types: &mut TsTypes) -> String {
        Vec::<T>::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Vec::<T>::from_js(value).map(Self::new)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_when_the_same_list_and_read_as_a_slice() {
        let list = Shared::from(vec![1, 2, 3]);
        assert_eq!(list, list.clone());
        assert_ne!(list, Shared::from(vec![1, 2, 3]));
        assert_eq!(list.len(), 3);
        assert_eq!(Some(&list).map(|l| &l[..]), Some(&[1, 2, 3][..]));
    }
}

//! An answer the app sends back for an event the component awaits: agentui's
//! `await onCreateFolder(parent, name)`, a callback prop returning a promise
//!.
//!
//! nsh's events are one way and its main thread never waits for app code,
//! so the component emits the event with a [`Reply`] in it and awaits the
//! [`Replied`] it kept, in a task it owns (`spawn`): the task, and the
//! wait, end with the component. The app answers when its work is done,
//! [`Reply::ok`] or [`Reply::fail`] with a message to show, as a promise
//! resolves or rejects; an app that drops the reply without answering (a
//! handler that did its work at once, or none) answers `Ok` with the
//! value's default, as a handler returning nothing does in agentui. The
//! first answer counts; the reply's clones share it.
//!
//! In TypeScript the reply is `undefined`: a TSX handler cannot answer, so
//! its event resolves as it returns.

use std::{
    cell::RefCell,
    fmt,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
};

use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::prelude::*;

struct Slot<T> {
    value: Option<Result<T, SharedString>>,
    answered: bool,
    waker: Option<Waker>,
}

impl<T> Slot<T> {
    fn deliver(&mut self, value: Result<T, SharedString>) {
        if self.answered {
            return;
        }
        self.answered = true;
        self.value = Some(value);
        if let Some(w) = self.waker.take() {
            w.wake();
        }
    }
}

/// What answers when the last clone of a reply goes unanswered.
struct Sender<T: Default>(Rc<RefCell<Slot<T>>>);

impl<T: Default> Drop for Sender<T> {
    fn drop(&mut self) {
        self.0.borrow_mut().deliver(Ok(T::default()));
    }
}

/// The app's side: carried by the event, answered once.
pub struct Reply<T: Default + 'static>(Rc<Sender<T>>);

impl<T: Default + 'static> Clone for Reply<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Default + 'static> PartialEq for Reply<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T: Default + 'static> fmt::Debug for Reply<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Reply")
    }
}

impl<T: Default + 'static> Reply<T> {
    /// The work is done: the component goes on with `value`.
    pub fn ok(&self, value: T) {
        (self.0).0.borrow_mut().deliver(Ok(value));
    }

    /// The work failed: the component shows `message` (agentui's rejection's).
    pub fn fail(&self, message: impl Into<SharedString>) {
        (self.0).0.borrow_mut().deliver(Err(message.into()));
    }
}

impl<T: Default + 'static> JsValue for Reply<T> {
    fn ts_type(_types: &mut TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Err(PropError("a reply is made by the component".into()))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// The component's side: the answer, awaited.
#[must_use = "an answer does nothing unless awaited"]
pub struct Replied<T>(Rc<RefCell<Slot<T>>>);

impl<T> Future for Replied<T> {
    type Output = Result<T, SharedString>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut slot = self.0.borrow_mut();
        match slot.value.take() {
            Some(v) => Poll::Ready(v),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// A reply for an event and the answer the component awaits.
pub fn reply<T: Default + 'static>() -> (Reply<T>, Replied<T>) {
    let slot = Rc::new(RefCell::new(Slot {
        value: None,
        answered: false,
        waker: None,
    }));
    (Reply(Rc::new(Sender(slot.clone()))), Replied(slot))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now<T>(f: impl Future<Output = T>) -> Option<T> {
        let mut f = std::pin::pin!(f);
        match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(v) => Some(v),
            Poll::Pending => None,
        }
    }

    #[test]
    fn answered_once_by_the_app() {
        let (r, mut answer) = reply::<f64>();
        let kept = r.clone();
        drop(r);
        assert_eq!(now(&mut answer), None);
        kept.fail("No room");
        kept.ok(2.0);
        assert_eq!(now(&mut answer), Some(Err(SharedString::from("No room"))));
    }

    #[test]
    fn unanswered_is_done() {
        let (r, answer) = reply::<()>();
        drop(r);
        assert_eq!(now(answer), Some(Ok(())));
    }
}

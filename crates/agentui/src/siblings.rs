//! agentui's sibling classes (`not-last:`, `first:`, `last:`, a button
//! group's joined corners): CSS tests an element's place among its
//! siblings; nsh has no selectors and a component cannot see its caller's
//! other children. So the owner around them (an Accordion, a ButtonGroup)
//! provides a counter, and each part takes its index in mount order where
//! it is made and counts itself in while mounted (tools/tsx2rs/rules.md,
//! "Siblings"). `O` is the owner's component type, so owners of different
//! kinds nest without reading each other's counters.
//!
//! The generated components call this module; apps do not need to.

use std::{cell::Cell, marker::PhantomData, rc::Rc};

use nsh_core::prelude::*;

/// What an owner gives its parts: the next index and how many are there.
struct Counter<O> {
    next: Rc<Cell<u32>>,
    count: Signal<u32>,
    owner: PhantomData<fn() -> O>,
}

impl<O> Clone for Counter<O> {
    fn clone(&self) -> Self {
        Self {
            next: self.next.clone(),
            count: self.count,
            owner: PhantomData,
        }
    }
}

/// Gives the parts made below a counter of their places (in the owner `O`).
pub fn provide<O: 'static>() {
    provide_context(Counter::<O> {
        next: Rc::new(Cell::new(0)),
        count: signal(0),
        owner: PhantomData,
    });
}

/// A part's place among its owner's parts: its index in mount order and
/// how many are mounted.
#[derive(Clone, Copy)]
pub struct Place {
    index: u32,
    count: Option<Signal<u32>>,
}

impl Place {
    /// It is the first part.
    pub fn first(self) -> bool {
        self.index == 0
    }

    /// It is the last part mounted (bound: another part mounting after it
    /// makes it not last). Outside an owner, it is first and last.
    pub fn last(self) -> bool {
        self.count.is_none_or(|c| self.index + 1 >= c.get())
    }
}

/// Takes the next place in the owner `O` around, counting this part in
/// until it is disposed.
pub fn take<O: 'static>() -> Place {
    let Some(c) = use_context::<Counter<O>>() else {
        return Place {
            index: 0,
            count: None,
        };
    };
    let index = c.next.get();
    c.next.set(index + 1);
    let count = c.count;
    untracked(|| count.update(|n| *n += 1));
    let next = c.next.clone();
    cleanup(move || {
        next.set(next.get().saturating_sub(1));
        if let Some(n) = count.try_get() {
            count.try_set(n.saturating_sub(1));
        }
    });
    Place {
        index,
        count: Some(count),
    }
}

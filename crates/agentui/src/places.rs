//! A container's classes for its children by their place (agentui's
//! `*:col-span-8`, `*:first:col-start-1`, `*:nth-2:justify-self-end`, an
//! add-on's `order-first`): CSS tests an element's place among its
//! siblings; nsh has no selectors, a component cannot see its caller's
//! children, and nsh 0.8's `children_each` (a wrapper per child) loses rows
//! when the caller's children change. So, as nsh-base's roving focus keeps
//! a group's items, the owner provides a registry and each part registers
//! its element where it is made: the owner keeps them in the tree's order
//! (nsh's `watch_order`, which follows a child shown later or moved), and
//! each part reads its index, a signal of its own set only when it changes
//! (tools/tsx2rs/rules.md, "Places"). The owner's styles for a place are a
//! function of the place it gives the registry, so a part's code is the
//! same under every owner. `O` is the owner's kind, so owners of different
//! kinds nest without reading each other's registries; a part hides its
//! owner from what it holds (a Label inside a FieldContent is not a part of
//! the Field).
//!
//! The generated components call this module; apps do not need to.

use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use nsh_core::{
    element::{OrderWatch, StyleRefinement, watch_order},
    prelude::*,
};

/// How an owner styles a part by its place.
type StyleFn = Rc<dyn Fn(&Place, StyleRefinement) -> StyleRefinement>;

/// A registered part.
struct Entry {
    slot: &'static str,
    key: u64,
    node: ElementRef,
    index: Signal<usize>,
    order: Signal<i32>,
    grow: bool,
}

struct Inner {
    entries: RefCell<Vec<Entry>>,
    next: Cell<u64>,
    watch: RefCell<Option<OrderWatch>>,
    count: Signal<usize>,
    style: StyleFn,
}

/// An owner's registry of its parts.
#[derive(Clone)]
pub struct Places(Rc<Inner>);

impl Places {
    /// The parts in the order CSS's `order` lays them out (by their
    /// `order`, then the tree's): each its index and whether it grows
    /// (bound).
    fn laid_out(&self) -> Vec<(usize, bool)> {
        self.0.count.get();
        let entries = self.0.entries.borrow();
        let mut out: Vec<(i32, usize, bool)> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.order.get(), i, e.grow))
            .collect();
        out.sort_by_key(|&(o, i, _)| (o, i));
        out.into_iter().map(|(_, i, g)| (i, g)).collect()
    }

    /// Whether the parts' `order`s move one from its place in the tree
    /// (bound): only then is the owner laid out by them, its own layout
    /// kept otherwise.
    pub fn ordered(&self) -> bool {
        self.laid_out()
            .iter()
            .enumerate()
            .any(|(at, &(index, _))| at != index)
    }

    /// The owner laid out as CSS's `order` lays its flex items: while the
    /// `order`s move a part, a grid of one row (one column when `vertical`)
    /// whose tracks are the parts in that order, a growing part's taking
    /// the room left (nsh has no `order`).
    pub fn layout(&self, s: StyleRefinement, vertical: bool) -> StyleRefinement {
        if !self.ordered() {
            return s;
        }
        // A growing column may shrink below its content (`min-w-0`, an input's); a growing row
        // keeps it (an auto-height group's textarea).
        let grows = if vertical { "1fr" } else { "minmax(0, 1fr)" };
        let tracks: Vec<&str> = self
            .laid_out()
            .iter()
            .map(|&(_, grow)| if grow { grows } else { "auto" })
            .collect();
        let tracks: SharedString = tracks.join(" ").into();
        if vertical {
            s.grid().grid_template_rows(tracks)
        } else {
            s.grid().grid_template_columns(tracks)
        }
    }

    /// A part's place in that order, from 0 (bound).
    fn slot_of(&self, index: usize) -> usize {
        self.laid_out()
            .iter()
            .position(|&(i, _)| i == index)
            .unwrap_or(index)
    }

    /// Sets each part's index from the entries' order, touching only those
    /// that moved.
    fn renumber(&self) {
        let moved: Vec<(Signal<usize>, usize)> = self
            .0
            .entries
            .borrow()
            .iter()
            .enumerate()
            .filter(|(i, e)| untracked(|| e.index.try_get()).is_some_and(|at| at != *i))
            .map(|(i, e)| (e.index, i))
            .collect();
        let n = self.0.entries.borrow().len();
        // A part or the owner going away may have been disposed: what is gone takes no write.
        batch(|| {
            for (s, i) in moved {
                s.try_set(i);
            }
            if untracked(|| self.0.count.try_get()).is_some_and(|c| c != n) {
                self.0.count.try_set(n);
            }
        });
    }
}

/// What an owner gives what is made below it: its registry, or none (a
/// part hides it from what it holds).
struct Scope<O>(Option<Places>, PhantomData<fn() -> O>);

impl<O> Clone for Scope<O> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

/// A part's place among its owner's parts.
#[derive(Clone)]
pub struct Place {
    index: Signal<usize>,
    count: Signal<usize>,
    node: ElementRef,
    places: Places,
}

impl Place {
    pub(crate) fn follows(&self, slot: &str) -> bool {
        self.count.get();
        self.places
            .0
            .entries
            .borrow()
            .iter()
            .take(self.index())
            .any(|entry| entry.slot == slot)
    }

    /// Its index among the parts in the tree's order, from 0 (bound).
    pub fn index(&self) -> usize {
        self.index.get()
    }

    /// It is the first part (bound).
    pub fn first(&self) -> bool {
        self.index() == 0
    }

    /// It is the `n`th part, from 1 (CSS's `nth-child`; bound).
    pub fn nth(&self, n: usize) -> bool {
        self.index() + 1 == n
    }

    /// It is the last part (bound).
    pub fn last(&self) -> bool {
        self.index() + 1 >= self.count.get()
    }

    pub(crate) fn penultimate(&self) -> bool {
        self.index() + 2 == self.count.get()
    }

    /// Its track in its owner's [`Places::layout`], from 1 (bound).
    pub fn track(&self) -> i16 {
        self.places.slot_of(self.index()) as i16 + 1
    }

    /// Whether its owner lays its parts out by their `order` (bound).
    pub fn ordered(&self) -> bool {
        self.places.ordered()
    }

    /// The element it is: the part's root carries it.
    pub fn node(&self) -> ElementRef {
        self.node
    }
}

/// Makes this component an owner of kind `O` whose parts take their places
/// in it; `style` styles a part by its place.
pub fn provide<O: 'static>(
    style: impl Fn(&Place, StyleRefinement) -> StyleRefinement + 'static,
) -> Places {
    let places = Places(Rc::new(Inner {
        entries: RefCell::new(Vec::new()),
        next: Cell::new(0),
        watch: RefCell::new(None),
        count: signal(0),
        style: Rc::new(style),
    }));
    let (listed, sorted) = (places.clone(), places.clone());
    let watch = watch_order(
        move || listed.0.entries.borrow().iter().map(|e| e.node).collect(),
        move |order| {
            {
                let mut entries = sorted.0.entries.borrow_mut();
                let mut taken: Vec<Option<Entry>> = entries.drain(..).map(Some).collect();
                entries.extend(order.iter().filter_map(|&i| taken[i].take()));
            }
            sorted.renumber();
        },
    );
    places.0.watch.replace(Some(watch));
    provide_context(Scope::<O>(Some(places.clone()), PhantomData));
    places
}

/// Takes this part's place in the owner of kind `O` around it, if any (its
/// CSS `order` `order`; `grow` when it takes the room left, CSS's
/// `flex-1`), and hides the owner from what the part holds. The part's root
/// carries its node ([`Place::node`]: `node`, its own ref or one inside it,
/// else a new one) and its styles ([`style`]). Outside an owner it costs
/// one context lookup.
pub fn take<O: 'static>(
    node: Option<ElementRef>,
    order: impl Fn() -> i32 + 'static,
    grow: bool,
) -> Option<(Place, Places)> {
    take_slot::<O>(node, order, grow, "")
}

pub(crate) fn take_slot<O: 'static>(
    node: Option<ElementRef>,
    order: impl Fn() -> i32 + 'static,
    grow: bool,
    slot: &'static str,
) -> Option<(Place, Places)> {
    let places = use_context::<Scope<O>>()?.0?;
    provide_context(Scope::<O>(None, PhantomData));
    let node = node.unwrap_or_else(element_ref);
    let inner = &places.0;
    let key = inner.next.get();
    inner.next.set(key + 1);
    let index = signal(inner.entries.borrow().len());
    let ord = signal(untracked(&order));
    effect(move || {
        let o = order();
        untracked(|| {
            if ord.get_untracked() != o {
                ord.set(o);
            }
        });
    });
    inner.entries.borrow_mut().push(Entry {
        slot,
        key,
        node,
        index,
        order: ord,
        grow,
    });
    places.renumber();
    if let Some(w) = inner.watch.borrow().as_ref() {
        w.invalidate();
    }
    let gone = places.clone();
    cleanup(move || {
        let removed = {
            let mut entries = gone.0.entries.borrow_mut();
            let before = entries.len();
            entries.retain(|e| e.key != key);
            before != entries.len()
        };
        if removed {
            gone.renumber();
        }
    });
    Some((
        Place {
            index,
            count: inner.count,
            node,
            places: places.clone(),
        },
        places,
    ))
}

/// A part's styles by its place in its owner.
pub fn style((p, places): &(Place, Places), s: StyleRefinement) -> StyleRefinement {
    (places.0.style)(p, s)
}

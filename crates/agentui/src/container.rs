//! agentui's named containers (`@container/viewer`) read by other
//! components' classes (`@max-sm/viewer:hidden` on a viewer's edit label):
//! the element of the container measures its width as it is laid out and
//! provides it by name; a component made inside reads it once where it is
//! made and follows it.
//!
//! The generated components call this module; apps do not need to.

use std::rc::Rc;

use nsh_core::prelude::*;

/// The named containers around a component, innermost last.
#[derive(Clone)]
struct Containers(Rc<Vec<(&'static str, Signal<f32>)>>);

/// A container `name` for what is made from now on: its width, which the
/// container's element sets as it is laid out.
pub fn provide(name: &'static str) -> Signal<f32> {
    let width = signal(0.0f32);
    let mut all = use_context::<Containers>().map_or_else(Vec::new, |c| (*c.0).clone());
    all.push((name, width));
    provide_context(Containers(Rc::new(all)));
    width
}

/// The width of the nearest container `name` around, if any.
pub fn of(name: &str) -> Option<Signal<f32>> {
    use_context::<Containers>()
        .and_then(|c| c.0.iter().rev().find(|(n, _)| *n == name).map(|(_, w)| *w))
}

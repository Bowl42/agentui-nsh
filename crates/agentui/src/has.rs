//! agentui's `has-data-[k=v]:` across modules: CSS styles an element while
//! some element inside it has `data-k="v"` (a Message while it holds a
//! ghost Bubble: `has-data-[variant=ghost]:[--message-inset:0px]`). nsh
//! has no selectors, so the owner provides one count per test and each
//! component whose root carries that data attribute counts itself in the
//! nearest owner while its value holds.
//!
//! The generated components call this module; apps do not need to.

use std::rc::Rc;

use nsh_core::prelude::*;

/// The counts an owner keeps, one per `k=v` it tests.
#[derive(Clone)]
struct Has(Rc<[(&'static str, Signal<u32>)]>);

/// Makes this component an owner testing `tests` (`"variant=ghost"`) for
/// what it makes: one count each, positive while something holds it.
pub fn provide<const N: usize>(tests: [&'static str; N]) -> [Signal<u32>; N] {
    let counts = tests.map(|_| signal(0_u32));
    provide_context(Has(tests.iter().copied().zip(counts).collect()));
    counts
}

/// Counts this component in the nearest owner testing `test` while
/// `holds` (its data attribute's value is the one tested).
pub fn count(test: &'static str, holds: impl Fn() -> bool + 'static) {
    let Some(has) = use_context::<Has>() else {
        return;
    };
    let Some(n) = has.0.iter().find(|(t, _)| *t == test).map(|(_, n)| *n) else {
        return;
    };
    let counted = stored(false);
    effect(move || {
        let now = holds();
        if now != counted.get() {
            counted.replace(now);
            n.update(|c| {
                if now {
                    *c += 1
                } else {
                    *c = c.saturating_sub(1)
                }
            });
        }
    });
    cleanup(move || {
        if counted.try_with(|c| *c) == Some(true)
            && let Some(c) = n.try_get()
        {
            n.try_set(c.saturating_sub(1));
        }
    });
}

/// The nearest owner's count for `test` (agentui's `peer-data-[k=v]:`: a
/// part beside this one holds it), `None` outside an owner testing it.
pub fn read(test: &'static str) -> Option<Signal<u32>> {
    use_context::<Has>()?
        .0
        .iter()
        .find(|(t, _)| *t == test)
        .map(|(_, n)| *n)
}

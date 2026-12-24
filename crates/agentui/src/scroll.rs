//! The library's scroll containers: nsh's `scroll()` and `virtual_list()`,
//! which let a tap reach what is under it while the software keyboard is up.
//!
//! By default a tap in an nsh scroll view only puts the keyboard away
//! ([`KeyboardTaps::Never`]): with a field focused, a button in the page
//! needs a second tap. These start as [`KeyboardTaps::Handled`]: a button acts
//! on the first tap, and a tap on empty space still puts the keyboard away.
//! Of nested ones, iOS asks the innermost under the finger and Android the
//! outermost, so each one is made here, and an app that puts a component in a
//! scroll view of its own sets `Handled` on that one too. A later
//! `.keyboard_taps(..)` on the element replaces the default.

use nsh_core::{
    element::{Scroll, VirtualList},
    prelude::*,
};

/// nsh's `scroll()`, whose buttons act while the keyboard is up.
pub fn scroll() -> Scroll {
    nsh_core::prelude::scroll().keyboard_taps(KeyboardTaps::Handled)
}

/// nsh's `virtual_list()`, whose buttons act while the keyboard is up.
pub fn virtual_list<R: IntoElement>(
    count: impl IntoReactive<usize>,
    row: impl Fn(Position) -> R + 'static,
) -> VirtualList {
    nsh_core::prelude::virtual_list(count, row).keyboard_taps(KeyboardTaps::Handled)
}

//! Keys of the rows of a list of elements a render builds by statements
//! (agentui's `parts.push(<LongRun key={at} />)` in a loop; tools/tsx2rs
//!, "Lists built by statements").
//!
//! React knows an element of such a list by its `key`, or by its place in
//! the list without one; a [`Key`] is that, with the shape the row was made
//! as (which element was pushed), so a row keeps its nodes while its key
//! and shape stay, and is made again when the same key comes back as
//! another shape.

use nsh_core::prelude::*;

/// A row's key: the shape it was pushed as and its React key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    /// Which pushed element the row is (its variant), so rows of different
    /// shapes never share their nodes.
    pub shape: u16,
    /// Its React key, or its place.
    pub id: KeyId,
}

/// A React key, as given or as the row's place.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeyId {
    /// No key: the row's place in the list, as React's.
    Index(usize),
    /// A number key (`key={match.index}`), by its bits.
    Number(u64),
    /// A text key (`key={`${index}:${at}`}`).
    Text(SharedString),
}

impl Key {
    /// A row known by its place.
    pub fn index(shape: u16, index: usize) -> Self {
        Self {
            shape,
            id: KeyId::Index(index),
        }
    }

    /// A row known by a number (JS's `0` and `-0` are one key).
    pub fn number(shape: u16, n: f64) -> Self {
        Self {
            shape,
            id: KeyId::Number(if n == 0.0 { 0 } else { n.to_bits() }),
        }
    }

    /// A row known by a text.
    pub fn text(shape: u16, text: impl Into<SharedString>) -> Self {
        Self {
            shape,
            id: KeyId::Text(text.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_and_kinds_keep_keys_apart() {
        assert_eq!(Key::number(0, 3.0), Key::number(0, 3.0));
        assert_ne!(Key::number(0, 3.0), Key::number(1, 3.0));
        assert_ne!(Key::index(0, 3), Key::number(0, 3.0));
        assert_eq!(Key::number(0, 0.0), Key::number(0, -0.0));
        assert_eq!(Key::text(2, "a"), Key::text(2, SharedString::from("a")));
    }
}

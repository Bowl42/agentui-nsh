//! agentui's joined groups (ButtonGroup): CSS styles a group's children by
//! their place (`*:data-slot:rounded-r-none`, the last one's corners, a
//! border shared with the one before). nsh has no selectors and a
//! component cannot see its caller's children, so the group provides one
//! context and each part (a Button, an Input, a ButtonGroupText) takes its
//! index in mount order where it is made (crate::siblings) and hides the
//! group from what it holds: a Kbd inside a Button is not a part of the
//! group (tools/tsx2rs/rules.md, "Joined groups").
//!
//! The generated components call this module; apps do not need to.

use nsh_core::prelude::*;

use crate::siblings::{self, Place};

/// What a joined group gives its parts.
#[derive(Clone, Copy)]
struct Group {
    /// The group's axis: its parts join top to bottom.
    vertical: Option<Memo<bool>>,
}

/// The marker the group's counter is kept under.
struct Joined;

/// A part's place in the joined group around it.
#[derive(Clone, Copy)]
pub struct Part {
    place: Place,
    vertical: Memo<bool>,
}

impl Part {
    pub(crate) fn corners(
        self,
        mut style: nsh_core::element::StyleRefinement,
    ) -> nsh_core::element::StyleRefinement {
        if self.vertical() {
            if !self.first() {
                style = style.rounded_t(px(0.0)).border_t(px(0.0));
            }
            if !self.last() {
                style = style.rounded_b(px(0.0));
            }
        } else {
            if !self.first() {
                style = style.rounded_l(px(0.0)).border_l(px(0.0));
            }
            if !self.last() {
                style = style.rounded_r(px(0.0));
            }
        }
        style
    }

    /// It is the first part.
    pub fn first(self) -> bool {
        self.place.first()
    }

    /// It is the last part (bound).
    pub fn last(self) -> bool {
        self.place.last()
    }

    /// The group runs top to bottom (bound).
    pub fn vertical(self) -> bool {
        self.vertical.get()
    }
}

/// Makes this component a joined group whose parts take their places in
/// it; `vertical` its axis.
pub fn provide(vertical: impl Fn() -> bool + 'static) {
    siblings::provide::<Joined>();
    provide_context(Group {
        vertical: Some(computed(vertical)),
    });
}

/// Takes this part's place in the joined group around it, if any, and
/// hides the group from what the part holds.
pub fn take() -> Option<Part> {
    let group = use_context::<Group>()?;
    let vertical = group.vertical?;
    let place = siblings::take::<Joined>();
    provide_context(Group { vertical: None });
    Some(Part { place, vertical })
}

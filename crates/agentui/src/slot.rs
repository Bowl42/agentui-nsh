//! agentui's `in-data-[slot=x]:` classes: a style a component takes inside
//! an element of another's slot (a Kbd in a tooltip's content, a Button in a
//! button group). CSS tests the ancestors' `data-slot`; nsh has no selectors,
//! so an element whose slot some component tests marks its subtree, and the
//! component reads the marks where it is made (its ancestors do not change).
//!
//! The generated components call this module; apps do not need to.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::ui::message::{MessageAlign, MessageMessageGroup};

#[derive(Clone, Copy)]
struct MessageAlignment(Option<Prop<MessageAlign>>);

/// MessageContent aligns its slotted children individually, leaving raw views alone.
pub fn provide_message_alignment() {
    provide_context(MessageAlignment(
        use_context::<MessageMessageGroup>().map(|g| g.align),
    ));
}

/// Consume the nearest content alignment before placing this slot's children.
pub fn take_message_alignment() -> Option<Prop<MessageAlign>> {
    let align = use_context::<MessageAlignment>()?.0?;
    provide_context(MessageAlignment(None));
    Some(align)
}

/// The slots of the elements around a part, innermost last.
#[derive(Clone)]
struct Marks(Rc<Vec<&'static str>>);

/// Marks what is made below as inside an element of `slot`.
pub fn provide(slot: &'static str) {
    let mut marks = use_context::<Marks>().map_or_else(Vec::new, |m| (*m.0).clone());
    marks.push(slot);
    provide_context(Marks(Rc::new(marks)));
}

/// Whether it is made inside an element of `slot`.
pub fn inside(slot: &str) -> bool {
    use_context::<Marks>().is_some_and(|m| m.0.contains(&slot))
}

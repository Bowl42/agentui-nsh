//! HTML's form for agentui's components (`<form onSubmit>`): nsh has no
//! form element, so a form is a context its component provides, holding
//! what submitting does and the text fields made in it, in the order they
//! were made. Return in a one-line field submits the form around it (HTML's
//! implicit submission; nsh's `on_submit` is IME-safe: Return that ends a
//! composition does not submit); a submit button (`type="submit"`, or one
//! naming the form with `form`) submits it when pressed; `first_field` is
//! the field a dialog focuses as it opens (agentui's `querySelector` of
//! its popup's first `input, textarea, select, [contenteditable]`).
//!
//! The generated text fields join the nearest form as they are made
//! (`crate::text_input::join_group`), the generated `<form>` provides one.

use std::rc::Rc;

use nsh_core::prelude::*;

/// A form: what submitting it does, and its text fields.
#[derive(Clone, Copy)]
pub struct Form {
    submit: Stored<Rc<dyn Fn()>>,
    fields: Stored<Vec<(u64, ElementRef)>>,
    next: Stored<u64>,
}

impl Form {
    /// Submits it: runs its `onSubmit` (agentui's handler, `preventDefault`
    /// being nsh's default: nothing navigates).
    pub fn submit(self) {
        let f = self.submit.with(|f| f.clone());
        f();
    }

    /// The first of its text fields still made, as a dialog focuses it.
    pub fn first_field(self) -> Option<ElementRef> {
        self.fields.with(|f| f.first().map(|(_, r)| *r))
    }

    /// `field` was made in it; it leaves when the component that made it
    /// goes.
    pub fn join(self, field: ElementRef) {
        let id = self.next.with(|n| {
            *n += 1;
            *n
        });
        self.fields.with(|f| f.push((id, field)));
        cleanup(move || {
            self.fields.try_with(|f| f.retain(|(i, _)| *i != id));
        });
    }
}

/// Provides a form to what this component makes: `submit` is its
/// `onSubmit`.
pub fn provide(submit: impl Fn() + 'static) -> Form {
    let form = Form {
        submit: stored(Rc::new(submit) as Rc<dyn Fn()>),
        fields: stored(Vec::new()),
        next: stored(0),
    };
    provide_context(form);
    form
}

/// The nearest form around what is being made, if any.
pub fn current() -> Option<Form> {
    use_context::<Form>()
}

/// Submits `form` if there is one (a submit button, Return in a field).
pub fn submit(form: Option<Form>) {
    if let Some(f) = form {
        f.submit();
    }
}

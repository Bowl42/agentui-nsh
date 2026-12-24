//! agentui's `ViewerPath` fold (viewer.tsx): the folders above the nearest
//! go into a menu at the path's start once their names would be cut, and
//! come back once the path is as wide again as they needed.
//!
//! agentui measures the DOM in a `ResizeObserver` (`scrollWidth` against
//! `clientWidth` of each name and of the list). Here layout reports the
//! widths: while the path may fold its list is
//! laid out unshrunk, so the list's width is what its names take, and the
//! path's width (its `px-2` aside) what it has.
//!
//! Its name on a row of its own (agentui's `data-wrapped`, the toolbar's
//! `has-data-wrapped:` row): once the name, folded or unfoldable, would
//! be cut short of 6rem, the path counts itself wrapped in the toolbar
//! around ([`ToolbarWrap`]), which then wraps its row, and comes back once
//! the toolbar is as wide as one line needed.

use std::rc::Rc;

use nsh_core::element::measure_text;
use nsh_core::prelude::*;

/// The path's padding at each side (`px-2`), in points.
const PAD: f32 = 8.0;

/// agentui's least room for the name before it wraps: 6rem.
const LEAST: f32 = 96.0;

/// A toolbar a path may wrap in (agentui's `[data-slot=viewer-toolbar]`
/// with its `has-data-wrapped:` classes): its width as laid out, and how
/// many paths in it are wrapped.
#[derive(Clone, Copy)]
pub struct ToolbarWrap {
    /// The toolbar's element.
    pub bar: ElementRef,
    width: Signal<f32>,
    wrapped: Signal<u32>,
}

impl ToolbarWrap {
    /// A toolbar for the paths made from now on.
    pub fn provide() -> Self {
        let wrap = Self {
            bar: element_ref(),
            width: signal(0.0),
            wrapped: signal(0),
        };
        provide_context(wrap);
        wrap
    }

    /// The toolbar around, if any.
    pub fn of() -> Option<Self> {
        use_context::<Self>()
    }

    /// The toolbar was laid out `width` wide.
    pub fn laid_out(self, width: f32) {
        if self.width.get_untracked() != width {
            self.width.set(width);
        }
    }

    /// Whether a path in it is on a row of its own.
    pub fn wrapped(self) -> bool {
        self.wrapped.get() > 0
    }

    /// Counts a path in while `holds`.
    fn count(self, holds: Signal<bool>) {
        let counted = stored(false);
        let n = self.wrapped;
        effect(move || {
            let now = holds.get();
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
}

/// What the wrapping reads: its state, the path's and the toolbar's.
struct Wrapping {
    wrapped: Signal<bool>,
    one_line: Stored<f64>,
    folded: Signal<bool>,
    foldable: Rc<dyn Fn() -> bool>,
    name: Rc<dyn Fn() -> SharedString>,
    bar: ToolbarWrap,
}

/// The widths last laid out: the path's, its list's and its own name's.
#[derive(Clone, Copy)]
pub struct Fold {
    path: Stored<f32>,
    list: Stored<f32>,
    own: Stored<f32>,
    wrapping: Stored<Option<Rc<Wrapping>>>,
}

impl Fold {
    /// Nothing laid out yet.
    pub fn new() -> Self {
        Self {
            path: stored(0.0),
            list: stored(0.0),
            own: stored(0.0),
            wrapping: stored(None),
        }
    }

    /// Wraps its name onto a row of its own in the toolbar around (none
    /// outside one, as agentui's): `wrapped` and `one_line` are agentui's
    /// state and ref, `name` the name shown.
    pub fn wrapping(
        self,
        wrapped: Signal<bool>,
        one_line: Stored<f64>,
        folded: Signal<bool>,
        foldable: impl Fn() -> bool + 'static,
        name: impl Fn() -> SharedString + 'static,
    ) -> Self {
        let Some(bar) = ToolbarWrap::of() else {
            return self;
        };
        bar.count(wrapped);
        self.wrapping.replace(Some(Rc::new(Wrapping {
            wrapped,
            one_line,
            folded,
            foldable: Rc::new(foldable),
            name: Rc::new(name),
            bar,
        })));
        // The toolbar's width, folded state, foldability and name: agentui
        // re-evaluates wrapping whenever any of these change.
        effect(move || {
            bar.width.get();
            folded.get();
            if let Some(w) = self.wrapping.with(|w| w.clone()) {
                let _ = (w.foldable)();
                let _ = (w.name)();
            }
            untracked(|| self.wrap());
        });
        self
    }

    /// The path was laid out `width` wide.
    pub fn path(self, width: f32, folded: Signal<bool>, needed: Stored<f64>, foldable: bool) {
        self.path.replace(width);
        if !foldable {
            if folded.get_untracked() {
                folded.set(false);
            }
            needed.replace(0.0);
            self.wrap();
            return;
        }
        self.wrap();
        if folded.get_untracked() {
            if f64::from(width) >= needed.get() {
                folded.set(false);
            }
            return;
        }
        self.check(folded, needed, foldable);
    }

    /// Its list was laid out `width` wide.
    pub fn list(self, width: f32, folded: Signal<bool>, needed: Stored<f64>, foldable: bool) {
        self.list.replace(width);
        if !foldable {
            if folded.get_untracked() {
                folded.set(false);
            }
            needed.replace(0.0);
            self.wrap();
            return;
        }
        self.wrap();
        if !folded.get_untracked() {
            self.check(folded, needed, foldable);
        }
    }

    /// Its own name (agentui's `[data-viewer-path-own]`) was laid out
    /// `width` wide.
    pub fn own(self, width: f32) {
        self.own.replace(width);
        self.wrap();
    }

    /// agentui's wrapping: wrapped, back on one line once the toolbar is
    /// as wide as it needed; otherwise, folded or unfoldable, wrapped once
    /// its name shows less than 6rem of itself. While it may fold its list
    /// lays out unshrunk, so what the name shows is its width less what
    /// the list takes beyond the path.
    fn wrap(self) {
        let Some(w) = self.wrapping.with(|w| w.clone()) else {
            return;
        };
        let bar = w.bar.width.get_untracked();
        if bar <= 0.0 {
            return;
        }
        if w.wrapped.get_untracked() {
            if f64::from(bar) >= w.one_line.get() {
                w.wrapped.set(false);
            }
            return;
        }
        if !w.folded.get_untracked() && (w.foldable)() {
            return;
        }
        let (path, list, own) = (self.path.get(), self.list.get(), self.own.get());
        if path <= 0.0 || own <= 0.0 {
            return;
        }
        let shown = own - (list - (path - 2.0 * PAD)).max(0.0);
        let font = format!("500 {}px system-ui", crate::theme::number_token("text-2sm"));
        let needs = measure_text(&font, &(w.name)()).0;
        if needs > shown + 1.0 && shown < LEAST {
            w.one_line.replace(f64::from(bar + (LEAST - shown)));
            w.wrapped.set(true);
        }
    }

    /// Folded where the list takes more than the path has.
    fn check(self, folded: Signal<bool>, needed: Stored<f64>, foldable: bool) {
        let (path, list) = (self.path.get(), self.list.get());
        if !foldable || path <= 0.0 || list <= 0.0 {
            return;
        }
        if list > path - 2.0 * PAD + 1.0 {
            needed.replace(f64::from(list + 2.0 * PAD));
            folded.set(true);
        }
    }
}

impl Default for Fold {
    fn default() -> Self {
        Self::new()
    }
}

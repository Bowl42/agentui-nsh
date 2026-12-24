//! The platform's idiom as the app's JS sees it (tools/tsx2rs rules.md
//! 11.1, "The idiom JS sees"): nsh's `idiom()` and `is_desktop()`, unless
//! a part was told otherwise from JS. A test's module stand-in
//! (`modules: { nsh: { platform } }`) reaches the app's JS alone, so a
//! headless iOS engine 820 points wide stays a phone to Rust while the
//! test's JS sees a tablet; a TSX face passes the idiom it sees on, the
//! part gives it to what it holds ([`see_idiom`]), and they read it here.
//! Generated modules import these in place of the prelude's.

use nsh_core::{element::Idiom, prelude::*};

/// The idiom JS sees, given to a part's subtree.
#[derive(Clone, Copy)]
struct SeenIdiom(Idiom);

/// The kind of device: the one JS sees where a part gave it
/// ([`see_idiom`]), else nsh's.
pub fn idiom() -> Idiom {
    use_context::<SeenIdiom>().map_or_else(nsh_core::prelude::idiom, |s| s.0)
}

/// Whether it is a desktop: by the idiom JS sees ([`see_idiom`]), else nsh's.
pub fn is_desktop() -> bool {
    match use_context::<SeenIdiom>() {
        Some(s) => s.0 == Idiom::Desktop,
        None => nsh_core::prelude::is_desktop(),
    }
}

/// Gives the idiom the app's JS sees (`platform.idiom`: `"phone"`, `"pad"`,
/// `"desktop"`) to what is made below the caller, where it differs from
/// nsh's; an unknown name changes nothing.
pub fn see_idiom(name: &str) {
    let idiom = match name {
        "phone" => Idiom::Phone,
        "pad" => Idiom::Pad,
        "desktop" => Idiom::Desktop,
        _ => return,
    };
    if nsh_core::prelude::idiom() != idiom {
        provide_context(SeenIdiom(idiom));
    }
}

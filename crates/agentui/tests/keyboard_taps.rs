//! Taps while the software keyboard is up: every scroll container the
//! library makes lets a button act on the first one (`KeyboardTaps::Handled`),
//! nested ones too (iOS asks the innermost, Android the outermost); a caller
//! can still choose otherwise. The platform's part (the button acts, a tap on
//! empty space puts the keyboard away) is
//! `examples/consumer-app/tests/keyboard-taps.test.tsx`, on a simulator.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use agentui::components;
use agentui::conversation::scroller::{MessageScrollerHandle, message_scroller};
use nsh_core::element::Idiom;
use nsh_core::prelude::*;
use nsh_core::{MountItem, NodeId, ViewKind};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// Shows `C`, presses its `show` button, and gives how each scroll view
/// made since treats taps, in the order they were made.
fn taps_of<C: Component<Props = ()>>(shown: &str) -> Vec<KeyboardTaps> {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Phone;
    config.environment.os = nsh_core::platform::Os::Ios;
    config.viewport = Size::new(px(390.0), px(844.0));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:show").unwrap();
    let taps = Arc::new(Mutex::new(BTreeMap::<NodeId, KeyboardTaps>::new()));
    let seen = taps.clone();
    app.observe(move |_, batch| {
        let mut seen = seen.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::Create {
                    id,
                    kind: ViewKind::Scroll,
                } => {
                    seen.entry(*id).or_insert(KeyboardTaps::Never);
                }
                MountItem::ScrollBehavior { id, behavior } => {
                    seen.insert(*id, behavior.keyboard_taps);
                }
                _ => {}
            }
        }
    });
    app.press("id:show").unwrap();
    app.wait_for(shown).unwrap();
    app.settle();
    let taps = taps.lock().unwrap();
    taps.values().copied().collect()
}

/// A `show` button, then `content` once it is pressed.
fn shown_later<E: IntoElement>(content: impl Fn() -> E + 'static) -> impl IntoElement {
    let on = signal(false);
    view()
        .size_full()
        .child(
            nsh_base::button()
                .test_id("show")
                .on_press(move || on.set(true))
                .child("Show"),
        )
        .child(when(on, content))
}

#[component]
fn Page() -> impl IntoElement {
    shown_later(|| {
        components::agent_app_page()
            .title(Some("Home".into()))
            .footer(components::composer().child(components::composer_editor()))
            .child(
                agentui::ui::scroll_area::scroll_area()
                    .h(px(80.0))
                    .child(text("In the inner area")),
            )
    })
}

#[test]
fn a_page_and_the_area_nested_in_it_let_buttons_act() {
    let taps = taps_of::<Page>("In the inner area");
    // The page and the area; the editor's own scroll view never takes the
    // keyboard from it.
    let handled = taps.iter().filter(|t| **t == KeyboardTaps::Handled).count();
    assert!(handled >= 2, "{taps:?}");
    assert!(!taps.contains(&KeyboardTaps::Never), "{taps:?}");
}

#[component]
fn Lists() -> impl IntoElement {
    shown_later(|| {
        view()
            .flex_1()
            .child(
                components::virtual_list()
                    .estimate_size(20.0)
                    .keys(vec!["a".into(), "b".into()])
                    .render_item(|row: &components::VirtualListRow| {
                        text(format!("Item {}", row.key))
                    }),
            )
            .child(view().h(px(200.0)).child(message_scroller(
                MessageScrollerHandle::new(),
                || 1,
                || [0usize],
                |_| text("A message"),
            )))
    })
}

#[test]
fn lists_let_buttons_act() {
    let taps = taps_of::<Lists>("A message");
    assert_eq!(taps, [KeyboardTaps::Handled; 2]);
}

#[component]
fn Chosen() -> impl IntoElement {
    shown_later(|| {
        view()
            .child(
                agentui::scroll::scroll()
                    .keyboard_taps(KeyboardTaps::Never)
                    .child(text("Never")),
            )
            .child(
                agentui::scroll::virtual_list(|| 1usize, |_| text("Always"))
                    .keyboard_taps(KeyboardTaps::Always)
                    .h(px(40.0)),
            )
    })
}

#[test]
fn a_callers_choice_replaces_the_default() {
    let taps = taps_of::<Chosen>("Always");
    assert_eq!(taps, [KeyboardTaps::Never, KeyboardTaps::Always]);
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The scroll containers `source` makes with nsh's own constructors, which
/// start as `Never`: by the prelude's bare name, by a path, or through an
/// import of its own (renamed or not).
fn made_with_nsh(source: &str) -> Vec<&'static str> {
    let code: String = source
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .flat_map(|l| [l, "\n"])
        .collect();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    // Where `name` stands as a word of its own.
    let places = |text: &str, name: &str| -> Vec<usize> {
        text.match_indices(name)
            .map(|(at, _)| at)
            .filter(|at| !text[..*at].ends_with(word) && !text[at + name.len()..].starts_with(word))
            .collect()
    };
    let imports: Vec<&str> = code
        .split("use ")
        .skip(1)
        .filter_map(|rest| rest.split(';').next())
        .collect();
    let nsh_import = |name: &str| {
        imports
            .iter()
            .any(|i| i.starts_with("nsh_core") && !places(i, name).is_empty())
    };
    let own_import = |name: &str| {
        imports.iter().any(|i| {
            i.starts_with("crate::")
                && i.split("scroll::")
                    .skip(1)
                    .any(|rest| match rest.strip_prefix('{') {
                        Some(group) => {
                            !places(group.split('}').next().unwrap_or(""), name).is_empty()
                        }
                        None => places(rest, name).first() == Some(&0),
                    })
        })
    };
    ["scroll", "virtual_list"]
        .into_iter()
        .filter(|name| {
            let call = format!("{name}(");
            nsh_import(name)
                || code.match_indices(&call).any(|(at, _)| {
                    let before = &code[..at];
                    if let Some(path) = before.strip_suffix("::") {
                        return path.ends_with("prelude") || path.ends_with("element");
                    }
                    // A bare call: no method, function or macro's own name.
                    !before.ends_with("fn ")
                        && !before.ends_with(|c: char| word(c) || ".`".contains(c))
                        && !own_import(name)
                        && !code.contains(&format!("fn {name}("))
                })
        })
        .collect()
}

#[test]
fn the_library_makes_its_scroll_containers_in_one_place() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut raw = Vec::new();
    for path in files {
        // The one place, and the modules only its unit tests compile.
        if path == src.join("scroll.rs") || path.starts_with(src.join("fixtures")) {
            continue;
        }
        for name in made_with_nsh(&std::fs::read_to_string(&path).unwrap()) {
            raw.push(format!("{}: {name}", path.display()));
        }
    }
    assert!(
        raw.is_empty(),
        "made with nsh's own constructor, not crate::scroll's: {raw:#?}"
    );
}

#[test]
fn a_container_made_with_nshs_constructor_is_found() {
    let found = [
        "use nsh_core::prelude::*;\nfn a() { scroll().child(b) }",
        "use nsh_core::prelude::*;\nfn a() { view().child(scroll()) }",
        "use nsh_core::prelude::*;\nfn a() { virtual_list(n, row) }",
        "use crate::scroll::scroll;\nfn a() { nsh_core::prelude::scroll() }",
        "use crate::scroll::scroll;\nfn a() { nsh_core::element::virtual_list(n, row) }",
        "use nsh_core::prelude::scroll as raw;\nfn a() { raw() }",
        "use nsh_core::{\n    element::{scroll, view},\n};\nfn a() { scroll() }",
        // Another of the module's constructors is not this one.
        "use crate::scroll::virtual_list;\nfn a() { scroll() }",
    ];
    for source in found {
        assert_eq!(made_with_nsh(source).len(), 1, "{source}");
    }
    let fine = [
        "use crate::scroll::scroll;\nfn a() { scroll().child(b) }",
        "use crate::scroll::{scroll, virtual_list};\nfn a() { scroll(); virtual_list(n, row) }",
        "use crate::{\n    scroll::scroll,\n    theme::color,\n};\nfn a() { scroll() }",
        "fn a() { crate::scroll::virtual_list(n, row) }",
        "fn a() { app.scroll(px(4.0)) }\n// scroll() in words",
    ];
    for source in fine {
        assert_eq!(made_with_nsh(source), Vec::<&str>::new(), "{source}");
    }
}

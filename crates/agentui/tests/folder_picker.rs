//! agentui's FolderPicker from Rust, headless: the app
//! owns the tree and the picked folder, fills the browser from what the
//! picker tells it (`ListingChange`), loads a folder it asks for, and
//! answers New folder; the typed path completes a folder's name.

use agentui::components::{
    FolderPicker, FolderPickerMethods, ViewerFile, folder_picker, folder_picker_panel,
};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    config.viewport = Size::new(px(1000.0), px(800.0));
    Headless::start(config).expect("the engine starts")
}

fn tree() -> ViewerFile {
    ViewerFile::folder(
        "~",
        "~",
        Some(vec![
            ViewerFile::folder(
                "~/code",
                "code",
                Some(vec![
                    ViewerFile::folder("~/code/app", "app", Some(Vec::new())),
                    ViewerFile::folder("~/code/samples", "samples", None),
                ]),
            ),
            ViewerFile::folder("~/docs", "docs", Some(Vec::new())),
            ViewerFile::file("~/readme", "readme.txt"),
        ]),
    )
}

fn add(file: &mut ViewerFile, parent: &str, child: ViewerFile) {
    if file.id == parent {
        file.children.get_or_insert_with(Vec::new).push(child);
        return;
    }
    for c in file.children.iter_mut().flatten() {
        add(c, parent, child.clone());
    }
}

#[component]
fn Picker() -> impl IntoElement {
    let root = signal(tree());
    let selected = signal(None::<SharedString>);
    let open = signal(false);
    let chosen = signal(SharedString::default());
    let asked = signal(Vec::<SharedString>::new());
    let picker = component_ref::<FolderPicker>();
    view()
        .p_4()
        .child(
            nsh_base::button()
                .accessibility_label(|| SharedString::from("Open"))
                .on_press(move || open.set(true))
                .child(text("Open")),
        )
        .child(
            folder_picker()
                .component_ref(&picker)
                .open(move || open.get())
                .folder(move || root.get())
                .selected(move || selected.get())
                .creates_folder(true)
                .on_open_change(move |o: &bool| open.set(*o))
                .on_select(move |f: &ViewerFile| selected.set(Some(f.id.clone())))
                .on_choose(move |f: &ViewerFile| {
                    chosen.set(f.id.clone());
                    open.set(false);
                })
                .on_load(move |f: &ViewerFile| {
                    asked.update(|a| a.push(f.id.clone()));
                    let id = f.id.clone();
                    root.update(|r| {
                        add(
                            r,
                            &id,
                            ViewerFile::folder(
                                format!("{id}/examples"),
                                "examples",
                                Some(Vec::new()),
                            ),
                        )
                    });
                    if let Some(m) = picker.api::<FolderPickerMethods>() {
                        m.loaded(id.to_string());
                    }
                })
                .on_create_folder(move |e: &agentui::components::FolderPickerEvent| {
                    let agentui::components::FolderPickerEvent::CreateFolder { parent, name } = e
                    else {
                        return;
                    };
                    let Some(m) = picker.api::<FolderPickerMethods>() else {
                        return;
                    };
                    if name.as_str() == "exists" {
                        m.create_failed(Some("A folder with that name already exists".into()));
                    } else {
                        let id = format!("{}/{name}", parent.id);
                        let name = name.clone();
                        let parent = parent.id.clone();
                        root.update(|r| {
                            add(r, &parent, ViewerFile::folder(id, name, Some(Vec::new())))
                        });
                        m.created();
                    }
                }),
        )
        .child(text(move || format!("Chosen {}", chosen.get())))
        .child(text(move || {
            format!(
                "Asked {}",
                asked.with(|a| a
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(","))
            )
        }))
}

#[test]
fn a_typed_path_completes_and_choose_takes_it() {
    let mut app = start::<Picker>();
    app.wait_for("role:button[Open]").unwrap();
    app.press("role:button[Open]").unwrap();
    app.wait_for("role:dialog[Choose a folder]").unwrap();
    app.wait_for("role:option[code]").unwrap();
    app.clear("id:folder-path").unwrap();
    app.type_text("id:folder-path", "~/co").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/code")
    );
    app.press_key("tab").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/code/")
    );
    // The folder typed into is picked: the embedded FilesViewer selects code.
    assert!(app.screen().selected("role:option[code]").unwrap());
    app.press("role:button[Choose]").unwrap();
    app.wait_for("Chosen ~/code").unwrap();
}

#[test]
fn only_a_new_completion_selects_text_in_its_value_batch() {
    use nsh_core::{Command, EventKind, EventPayload, MountItem, PayloadValue};
    use std::sync::{Arc, Mutex};

    let mut app = start::<Picker>();
    app.wait_for("role:button[Open]").unwrap();
    app.press("role:button[Open]").unwrap();
    app.wait_for("role:option[code]").unwrap();
    app.press("role:option[code]").unwrap();
    app.clear("id:folder-path").unwrap();
    let field = app.screen().id("id:folder-path").unwrap();
    let selections = Arc::new(Mutex::new(Vec::new()));
    let observed = selections.clone();
    app.observe(move |_, batch| {
        let mut value = None;
        for item in &batch.items {
            match item {
                MountItem::InputValue { id, text, .. } if *id == field => {
                    value = Some(text.clone());
                }
                MountItem::Command {
                    id,
                    command: Command::SetSelection { start, end },
                } if *id == field => {
                    let text = value.as_deref().expect("selection follows a counted value");
                    assert!(*start < *end);
                    assert_eq!(*end as usize, text.encode_utf16().count());
                    observed.lock().unwrap().push((*start, *end));
                }
                _ => {}
            }
        }
    });
    let take_selections = || std::mem::take(&mut *selections.lock().unwrap());
    let compose = |app: &mut Headless, active| {
        app.engine().control().dispatch_event(
            field,
            EventKind::CompositionChange,
            EventPayload::Map(vec![("composing", PayloadValue::Bool(active))]),
        );
        app.settle();
    };
    compose(&mut app, true);
    app.type_text("id:folder-path", "~/code/sample").unwrap();
    assert!(take_selections().is_empty());
    compose(&mut app, false);
    assert_eq!(take_selections(), [(13, 14)]);
    app.type_text("id:folder-path", "s/").unwrap();
    assert!(take_selections().is_empty());
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/code/samples/")
    );
    app.press_key("e").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/code/samples/examples")
    );
    assert_eq!(take_selections(), [(16, 23)]);
    app.engine().control().dispatch_event(
        field,
        EventKind::ChangeText,
        EventPayload::Text {
            text: "~/code/samles/".into(),
            count: 20,
        },
    );
    app.settle();
    assert!(take_selections().is_empty());
}

#[test]
fn backspace_takes_the_completion_away() {
    let mut app = start::<Picker>();
    app.wait_for("role:button[Open]").unwrap();
    app.press("role:button[Open]").unwrap();
    app.wait_for("role:option[code]").unwrap();
    app.clear("id:folder-path").unwrap();
    app.type_text("id:folder-path", "~/co").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/code")
    );
    // agentui: the completed tail is selected, so Backspace deletes it and
    // the typed prefix stays without completing again.
    app.press_key("backspace").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/co")
    );
    app.press_key("backspace").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/c")
    );
}

#[test]
fn a_folder_without_entries_is_loaded_once_picked() {
    let mut app = start::<Picker>();
    app.wait_for("role:button[Open]").unwrap();
    app.press("role:button[Open]").unwrap();
    app.wait_for("role:option[code]").unwrap();
    app.press("role:option[code]").unwrap();
    app.clear("id:folder-path").unwrap();
    app.type_text("id:folder-path", "~/code/s").unwrap();
    app.wait_for("Asked ~/code/samples").unwrap();
    assert_eq!(
        app.screen().input_text("id:folder-path").unwrap(),
        Some("~/code/samples")
    );
}

#[test]
fn new_folder_is_made_or_its_failure_shown() {
    let mut app = start::<Picker>();
    app.wait_for("role:button[Open]").unwrap();
    app.press("role:button[Open]").unwrap();
    app.wait_for("role:button[New folder]").unwrap();
    app.press("role:button[New folder]").unwrap();
    app.type_text("id:folder-create-name", "exists\n").unwrap();
    app.wait_for("A folder with that name already exists")
        .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:folder-create-name", std::time::Duration::from_secs(2))
        .unwrap();
    assert_eq!(
        app.screen().count("role:dialog[Choose a folder]").unwrap(),
        1
    );
    app.press("role:button[New folder]").unwrap();
    app.type_text("id:folder-create-name", "work\n").unwrap();
    app.wait_for("role:option[work]").unwrap();
    assert_eq!(app.screen().count("id:folder-create-name").unwrap(), 0);
}

#[component]
fn Embedded() -> impl IntoElement {
    let selected = signal(None::<SharedString>);
    view().p_4().child(
        folder_picker_panel()
            .folder(tree)
            .selected(move || selected.get())
            .status(move || {
                (selected.get().as_deref() == Some("~/docs")).then(|| "Not a git repository".into())
            })
            .choosable(move || selected.get().as_deref() != Some("~/docs"))
            .on_select(move |f: &ViewerFile| selected.set(Some(f.id.clone()))),
    )
}

#[test]
fn a_panel_says_the_apps_note_and_disables_choose() {
    let mut app = start::<Embedded>();
    app.wait_for("id:folder-path").unwrap();
    assert!(app.screen().enabled("role:button[Choose]").unwrap());
    app.clear("id:folder-path").unwrap();
    app.type_text("id:folder-path", "~/do").unwrap();
    app.wait_for("id:folder-status").unwrap();
    assert!(app.shows("Not a git repository"));
    assert!(!app.screen().enabled("role:button[Choose]").unwrap());
}

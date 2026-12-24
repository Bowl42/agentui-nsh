//! A phone's dialog and the software keyboard: it stands on the keyboard and
//! scrolls when that leaves too little room, and is back at the bottom once
//! the keyboard is gone. A desktop's dialog and a FieldDialog's page, which
//! makes room by itself, are where they were.

use std::time::Duration;

use agentui::{components, ui};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

const KEYBOARD: f32 = 336.0;
const TOP: f32 = 62.0;

fn start<C: Component<Props = ()>>(idiom: Idiom) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.os = if idiom == Idiom::Phone {
        Os::Ios
    } else {
        Os::MacOs
    };
    if idiom == Idiom::Phone {
        config.environment.safe_area.top = px(TOP);
        config.environment.safe_area.bottom = px(34.0);
    }
    config.viewport = Size::new(px(402.0), px(874.0));
    Headless::start(config).expect("the engine starts")
}

fn keyboard(app: &mut Headless, height: f32) {
    app.set_environment("keyboard", |env| env.keyboard_height = px(height))
        .unwrap();
    app.wait(Duration::from_millis(500)).unwrap();
}

/// Where a view starts and ends, down the screen.
fn at(app: &Headless, selector: &str) -> (f32, f32) {
    let layout = app.screen().layout(selector).unwrap();
    let layout = layout.unwrap_or_else(|| panic!("{selector} is not there"));
    let start = layout.bounds.origin.y.0;
    (start, start + layout.bounds.size.height.0)
}

fn form(rows: usize) -> impl IntoElement {
    ui::dialog()
        .test_id("dialog")
        .default_open(true)
        .child(ui::dialog_header().child(ui::dialog_title().text("Lend")))
        .child(ui::input().test_id("field"))
        .child(view().children((0..rows).map(|_| view().h(px(44.0)))))
        .child(ui::button().test_id("create").child(text("Create")))
}

#[component]
fn Short() -> impl IntoElement {
    form(0)
}

#[component]
fn Tall() -> impl IntoElement {
    form(20)
}

#[component]
fn Footed() -> impl IntoElement {
    ui::dialog()
        .test_id("dialog")
        .default_open(true)
        .child(ui::dialog_header().child(ui::dialog_title().text("Rename")))
        .child(ui::dialog_body().child(ui::input().test_id("field")))
        .child(ui::dialog_footer().child(ui::button().test_id("save").child(text("Save"))))
}

#[component]
fn FootedAlert() -> impl IntoElement {
    ui::alert_dialog()
        .test_id("dialog")
        .default_open(true)
        .child(ui::alert_dialog_header().child(ui::alert_dialog_title().text("Delete?")))
        .child(ui::alert_dialog_footer().child(ui::button().test_id("save").child(text("Delete"))))
}

#[component]
fn Page() -> impl IntoElement {
    components::field_dialog()
        .open(true)
        .title("Rename")
        .child(view().h(px(2000.0)).test_id("fields"))
}

#[test]
fn a_dialog_stands_on_the_keyboard_and_goes_back() {
    let mut app = start::<Short>(Idiom::Phone);
    app.wait_for("id:dialog").unwrap();
    app.wait(Duration::from_millis(500)).unwrap();
    let before = at(&app, "id:dialog");
    assert_eq!(before.1, 874.0);
    keyboard(&mut app, KEYBOARD);
    assert_eq!(at(&app, "id:dialog").1, 874.0 - KEYBOARD);
    assert!(at(&app, "id:create").1 <= 874.0 - KEYBOARD);
    keyboard(&mut app, 0.0);
    let after = at(&app, "id:dialog");
    assert_eq!(after, before);
}

#[test]
fn a_dialog_too_tall_for_the_room_scrolls_in_it() {
    let mut app = start::<Tall>(Idiom::Phone);
    app.wait_for("id:dialog").unwrap();
    keyboard(&mut app, KEYBOARD);
    let dialog = at(&app, "id:dialog");
    assert_eq!(dialog.0, TOP + 16.0);
    assert_eq!(dialog.1, 874.0 - KEYBOARD);
    assert!(at(&app, "id:field").0 >= dialog.0);
    app.scroll("id:dialog", px(3000.0)).unwrap();
    assert!(at(&app, "id:create").1 <= 874.0 - KEYBOARD);
}

fn a_footer_keeps_one_padding<C: Component<Props = ()>>() {
    let mut app = start::<C>(Idiom::Phone);
    app.wait_for("id:save").unwrap();
    app.wait(Duration::from_millis(500)).unwrap();
    let before = (at(&app, "id:dialog"), at(&app, "id:save"));
    keyboard(&mut app, KEYBOARD);
    assert_eq!(at(&app, "id:dialog").1, 874.0 - KEYBOARD);
    assert_eq!(at(&app, "id:save").1, 874.0 - KEYBOARD - 16.0);
    keyboard(&mut app, 0.0);
    assert_eq!((at(&app, "id:dialog"), at(&app, "id:save")), before);

    let mut app = start::<C>(Idiom::Desktop);
    app.wait_for("id:save").unwrap();
    app.wait(Duration::from_millis(500)).unwrap();
    let before = at(&app, "id:save");
    keyboard(&mut app, KEYBOARD);
    assert_eq!(at(&app, "id:save"), before);
}

#[test]
fn a_dialogs_footer_keeps_one_padding_on_the_keyboard() {
    a_footer_keeps_one_padding::<Footed>();
}

#[test]
fn an_alerts_footer_keeps_one_padding_on_the_keyboard() {
    a_footer_keeps_one_padding::<FootedAlert>();
}

#[test]
fn a_desktop_dialog_and_a_page_do_not_move_for_it() {
    let mut app = start::<Short>(Idiom::Desktop);
    app.wait_for("id:dialog").unwrap();
    app.wait(Duration::from_millis(500)).unwrap();
    let before = at(&app, "id:dialog").0;
    keyboard(&mut app, KEYBOARD);
    assert_eq!(at(&app, "id:dialog").0, before);

    // A page ends at the keyboard: its last field is just above it, not
    // another keyboard's height further up.
    let mut app = start::<Page>(Idiom::Phone);
    app.wait_for("id:fields").unwrap();
    keyboard(&mut app, KEYBOARD);
    app.scroll("id:fields", px(3000.0)).unwrap();
    let room = 874.0 - KEYBOARD - at(&app, "id:fields").1;
    assert!((0.0..=32.0).contains(&room), "{room}");
}

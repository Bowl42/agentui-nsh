//! agentui's ComposerSelect from Rust, headless: its
//! parts composed as agentui's are, the list opening by its trigger on a
//! desktop (the keys move among its items, Return chooses one and the
//! trigger has the focus back), its search filtering the items by their
//! words and keywords, and a sheet with Done on a phone.

use agentui::components::{
    composer_select, composer_select_content, composer_select_item, composer_select_list,
    composer_select_trigger, composer_select_value,
};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>(idiom: Idiom, os: Os) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.os = os;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn NarrowToolbar() -> impl IntoElement {
    toolbar_at(420.0)
}

fn toolbar_at(width: f32) -> impl IntoElement {
    use agentui::components::{ComposerMode, composer, composer_mode_picker, composer_toolbar};
    view().w(px(width)).child(
        composer().one_line(Some(false)).fold_tools(true).child(
            composer_toolbar().child(composer_mode_picker().value("plan").modes(vec![
                ComposerMode {
                    value: "plan".into(),
                    label: "Plan".into(),
                    description: Some("Pick a mode".into()),
                    icon: Some(agentui::ui::IconName::Copy01),
                    tone: None,
                },
            ])),
        ),
    )
}

#[test]
fn narrow_toolbar_keeps_the_mode_name_but_hides_the_value() {
    let mut app = start::<NarrowToolbar>(Idiom::Desktop, Os::MacOs);
    app.wait_for("label:Permissions: Plan").unwrap();
    assert_eq!(app.screen().count("text:Plan").unwrap(), 0);
    app.press("id:composer:options").unwrap();
    app.wait_for("text:Plan").unwrap();
    app.press("text:Plan").unwrap();
    app.wait_for("text:Pick a mode").unwrap();
}

#[component]
fn PickerAfterEditor() -> impl IntoElement {
    use agentui::components::{composer, composer_editor, composer_toolbar};
    composer()
        .one_line(Some(false))
        .child(composer_editor())
        .child(
            composer_toolbar().child(
                composer_select()
                    .child(
                        composer_select_trigger()
                            .accessibility_label(Some("Mode".into()))
                            .child(composer_select_value().text(Some("Agent".into()))),
                    )
                    .child(
                        composer_select_content().title("Mode").child(
                            composer_select_list()
                                .accessibility_label(Some("Mode".into()))
                                .child(
                                    composer_select_item()
                                        .value("agent")
                                        .text(Some("Agent".into())),
                                ),
                        ),
                    ),
            ),
        )
}

#[test]
fn tab_leaves_the_editor_for_a_picker_without_a_tool_button() {
    let mut app = start::<PickerAfterEditor>(Idiom::Desktop, Os::MacOs);
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", "Draft").unwrap();
    app.press_key("tab").unwrap();
    app.settle();
    app.press_key("space").unwrap();
    app.wait_for("role:listbox[Mode]").unwrap();
}

#[component]
fn Modes() -> impl IntoElement {
    let mode = signal(SharedString::from("agent"));
    let items = (0..12)
        .map(|i| SharedString::from(format!("Mode {i}")))
        .collect::<Vec<_>>();
    view()
        .flex_1()
        .justify_end()
        .p_4()
        .child(text(move || format!("Chosen: {}", mode.get())))
        .child(
            composer_select()
                .value(move || Some(mode.get()))
                .on_value_change(move |v: &SharedString| mode.set(v.clone()))
                .child(
                    composer_select_trigger()
                        .test_id(Some("mode".into()))
                        .accessibility_label(move || {
                            Some(SharedString::from(format!("Mode: {}", mode.get())))
                        })
                        .child(composer_select_value().text(move || Some(mode.get()))),
                )
                .child(
                    composer_select_content().title("Mode").child(
                        composer_select_list()
                            .accessibility_label(Some("Mode".into()))
                            .child(
                                composer_select_item()
                                    .value("agent")
                                    .text(Some("Agent".into()))
                                    .description(Some("Reads, edits and runs commands.".into())),
                            )
                            .child(
                                composer_select_item()
                                    .value("plan")
                                    .text(Some("Plan".into()))
                                    .keywords(vec!["roadmap".into()]),
                            )
                            .children(items.into_iter().map(|label| {
                                composer_select_item()
                                    .value(label.clone())
                                    .text(Some(label))
                                    .into_element()
                            })),
                    ),
                ),
        )
}

#[test]
fn the_keys_choose_and_the_trigger_has_the_focus_back() {
    let mut app = start::<Modes>(Idiom::Desktop, Os::MacOs);
    app.wait_for("Chosen: agent").unwrap();
    app.press("id:mode").unwrap();
    // Of more than ten items, a search with the focus.
    app.wait_for("label:Search").unwrap();
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Chosen: plan").unwrap();
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(2))
        .unwrap();
    // Space on the trigger opens it again.
    app.press_key("space").unwrap();
    app.wait_for("role:listbox[Mode]").unwrap();
}

#[test]
fn the_search_finds_items_by_their_keywords() {
    let mut app = start::<Modes>(Idiom::Desktop, Os::MacOs);
    app.wait_for("Chosen: agent").unwrap();
    app.press("id:mode").unwrap();
    app.wait_for("label:Search").unwrap();
    app.type_text("label:Search", "roadmap").unwrap();
    app.wait_until("one match", std::time::Duration::from_secs(2), |s| {
        s.count("role:option").ok() == Some(1)
    })
    .unwrap();
    app.submit("label:Search").unwrap();
    app.wait_for("Chosen: plan").unwrap();
}

#[test]
fn a_phone_has_a_sheet_with_done() {
    let mut app = start::<Modes>(Idiom::Phone, Os::Ios);
    app.wait_for("Chosen: agent").unwrap();
    app.press("id:mode").unwrap();
    app.wait_for("Done").unwrap();
    app.press("Done").unwrap();
    app.wait_for_gone("role:option", std::time::Duration::from_secs(2))
        .unwrap();
    assert!(app.screen().matches("Chosen: agent").unwrap());
}

#[component]
fn Options() -> impl IntoElement {
    let on = signal(false);
    view()
        .p_4()
        .child(
            agentui::components::composer_option_button()
                .pressed(move || Some(on.get()))
                .on_press(move || on.set(!on.get()))
                .child("Plan first"),
        )
        .child(agentui::components::composer_option_button().child("Environment"))
}

#[test]
fn an_option_says_whether_it_is_pressed() {
    // agentui's launch options pass `aria-pressed`; a plain one states none.
    let mut app = start::<Options>(Idiom::Desktop, Os::MacOs);
    app.wait_for("role:button[Plan first]").unwrap();
    let pressed = |app: &Headless, name: &str| {
        app.screen()
            .accessibility_state(&format!("role:button[{name}]"))
            .unwrap()
            .pressed
    };
    assert_eq!(pressed(&app, "Plan first"), Some(nsh_core::Checked::False));
    assert_eq!(pressed(&app, "Environment"), None);
    app.press("role:button[Plan first]").unwrap();
    app.settle();
    assert_eq!(pressed(&app, "Plan first"), Some(nsh_core::Checked::True));
}

#[component]
fn MixedTools() -> impl IntoElement {
    use agentui::components::{ComposerToolItem, composer, composer_toolbar};
    composer()
        .one_line(Some(false))
        .fold_tools(true)
        .tool_items(vec![ComposerToolItem {
            id: "upload".into(),
            label: "Upload file".into(),
            ..Default::default()
        }])
        .tool_content(text("Custom tools"))
        .child(
            composer_toolbar().child(
                composer_select()
                    .value(Some("plan".into()))
                    .child(
                        composer_select_trigger()
                            .child(composer_select_value().text(Some("Planning".into()))),
                    )
                    .child(composer_select_content().title("Mode")),
            ),
        )
}

#[test]
fn sheet_keeps_select_rows_alongside_custom_tools() {
    let mut app = start::<MixedTools>(Idiom::Desktop, Os::MacOs);
    app.wait_for("id:composer:options").unwrap();
    app.press("id:composer:options").unwrap();
    app.wait_for("text:Custom tools").unwrap();
    app.wait_for("text:Upload file").unwrap();
    app.wait_for("label:Mode: Planning").unwrap();
}

#[component]
fn PinnedTools() -> impl IntoElement {
    use agentui::components::{composer, composer_pinned, composer_toolbar};
    composer().one_line(Some(false)).fold_tools(true).child(
        composer_toolbar().child(
            composer_pinned().child(
                composer_select()
                    .value(Some("plan".into()))
                    .child(
                        composer_select_trigger()
                            .child(composer_select_value().text(Some("Pinned value".into()))),
                    )
                    .child(composer_select_content().title("Pinned tool")),
            ),
        ),
    )
}

#[test]
fn two_row_toolbar_keeps_pinned_select_out_of_sheet() {
    let mut app = start::<PinnedTools>(Idiom::Desktop, Os::MacOs);
    app.wait_for("id:composer:options").unwrap();
    app.press("id:composer:options").unwrap();
    app.wait_for("text:Options").unwrap();
    assert_eq!(app.screen().count("text:Pinned tool").unwrap(), 0);
}

#[component]
fn WideToolbar() -> impl IntoElement {
    toolbar_at(620.0)
}

#[test]
fn mode_visibility_follows_the_scaled_toolbar_cutoff() {
    for (scale, count) in [(1.0, 1), (1.5, 0)] {
        let root =
            nsh_testing::windowed_root::<WideToolbar>().tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.idiom = Idiom::Desktop;
        config.environment.os = Os::MacOs;
        config.environment.font_scale = scale;
        config.viewport = Size::new(px(800.0), px(600.0));
        let mut app = Headless::start(config).unwrap();
        app.wait_for("label:Permissions: Plan").unwrap();
        app.settle();
        assert_eq!(app.screen().count("text:Plan").unwrap(), count);
    }
}

#[test]
fn folded_mode_icon_precedes_the_value_in_the_same_row() {
    let mut app = start::<NarrowToolbar>(Idiom::Desktop, Os::MacOs);
    app.wait_for("id:composer:options").unwrap();
    app.press("id:composer:options").unwrap();
    app.wait_for("text:Plan").unwrap();
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let value = nodes
        .iter()
        .find(|node| node.id == screen.id("text:Plan").unwrap())
        .unwrap();
    let icon = nodes
        .iter()
        .find(|node| node.parent == value.parent && node.bounds.origin.x < value.bounds.origin.x)
        .unwrap();
    assert_eq!(icon.bounds.size.width, px(16.0));
    assert_eq!(
        value.bounds.origin.x - icon.bounds.origin.x - icon.bounds.size.width,
        px(4.0)
    );
}

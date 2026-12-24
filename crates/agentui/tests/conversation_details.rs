//! ConversationDetails from Rust, headless: pinned beside the
//! conversation, its sections and rows, the button that hides the card.

use agentui::components;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(800.0), px(600.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Measured() -> impl IntoElement {
    view().w(px(500.0)).h(px(400.0)).child(
        components::conversation_details()
            .details(text("Details body"))
            .child(text("Conversation")),
    )
}

#[test]
fn the_full_area_is_available_without_a_column() {
    let mut app = start::<Measured>();
    app.wait_for("role:region[Details]").unwrap();
    let card = app
        .screen()
        .layout("role:region[Details]")
        .unwrap()
        .unwrap();
    assert_eq!(card.bounds.origin.x.0, 500.0 - 192.0 - 12.0);
}

#[component]
fn Floating() -> impl IntoElement {
    let changes = signal(0);
    view().w(px(200.0)).h(px(400.0)).child(
        components::conversation_details()
            .open(Some(true))
            .default_open(Some(true))
            .on_open_change(move |_: &bool| changes.update(|n| *n += 1))
            .details(text("Floating body"))
            .child(text(move || {
                SharedString::from(format!("Changes {}", changes.get()))
            })),
    )
}

#[test]
fn phone_details_open_in_a_swipe_sheet() {
    let root = nsh_testing::windowed_root::<Floating>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(390.0), px(844.0));
    config.environment.idiom = nsh_core::element::Idiom::Phone;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("role:button[Details]").unwrap();
    app.press("role:button[Details]").unwrap();
    app.wait_for("label:Resize sheet").unwrap();
    app.wait_for("text:Floating body").unwrap();
    app.back().unwrap();
    app.wait_for_gone("label:Resize sheet", std::time::Duration::from_secs(2))
        .unwrap();
    app.wait_for("text:Changes 0").unwrap();
    app.press_key("enter").unwrap();
    assert!(!app.screen().shows("Floating body"));
}

#[test]
fn phone_sheet_returns_keyboard_focus_to_the_details_trigger() {
    let root = nsh_testing::windowed_root::<Floating>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(390.0), px(844.0));
    // Web supports hardware Tab stops on a phone-sized surface.
    config.environment.os = nsh_core::platform::Os::Web;
    config.environment.idiom = nsh_core::element::Idiom::Phone;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("role:button[Details]").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("label:Resize sheet").unwrap();
    app.back().unwrap();
    app.wait_for_gone("label:Resize sheet", std::time::Duration::from_secs(2))
        .unwrap();
    // Enter alone must reopen it after the modal leaves the tree.
    app.press_key("enter").unwrap();
    app.wait_for("label:Resize sheet").unwrap();
}

#[test]
fn the_popover_ignores_pinned_controls() {
    let mut app = start::<Floating>();
    app.wait_for("role:button[Details]").unwrap();
    assert!(!app.screen().shows("Floating body"));
    app.press("role:button[Details]").unwrap();
    app.wait_for("text:Floating body").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("text:Floating body", std::time::Duration::from_secs(2))
        .unwrap();
    assert!(app.screen().shows("Changes 0"));
}

#[component]
fn Sections() -> impl IntoElement {
    view().w(px(600.0)).h(px(400.0)).child(
        components::conversation_details()
            .child(
                view()
                    .w(px(200.0))
                    .child(components::agent_app_column().child("Conversation")),
            )
            .details(
                view()
                    .child(components::conversation_details_section().title("Empty"))
                    .child(
                        components::conversation_details_section()
                            .title("First")
                            .child("One"),
                    )
                    .child(
                        components::conversation_details_section()
                            .title("Second")
                            .child("Two"),
                    ),
            ),
    )
}

#[test]
fn the_first_visible_section_has_no_divider_at_the_pinning_threshold() {
    let mut app = start::<Sections>();
    app.wait_for("role:region[Second]").unwrap();
    let height = |id| {
        app.screen()
            .layout(id)
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0
    };
    assert_eq!(
        height("role:region[Second]"),
        height("role:region[First]") + 1.0
    );
}

#[component]
fn Pinned() -> impl IntoElement {
    let pressed = signal(0u32);
    view().p_4().h(px(400.0)).child(
        components::conversation_details()
            .pinned(true)
            .details(
                components::conversation_details_section()
                    .title("Project")
                    .child(
                        components::conversation_details_row()
                            .plain(true)
                            .label("Name")
                            .child("acme"),
                    )
                    .child(
                        components::conversation_details_row()
                            .chevron(true)
                            .on_press(move || pressed.update(|n| *n += 1))
                            .child("Files"),
                    ),
            )
            .child(text(move || {
                SharedString::from(format!("Pressed {}", pressed.get()))
            })),
    )
}

#[test]
fn a_pinned_card_shows_its_rows_and_hides_from_its_button() {
    let mut app = start::<Pinned>();
    app.wait_for("role:region[Details]").unwrap();
    assert!(app.screen().matches("role:region[Project]").unwrap());
    app.press("role:button[Files]").unwrap();
    app.wait_for("text:Pressed 1").unwrap();
    app.press("role:button[Details]").unwrap();
    app.wait_for_gone("role:region[Details]", std::time::Duration::from_secs(5))
        .unwrap();
}

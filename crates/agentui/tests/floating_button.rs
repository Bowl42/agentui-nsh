//! agentui's FloatingButton from Rust, headless: hidden (`visible` false)
//! it is transparent and takes no presses; shown again it does.

use agentui::components;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Floating() -> impl IntoElement {
    let visible = signal(false);
    let pressed = signal(0_u32);
    view()
        .p_4()
        .gap_2()
        .child(
            components::floating_button()
                .test_id("jump")
                .visible(move || Some(visible.get()))
                .on_press(move || pressed.update(|n| *n += 1))
                .child("Jump to end"),
        )
        .child(
            nsh_base::button()
                .test_id("toggle")
                .on_press(move || visible.update(|v| *v = !*v))
                .child("Toggle"),
        )
        .child(nsh_core::prelude::text(move || {
            SharedString::from(format!("Pressed {}", pressed.get()))
        }))
}

#[test]
fn hidden_it_neither_shows_nor_takes_presses() {
    let mut app = start::<Floating>();
    app.wait_for("Pressed 0").unwrap();
    assert_eq!(app.screen().count("id:jump").unwrap(), 0);
    assert_eq!(app.screen().count("role:button[Jump to end]").unwrap(), 0);
    // No presses reach it while hidden (inert: disabled, no pointer events).
    assert!(app.press("id:jump").is_err());
    app.wait_for("Pressed 0").unwrap();
    app.press("id:toggle").unwrap();
    app.wait_for("Pressed 0").unwrap();
    let style = app.screen().view_style("id:jump").unwrap().unwrap();
    assert_eq!(style.opacity, 1.0);
    assert_eq!(app.screen().count("role:button[Jump to end]").unwrap(), 1);
    app.press("id:jump").unwrap();
    app.wait_for("Pressed 1").unwrap();
    app.press("id:toggle").unwrap();
    app.wait(std::time::Duration::from_millis(200)).unwrap();
    assert_eq!(app.screen().count("id:jump").unwrap(), 0);
}

#[component]
fn Entering() -> impl IntoElement {
    components::floating_button()
        .test_id("entering")
        .child("Start")
}

#[test]
fn entering_button_keeps_its_host_and_becomes_pressable() {
    let mut app = start::<Entering>();
    app.wait_for("id:entering").unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("id:entering"))
            .unwrap()
            .unwrap()
            .name,
        "Start"
    );
    app.press("role:button[Start]").unwrap();
}

#[component]
fn LateVisibility() -> impl IntoElement {
    let visible = signal(None::<bool>);
    view()
        .p_4()
        .gap_2()
        .child(
            components::floating_button()
                .test_id("jump")
                .visible(move || visible.get())
                .child("Jump to end"),
        )
        .child(
            nsh_base::button()
                .test_id("toggle")
                .on_press(move || visible.set(Some(!visible.get_untracked().unwrap_or(true))))
                .child("Toggle"),
        )
}

#[test]
fn an_entering_button_leaves_accessibility_when_visibility_becomes_controlled() {
    let mut app = start::<LateVisibility>();
    let button = "role:button[Jump to end]";
    app.wait_for(button).unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    app.press("id:toggle").unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count(button).unwrap(), 0);
    assert_eq!(app.screen().count("id:jump").unwrap(), 0);
    app.press("id:toggle").unwrap();
    app.wait_for(button).unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    let style = app.screen().view_style("id:jump").unwrap().unwrap();
    assert_eq!(style.opacity, 1.0);
    app.press(button).unwrap();
}

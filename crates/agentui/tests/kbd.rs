//! Kbd and KbdGroup from Rust, headless: key badges render inline at compact
//! height, stay non-interactive, and adapt inside a tooltip or agent-request footer.

use agentui::{slot, ui};
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn RequestFooterKbd() -> impl IntoElement {
    slot::provide("agent-request-footer");
    ui::kbd().test_id("footer-kbd").child("Esc")
}

#[component]
fn Keys() -> impl IntoElement {
    view()
        .p_4()
        .gap_3()
        .child(
            ui::kbd_group()
                .test_id("combo")
                .child(ui::kbd().test_id("mod").child("⌘"))
                .child(ui::kbd().test_id("letter").child("K")),
        )
        .child(request_footer_kbd())
}

#[test]
fn kbd_renders_grouped_keys_and_adapts_in_request_footer() {
    let mut app = start::<Keys>();
    app.wait_for("text:⌘").unwrap();
    app.wait_for("text:K").unwrap();
    app.wait_for("text:Esc").unwrap();

    let mod_box = app.screen().layout("id:mod").unwrap().unwrap().bounds;
    let letter_box = app.screen().layout("id:letter").unwrap().unwrap().bounds;
    // Standalone Kbd is 20pt tall (h-5) and placed side-by-side inside KbdGroup.
    assert_eq!(mod_box.size.height.0, 20.0);
    assert!(letter_box.origin.x.0 > mod_box.origin.x.0);

    // Inside agent-request-footer Kbd drops to 16pt (h-4) and dimmed opacity (0.6).
    let footer_box = app
        .screen()
        .layout("id:footer-kbd")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(footer_box.size.height.0, 16.0);
    let footer_style = app.screen().view_style("id:footer-kbd").unwrap().unwrap();
    assert!((footer_style.opacity - 0.6).abs() < 0.01);
}

//! ConversationMinimap from Rust, headless: its ticks' falloff, a turn
//! chosen, the next turn's button.

use agentui::components::{self, ConversationMinimapItem};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(600.0), px(500.0));
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Map() -> impl IntoElement {
    let active = signal(SharedString::from("turn-4"));
    let items: Vec<ConversationMinimapItem> = (0..5)
        .map(|i| ConversationMinimapItem {
            id: format!("turn-{i}").into(),
            label: format!("Turn {i}").into(),
            ..Default::default()
        })
        .collect();
    view()
        .p_4()
        .child(
            components::conversation_minimap()
                .test_id("map")
                .items(items)
                .active_id(move || Some(active.get()))
                .on_select(move |id: &SharedString| active.set(id.clone())),
        )
        .child(text(move || {
            SharedString::from(format!("Active {}", active.get()))
        }))
}

#[test]
fn ticks_fall_off_round_the_current_turn_and_choose_a_turn() {
    let mut app = start::<Map>();
    app.wait_for("role:navigation[Conversation map]").unwrap();
    let widths: Vec<f32> = (0..5)
        .map(|i| {
            app.screen()
                .layout(&format!("id:map:tick:turn-{i}"))
                .unwrap()
                .expect("a tick")
                .bounds
                .size
                .width
                .0
        })
        .collect();
    assert_eq!(widths, vec![8.0, 11.0, 14.0, 18.0, 24.0]);
    app.press("role:button[Turn 1]").unwrap();
    app.wait_for("text:Active turn-1").unwrap();
    app.press("role:button[Next turn]").unwrap();
    app.wait_for("text:Active turn-2").unwrap();
}

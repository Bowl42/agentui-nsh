//! What a component costs over the primitive it wraps: N texts as agentui's
//! `Text` (a component) and as nsh's `text` (a host element), mounted
//! headless. Run on demand: `cargo test --release --test cost -- --ignored
//! --nocapture`.

use std::time::Instant;

use agentui::ui;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const N: usize = 2000;

#[component]
fn Components() -> impl IntoElement {
    view().child(
        (0..N)
            .map(|i| {
                ui::text()
                    .tone(ui::TextTone::Muted)
                    .child(text(format!("Row {i}")))
            })
            .collect::<Vec<_>>(),
    )
}

#[component]
fn Primitives() -> impl IntoElement {
    view().child(
        (0..N)
            .map(|i| {
                ui::plain_text(
                    format!("Row {i}"),
                    ui::TextSize::Sm,
                    ui::TextTone::Muted,
                    ui::TextWeight::Normal,
                    false,
                )
            })
            .collect::<Vec<_>>(),
    )
}

fn time<C: Component<Props = ()>>() -> std::time::Duration {
    let started = Instant::now();
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut app = Headless::start(EngineConfig::new(root)).expect("the engine starts");
    // The rows mount in one commit: the first on screen means all are made.
    app.wait_for("Row 0").expect("mounted");
    started.elapsed()
}

#[test]
#[ignore = "a measurement, not a check"]
fn a_text_component_costs_little_over_a_text() {
    let _ = time::<Primitives>();
    let primitives = time::<Primitives>();
    let components = time::<Components>();
    println!("{N} texts: primitives {primitives:?}, components {components:?}");
}

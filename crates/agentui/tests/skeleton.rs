//! Skeleton from Rust, headless: renders sized placeholder box with muted fill
//! and theme radius, and honors children or explicit dimensions.

use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Placeholders() -> impl IntoElement {
    view()
        .p_4()
        .gap_2()
        .child(ui::skeleton().test_id("bar").w(px(192.0)).h(px(16.0)))
        .child(
            ui::skeleton()
                .test_id("circle")
                .w(px(32.0))
                .h(px(32.0))
                .rounded_full(),
        )
}

#[test]
fn skeleton_renders_sized_muted_placeholders() {
    let mut app = start::<Placeholders>();
    app.wait_for("id:bar").unwrap();
    let bar = app.screen().layout("id:bar").unwrap().unwrap().bounds;
    assert_eq!(bar.size.width.0, 192.0);
    assert_eq!(bar.size.height.0, 16.0);

    let circle = app.screen().layout("id:circle").unwrap().unwrap().bounds;
    assert_eq!(circle.size.width.0, 32.0);
    assert_eq!(circle.size.height.0, 32.0);

    let style = app.screen().view_style("id:bar").unwrap().unwrap();
    assert!(style.background_color.is_some());
}

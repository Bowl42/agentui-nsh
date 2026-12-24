//! ImageComparison from Rust, headless: renders before/after labels, moves divider
//! via keyboard slider controls (ArrowLeft/Right, Home/End, clamped bounds), and emits
//! PositionChange.

use agentui::components::{self, ComparedImage};
use nsh_core::{
    element::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

const SVG_BEFORE: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A//www.w3.org/2000/svg%22%20width%3D%22400%22%20height%3D%22240%22%3E%3Crect%20width%3D%22400%22%20height%3D%22240%22%20fill%3D%22%23d4d4d4%22/%3E%3C/svg%3E";
const SVG_AFTER: &str = "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A//www.w3.org/2000/svg%22%20width%3D%22400%22%20height%3D%22240%22%3E%3Crect%20width%3D%22400%22%20height%3D%22240%22%20fill%3D%22%23525252%22/%3E%3C/svg%3E";

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = Os::MacOs;
    config.viewport = Size::new(px(480.0), px(400.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Compare() -> impl IntoElement {
    let pos = signal(50.0_f64);
    view()
        .p_4()
        .gap_3()
        .child(
            view().w(px(400.0)).h(px(240.0)).child(
                components::image_comparison()
                    .before(ComparedImage {
                        src: SVG_BEFORE.into(),
                        alt: "Original draft".into(),
                    })
                    .after(ComparedImage {
                        src: SVG_AFTER.into(),
                        alt: "Updated draft".into(),
                    })
                    .position(move || Some(pos.get()))
                    .on_position_change(move |p: &f64| pos.set(*p)),
            ),
        )
        .child(text(move || {
            SharedString::from(format!("Position: {:.0}%", pos.get()))
        }))
}

#[test]
fn image_comparison_moves_divider_with_keyboard_and_clamps_range() {
    let mut app = start::<Compare>();
    app.wait_for("text:Before").unwrap();
    app.wait_for("text:After").unwrap();
    app.wait_for("Position: 50%").unwrap();

    let divider = app
        .screen()
        .accessibility(Some("id:comparison-divider"))
        .unwrap()
        .expect("comparison divider");
    assert_eq!(divider.name, "Before and after");
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("Position: 55%").unwrap();

    // Home jumps to 0% and End jumps to 100%, never outside [0, 100].
    app.press_key("home").unwrap();
    app.wait_for("Position: 0%").unwrap();
    app.press_key("left").unwrap();
    app.wait_for("Position: 0%").unwrap();

    app.press_key("end").unwrap();
    app.wait_for("Position: 100%").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("Position: 100%").unwrap();
}

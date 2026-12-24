//! The base components from Rust, headless: what a pure Rust app (no
//! QuickJS) gets. The TSX library's own tests run against the same
//! components from `gallery/` (docs/porting-rust.md, "Parity").

use agentui::ui::{self, ButtonSize, IconName};
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Buttons() -> impl IntoElement {
    let calls = signal(0_u32);
    view()
        .p_4()
        .gap_2()
        .child(
            ui::button()
                .test_id("save")
                .child(ui::icon().name(IconName::Add01))
                .child("Save")
                .on_press(move || calls.update(|c| *c += 1)),
        )
        .child(
            // agentui's loading button: disabled, a spinner before the label.
            ui::button()
                .test_id("loading")
                .disabled(true)
                .child(ui::spinner())
                .child("Saving"),
        )
        .child(
            // agentui's icon button: an icon size, its name from aria-label.
            ui::button()
                .test_id("add")
                .size(ButtonSize::IconSm)
                .accessibility_label("Add")
                .child(ui::icon().name(IconName::Add01)),
        )
        .child(ui::text().child(text(move || format!("Calls: {}", calls.get()))))
}

#[test]
fn a_button_counts_presses_and_a_disabled_one_refuses_them() {
    let mut app = start::<Buttons>();
    app.wait_for("Calls: 0").unwrap();
    app.press("id:save").unwrap();
    app.wait_for("Calls: 1").unwrap();
    // agentui's loading button is disabled; it does not say busy (no aria-busy).
    assert!(!app.screen().enabled("id:loading").unwrap());
}

#[test]
fn sizes_follow_the_ladder() {
    let mut app = start::<Buttons>();
    app.wait_for("Calls: 0").unwrap();
    let save = app.screen().layout("id:save").unwrap().unwrap();
    assert_eq!(save.bounds.size.height, px(32.0));
    let add = app.screen().layout("id:add").unwrap().unwrap();
    assert_eq!(
        (add.bounds.size.width, add.bounds.size.height),
        (px(28.0), px(28.0))
    );
    let name = app
        .screen()
        .accessibility(Some("id:add"))
        .unwrap()
        .unwrap()
        .name;
    assert_eq!(name, "Add");
}

#[component]
fn HeldIcons() -> impl IntoElement {
    view()
        .p_4()
        .gap_2()
        .child(
            ui::badge()
                .test_id("badge")
                .child(ui::icon().name(IconName::Copy01)),
        )
        .child(
            ui::badge()
                .test_id("sized")
                .child(ui::icon().name(IconName::Copy01).size(ui::IconSize::Lg)),
        )
        .child(text("Ready"))
}

#[test]
fn a_callers_icon_takes_its_holders_size() {
    let mut app = start::<HeldIcons>();
    app.wait_for("Ready").unwrap();
    let screen = app.screen();
    let side = |id: &str| {
        let holder = screen.layout(&format!("id:{id}")).unwrap().unwrap();
        screen
            .layout_nodes()
            .into_iter()
            .find(|n| {
                let (o, h) = (n.bounds.origin, holder.bounds);
                n.kind == nsh_core::ViewKind::Image
                    && o.x >= h.origin.x
                    && o.x < h.origin.x + h.size.width
                    && o.y >= h.origin.y
                    && o.y < h.origin.y + h.size.height
            })
            .map(|n| n.bounds.size.width)
    };
    // agentui's Badge: `[&>svg]:size-3!` for an icon without a size of its own.
    assert_eq!(side("badge"), Some(px(12.0)));
    assert_eq!(side("sized"), Some(px(20.0)));
}

//! AgentLaunch, AgentLaunchList, and AgentLaunchControls from Rust, headless:
//! inclusion checkbox, edit/done toggle hiding non-fixed meta while showing editor,
//! and non-editable proposals without an edit button.

use agentui::components::{self, AgentLaunchMetaEntry};
use agentui::ui;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(640.0), px(600.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Proposals() -> impl IntoElement {
    let included = signal(true);
    let editing = signal(false);
    let prompt = signal(SharedString::from("Audit the build script"));
    view()
        .p_4()
        .gap_3()
        .child(
            components::agent_launch_list()
                .child(
                    components::agent_launch()
                        .title("Build review")
                        .message(move || prompt.get())
                        .meta(vec![
                            AgentLaunchMetaEntry {
                                label: "acme".into(),
                                fixed: true,
                            },
                            AgentLaunchMetaEntry {
                                label: "linux-box".into(),
                                fixed: false,
                            },
                        ])
                        .included(move || Some(included.get()))
                        .on_included_change(move |v: &bool| included.set(*v))
                        .editing(move || Some(editing.get()))
                        .on_editing_change(move |v: &bool| editing.set(*v))
                        .child(
                            ui::input()
                                .test_id("prompt-edit")
                                .value(move || Some(prompt.get()))
                                .on_value_change(move |v: &SharedString| prompt.set(v.clone())),
                        ),
                )
                .child(
                    components::agent_launch()
                        .title("Read-only check")
                        .message("Inspect status")
                        .editable(false)
                        .separated(true),
                ),
        )
        .child(components::agent_launch_controls().child(text(move || {
            SharedString::from(format!(
                "Included: {} Editing: {}",
                included.get(),
                editing.get()
            ))
        })))
}

#[test]
fn agent_launch_toggles_inclusion_and_edit_mode_keeping_fixed_meta() {
    let mut app = start::<Proposals>();
    app.wait_for("text:Build review").unwrap();
    app.wait_for("text:acme · linux-box").unwrap();
    app.wait_for("text:Audit the build script").unwrap();
    app.wait_for("Included: true Editing: false").unwrap();

    // Only the editable proposal has an Edit toggle.
    assert_eq!(app.screen().count("role:button[Edit]").unwrap(), 1);

    // Enter edit mode: non-fixed meta hides, fixed meta stays, editor appears.
    app.press("role:button[Edit]").unwrap();
    app.wait_for("Included: true Editing: true").unwrap();
    app.wait_for("text:acme").unwrap();
    assert!(!app.screen().texts().iter().any(|t| t.contains("linux-box")));
    app.type_text("id:prompt-edit", " now").unwrap();

    // Exit edit mode: updated message shows and non-fixed meta returns.
    app.press("role:button[Done]").unwrap();
    app.wait_for("Included: true Editing: false").unwrap();
    app.wait_for("text:Audit the build script now").unwrap();
    app.wait_for("text:acme · linux-box").unwrap();

    // Unchecking the proposal emits IncludedChange(false).
    app.press("role:checkbox[Start Build review]").unwrap();
    app.wait_for("Included: false Editing: false").unwrap();
}

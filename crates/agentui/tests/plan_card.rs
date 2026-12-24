//! PlanCard from Rust, headless: proposed actions (Implement / Revise), status
//! transitions to decided disclosure row, fold/unfold of long plans, and copy.

use agentui::components::{self, PlanCardStatus};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(540.0), px(960.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Plan() -> impl IntoElement {
    let status = signal(PlanCardStatus::Proposed);
    let last_action = signal(SharedString::from("none"));
    let body = (1..=12)
        .map(|i| format!("{i}. Step {i} for acme release"))
        .collect::<Vec<_>>()
        .join("\n");
    view()
        .p_4()
        .gap_3()
        .child(
            components::plan_card()
                .title(Some("Release plan".into()))
                .status(move || status.get())
                .has_accept(true)
                .has_revise(true)
                .meta(Some("just now".into()))
                .lines(Some(4.0))
                .on_accept(move || {
                    last_action.set("accepted".into());
                    status.set(PlanCardStatus::Accepted);
                })
                .on_revise(move || {
                    last_action.set("revise".into());
                    status.set(PlanCardStatus::Revising);
                })
                .children(SharedString::from(body)),
        )
        .child(text(move || {
            SharedString::from(format!("Action: {}", last_action.get()))
        }))
}

#[test]
fn plan_card_accepts_collapses_to_decided_row_and_discloses_body() {
    let mut app = start::<Plan>();
    app.wait_for("text:Release plan").unwrap();
    app.wait_for("role:button[Implement]").unwrap();
    app.wait_for("role:button[Revise]").unwrap();
    app.wait_for("Action: none").unwrap();

    // Long plan folds with Show all, and unfolds on press.
    app.wait_for("role:button[Show all]").unwrap();
    app.press("role:button[Show all]").unwrap();
    app.wait_for("role:button[Show less]").unwrap();

    // Accepting switches to the compact decided disclosure row.
    app.press("role:button[Implement]").unwrap();
    app.wait_for("Action: accepted").unwrap();
    app.wait_for("text:Implemented · just now").unwrap();
    assert_eq!(app.screen().count("role:button[Implement]").unwrap(), 0);

    // Pressing the decided row discloses the plan body again.
    app.press("text:Release plan").unwrap();
    app.wait_for("role:button[Copy plan]").unwrap();
}

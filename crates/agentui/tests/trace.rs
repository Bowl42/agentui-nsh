//! Trace, TraceLine, TraceIcon, TraceTitle, TraceDescription, and TraceCollapsible
//! from Rust, headless: status rows, collapsible disclosure toggle, and disabled trigger.

use agentui::ui::{self, IconName, TraceLineStatus};
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn InteractiveLine() -> impl IntoElement {
    ui::trace_collapsible().child(
        ui::trace_collapsible_trigger()
            .self_start()
            .child(ui::trace_line().child(ui::trace_title().child("Open report"))),
    )
}

#[test]
fn a_trace_line_in_a_disclosure_uses_hover_ink() {
    let root =
        nsh_testing::windowed_root::<InteractiveLine>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = nsh_core::element::Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let title = "text:Open report";
    app.wait_for(title).unwrap();
    let resting = app.screen().span_style(title).unwrap().color;
    app.hover(title).unwrap();
    app.wait_until("hover ink", std::time::Duration::from_secs(2), |s| {
        s.span_style(title)
            .is_ok_and(|style| style.color != resting)
    })
    .unwrap();
}

#[component]
fn Traces() -> impl IntoElement {
    let open = signal(false);
    view()
        .w(px(420.0))
        .p_4()
        .gap_3()
        .child(
            ui::trace()
                .child(
                    ui::trace_line()
                        .status(Some(TraceLineStatus::Running))
                        .child(ui::trace_icon().child(ui::icon().name(IconName::Search01)))
                        .child(ui::trace_title().child("Searching ~/code/app"))
                        .child(ui::trace_description().child("14 files")),
                )
                .child(
                    ui::trace_line()
                        .status(Some(TraceLineStatus::Error))
                        .child(ui::trace_title().child("Build failed"))
                        .child(ui::trace_description().child("exit 1")),
                )
                .child(
                    ui::trace_collapsible()
                        .open(move || Some(open.get()))
                        .on_open_change(move |v: &bool| open.set(*v))
                        .child(
                            ui::trace_collapsible_trigger()
                                .test_id("toggle")
                                .child(ui::trace_title().child("Command output"))
                                .child(ui::trace_description().child("2 lines")),
                        )
                        .child(
                            ui::trace_collapsible_content()
                                .child(text("warning: unused helper in src/lib.rs")),
                        ),
                )
                .child(
                    ui::trace_collapsible()
                        .child(
                            ui::trace_collapsible_trigger()
                                .test_id("locked")
                                .disabled(true)
                                .child(ui::trace_title().child("Locked details")),
                        )
                        .child(ui::trace_collapsible_content().child(text("Hidden detail"))),
                ),
        )
        .child(text(move || {
            SharedString::from(format!("Open: {}", open.get()))
        }))
}

#[test]
fn trace_renders_status_lines_and_toggles_collapsible_details() {
    let mut app = start::<Traces>();
    app.wait_for("text:Searching ~/code/app").unwrap();
    app.wait_for("text:Build failed").unwrap();
    app.wait_for("Open: false").unwrap();
    assert!(
        !app.screen()
            .texts()
            .contains(&"warning: unused helper in src/lib.rs")
    );

    app.press("id:toggle").unwrap();
    app.wait_for("Open: true").unwrap();
    app.wait_for("text:warning: unused helper in src/lib.rs")
        .unwrap();

    // Closing collapses content again.
    app.press("id:toggle").unwrap();
    app.wait_for("Open: false").unwrap();

    // Disabled trigger refuses presses and keeps content hidden.
    assert!(app.press("id:locked").is_err());
    assert!(!app.screen().texts().contains(&"Hidden detail"));
}

//! ToolCallData from Rust, headless: renders JSON object fields, toggles Raw JSON
//! view, copies original payload, renders plain text fallback, and shows footer note.

use agentui::components;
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
fn ToolData() -> impl IntoElement {
    let raw = signal(false);
    view()
        .p_4()
        .gap_4()
        .child(
            components::tool_call_data()
                .test_id("input")
                .title(Some("Input".into()))
                .value(r#"{"path":"~/code/app","limit":25,"empty":""}"#)
                .structured(true)
                .note(Some("Truncated at 25 lines".into()))
                .raw(move || Some(raw.get()))
                .on_raw_change(move |v: &bool| raw.set(*v)),
        )
        .child(
            components::tool_call_data()
                .test_id("output")
                .title(Some("Output".into()))
                .value("ok: 3 tests passed"),
        )
        .child(text(move || {
            SharedString::from(format!("Raw: {}", raw.get()))
        }))
}

#[test]
fn tool_call_data_renders_fields_toggles_raw_json_and_copies() {
    let mut app = start::<ToolData>();
    app.wait_for("text:Input").unwrap();
    app.wait_for("text:path").unwrap();
    app.wait_for("text:~/code/app").unwrap();
    app.wait_for("text:25").unwrap();
    app.wait_for("text:Empty").unwrap();
    app.wait_for("text:Truncated at 25 lines").unwrap();
    app.wait_for("text:ok: 3 tests passed").unwrap();
    app.wait_for("Raw: false").unwrap();

    // Toggling Raw JSON emits RawChange(true) and switches away from fields view.
    app.press("role:button[Raw JSON]").unwrap();
    app.wait_for("Raw: true").unwrap();

    // Copy writes the original payload to the clipboard.
    app.press("id:input >> role:button[Copy]").unwrap();
    assert_eq!(
        app.screen().clipboard(),
        Some(r#"{"path":"~/code/app","limit":25,"empty":""}"#)
    );
}

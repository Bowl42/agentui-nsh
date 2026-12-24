//! TablePreview from Rust, headless: renders title/size/cells, copies TSV, downloads
//! CSV and Markdown via Download event, opens full-screen dialog, and shows empty state.

use agentui::components::{self, TablePreviewEvent, table_to_csv, table_to_markdown, table_to_tsv};
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(720.0), px(600.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Tables() -> impl IntoElement {
    let downloaded = signal(SharedString::from("none"));
    view()
        .p_4()
        .gap_4()
        .child(
            components::table_preview()
                .test_id("deploys")
                .title(Some("Deploys by region".into()))
                .file_name("deploys")
                .columns(vec!["Region".into(), "Count".into()])
                .rows(vec![
                    vec!["acme-west".into(), "42".into()],
                    vec!["acme-east".into(), "17".into()],
                ])
                .has_download(true)
                .on_download(move |ev: &TablePreviewEvent| {
                    if let TablePreviewEvent::Download(file, format) = ev {
                        downloaded.set(SharedString::from(format!("{format}:{}", file.name)));
                    }
                }),
        )
        .child(
            components::table_preview()
                .title(Some("Empty table".into()))
                .columns(vec!["Name".into()])
                .rows(vec![]),
        )
        .child(text(move || {
            SharedString::from(format!("Download: {}", downloaded.get()))
        }))
}

#[test]
fn table_preview_renders_exports_copies_and_shows_empty_state() {
    let mut app = start::<Tables>();
    app.wait_for("text:Deploys by region").unwrap();
    app.wait_for("text:2 rows · 2 columns").unwrap();
    app.wait_for("text:acme-west").unwrap();
    app.wait_for("text:No data").unwrap();

    // Copy puts TSV on the clipboard.
    app.press("id:deploys >> role:button[Copy as text]")
        .unwrap();
    app.wait_for("id:deploys >> role:button[Copied]").unwrap();
    assert_eq!(
        app.screen().clipboard(),
        Some("Region\tCount\nacme-west\t42\nacme-east\t17")
    );

    // Download CSV emits the formatted file.
    app.press("id:deploys >> role:button[Download]").unwrap();
    app.press("role:menuitem[CSV]").unwrap();
    app.wait_for("Download: csv:deploys.csv").unwrap();

    // Download Markdown emits the markdown file.
    app.press("id:deploys >> role:button[Download]").unwrap();
    app.press("role:menuitem[Markdown]").unwrap();
    app.wait_for("Download: markdown:deploys.md").unwrap();

    // Full screen opens and closes cleanly.
    app.press("id:deploys >> role:button[Full screen]").unwrap();
    app.wait_for("role:button[Close]").unwrap();
    app.press("role:button[Close]").unwrap();
}

#[test]
fn table_serializers_escape_quotes_pipes_and_newlines() {
    let cols = vec![SharedString::from("Name"), SharedString::from("Note")];
    let rows = vec![vec![
        SharedString::from("acme"),
        SharedString::from("a, \"b\" | c"),
    ]];
    assert_eq!(
        table_to_tsv(&cols, &rows),
        "Name\tNote\nacme\t\"a, \"\"b\"\" | c\""
    );
    assert_eq!(
        table_to_csv(&cols, &rows),
        "Name,Note\r\nacme,\"a, \"\"b\"\" | c\""
    );
    assert!(table_to_markdown(&cols, &rows).contains("a, \"b\" \\| c"));
}

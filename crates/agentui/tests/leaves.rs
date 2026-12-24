//! agentui's shared leaves from Rust, headless: what
//! each shows, and the state screen readers hear.

use std::sync::Arc;

use agentui::components;
use nsh_core::Command;
use nsh_core::element::ComponentBuilder;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{Headless, StubNetwork, StubResponse};

fn start<C: Component<Props = ()>>() -> Headless {
    let root = Root::of::<C>().tokens(agentui::theme::snapshot_tokens());
    Headless::start(EngineConfig::new(root)).expect("the engine starts")
}

#[component]
fn Leaves() -> impl IntoElement {
    let running = signal(true);
    view()
        .p_4()
        .gap_2()
        .child(
            components::stat_grid().child(
                components::stat()
                    .child(components::stat_label().child("Requests"))
                    .child(components::stat_value().child("1,204"))
                    .child(components::stat_detail().child("this week")),
            ),
        )
        .child(
            components::fact_list().child(
                components::fact()
                    .label(nsh_core::prelude::text("Region"))
                    .child("linux-box"),
            ),
        )
        .child(
            components::message_divider()
                .test_id("divider")
                .running(running)
                .child("Compacting"),
        )
        .child(components::search_mark().child("acme"))
        .child(
            components::search_highlight()
                .test_id("highlight")
                .terms(vec!["deploy".into()])
                .current(Some(1.0))
                .text(Some(
                    "Deploy the images, then ＤＥＰＬＯＹ the cache.".into(),
                )),
        )
        .child(
            nsh_base::button()
                .test_id("stop")
                .on_press(move || running.set(false))
                .child("Stop"),
        )
}

#[test]
fn stats_facts_a_divider_and_a_mark() {
    let mut app = start::<Leaves>();
    for t in [
        "Requests",
        "1,204",
        "this week",
        "Region",
        "linux-box",
        "Compacting",
        "acme",
    ] {
        app.wait_for(t).unwrap();
    }
    assert!(app.screen().accessibility_state("id:divider").unwrap().busy);
    app.press("id:stop").unwrap();
    app.wait_for("Compacting").unwrap();
    assert!(!app.screen().accessibility_state("id:divider").unwrap().busy);
    let s = app.screen();
    let first = s.span_style("id:highlight >> text:Deploy").unwrap();
    let current = s.span_style("id:highlight >> text:ＤＥＰＬＯＹ").unwrap();
    assert!(first.background.is_some());
    assert!(current.background.is_some());
    assert_ne!(
        first.background, current.background,
        "current search mark should use a stronger tint than ordinary marks"
    );
}

#[component]
fn Copies() -> impl IntoElement {
    view()
        .p_4()
        .gap_2()
        .child(
            components::copy_button()
                .test_id(Some("copy".into()))
                .value("npm install acme"),
        )
        .child(
            components::copy_button()
                .test_id(Some("rich".into()))
                .value("acme")
                .html(Some("<b>acme</b>".into()))
                .show_label(true)
                .labels(components::CopyButtonLabels {
                    copy: "Copy all".into(),
                    ..Default::default()
                }),
        )
}

#[test]
fn a_copy_button_copies_says_so_and_goes_back() {
    let mut app = start::<Copies>();
    app.wait_for("label:Copy").unwrap();
    app.press("id:copy").unwrap();
    app.wait_for("label:Copied").unwrap();
    assert_eq!(app.screen().clipboard(), Some("npm install acme"));
    // Two seconds later it says Copy again.
    app.wait_until("Copy again", std::time::Duration::from_secs(3), |s| {
        s.matches("label:Copy").unwrap_or(false)
    })
    .unwrap();
    // With its label: its words, the text and its HTML on the clipboard.
    app.wait_for("text:Copy all").unwrap();
    app.press("id:rich").unwrap();
    app.wait_for("label:Copied").unwrap();
    let item = app.screen().clipboard_item().cloned().unwrap();
    assert_eq!(item.text, "acme");
    assert_eq!(item.html.as_deref(), Some("<b>acme</b>"));
}

#[component]
fn RemoteImageCopies() -> impl IntoElement {
    let provider_ok: components::CopyProvider = agentui::func::Func(std::rc::Rc::new(|| {
        Box::pin(async {
            Ok(components::CopyPayload {
                image: Some("https://example.com/photo.png".into()),
                ..Default::default()
            })
        })
    }));
    let provider_404: components::CopyProvider = agentui::func::Func(std::rc::Rc::new(|| {
        Box::pin(async {
            Ok(components::CopyPayload {
                image: Some("https://example.com/missing.png".into()),
                ..Default::default()
            })
        })
    }));
    let async_ok_ref = component_ref::<components::CopyButton>();
    let async_404_ref = component_ref::<components::CopyButton>();
    view()
        .p_4()
        .gap_2()
        .child(
            components::copy_button()
                .test_id("remote-ok")
                .value("")
                .image(Some("https://example.com/photo.png".into()))
                .labels(components::CopyButtonLabels {
                    copy: "Copy photo".into(),
                    ..Default::default()
                }),
        )
        .child(
            components::copy_button()
                .test_id("remote-404")
                .value("")
                .image(Some("https://example.com/missing.png".into()))
                .labels(components::CopyButtonLabels {
                    copy: "Copy missing".into(),
                    ..Default::default()
                }),
        )
        .child(
            components::copy_button()
                .test_id("provider-remote-ok")
                .value("")
                .copy_provider(provider_ok)
                .labels(components::CopyButtonLabels {
                    copy: "Provider photo".into(),
                    copied: "Provider copied".into(),
                    ..Default::default()
                }),
        )
        .child(
            components::copy_button()
                .test_id("provider-remote-404")
                .value("")
                .copy_provider(provider_404)
                .labels(components::CopyButtonLabels {
                    copy: "Provider missing".into(),
                    failed: "Provider failed".into(),
                    ..Default::default()
                }),
        )
        .child(
            components::copy_button()
                .test_id("async-remote-ok")
                .component_ref(&async_ok_ref)
                .value("")
                .async_copy(true)
                .on_copy_request(move |id: &u64| {
                    if let Some(api) = async_ok_ref.api::<components::CopyButtonMethods>() {
                        api.resolve_image(*id, "https://example.com/photo.png".into());
                    }
                })
                .labels(components::CopyButtonLabels {
                    copy: "Async photo".into(),
                    copied: "Async copied".into(),
                    ..Default::default()
                }),
        )
        .child(
            components::copy_button()
                .test_id("async-remote-404")
                .component_ref(&async_404_ref)
                .value("")
                .async_copy(true)
                .on_copy_request(move |id: &u64| {
                    if let Some(api) = async_404_ref.api::<components::CopyButtonMethods>() {
                        api.resolve_image(*id, "https://example.com/missing.png".into());
                    }
                })
                .labels(components::CopyButtonLabels {
                    copy: "Async missing".into(),
                    failed: "Async failed".into(),
                    ..Default::default()
                }),
        )
}

#[test]
fn a_copy_button_fetches_remote_images_into_a_data_uri() {
    // Minimal 1x1 PNG header + bytes.
    let png_bytes: Vec<u8> = vec![
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D',
        b'R',
    ];
    let mut ok_response = StubResponse::default();
    ok_response.status = 200;
    ok_response.headers = vec![("content-type".into(), "image/png".into())];
    ok_response.body = png_bytes.clone();
    let mut not_found = StubResponse::default();
    not_found.status = 404;
    let network = Arc::new(StubNetwork::new([
        ("GET https://example.com/photo.png".to_owned(), ok_response),
        ("GET https://example.com/missing.png".to_owned(), not_found),
    ]));
    let root = Root::of::<RemoteImageCopies>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.network = Some(network.clone());
    let mut app = Headless::start(config).expect("the engine starts");

    let assert_copied_png = |app: &Headless| {
        let copied_uri = app
            .screen()
            .commands()
            .iter()
            .find_map(|(_, cmd)| match cmd {
                Command::SetClipboardImage(uri) => Some(uri.clone()),
                _ => None,
            })
            .expect("CopyButton should send SetClipboardImage with a data: URI");
        assert!(
            copied_uri.starts_with("data:image/png;base64,"),
            "expected base64 PNG data URI, got {copied_uri}"
        );
        let (mime, decoded) =
            nsh_core::image::decode_data_uri(&copied_uri).expect("valid data URI");
        assert_eq!(mime, "image/png");
        assert_eq!(decoded, png_bytes);
    };
    let assert_no_clipboard_image = |app: &Headless| {
        assert!(
            !app.screen()
                .commands()
                .iter()
                .any(|(_, cmd)| matches!(cmd, Command::SetClipboardImage(_))),
            "failed fetch must not send SetClipboardImage"
        );
    };

    // Direct native image prop path.
    app.wait_for("label:Copy photo").unwrap();
    app.clear_commands();
    app.press("id:remote-ok").unwrap();
    app.wait_for("label:Copied").unwrap();
    assert_copied_png(&app);

    app.clear_commands();
    app.press("id:remote-404").unwrap();
    app.wait_for("label:Could not copy").unwrap();
    assert_no_clipboard_image(&app);

    // Async CopyProvider returning a remote image URL.
    app.clear_commands();
    app.press("id:provider-remote-ok").unwrap();
    app.wait_for("label:Provider copied").unwrap();
    assert_copied_png(&app);

    app.clear_commands();
    app.press("id:provider-remote-404").unwrap();
    app.wait_for("label:Provider failed").unwrap();
    assert_no_clipboard_image(&app);

    // Imperative async_copy + CopyButtonMethods::resolve_image path.
    app.clear_commands();
    app.press("id:async-remote-ok").unwrap();
    app.wait_for("label:Async copied").unwrap();
    assert_copied_png(&app);

    app.clear_commands();
    app.press("id:async-remote-404").unwrap();
    app.wait_for("label:Async failed").unwrap();
    assert_no_clipboard_image(&app);
}

#[component]
fn LongTexts() -> impl IntoElement {
    let run = "x".repeat(2000);
    view()
        .p_4()
        .gap_2()
        .child(components::long_text().children("short text stays as it is"))
        .child(components::long_text().children(format!("before {run} after")))
}

#[test]
fn long_text_folds_a_long_run_and_shows_more() {
    let mut app = start::<LongTexts>();
    app.wait_for("short text stays as it is").unwrap();
    // The text around the run, the run's first 512 characters, its buttons.
    app.wait_for("text:/^\\s*before\\s*$/").unwrap();
    app.wait_for("text:/^\\s*after\\s*$/").unwrap();
    app.wait_for(&format!("text:{}", "x".repeat(512))).unwrap();
    app.wait_for("Show 1,488 more characters").unwrap();
    app.wait_for("label:Copy all").unwrap();
    app.press("text:Show 1,488 more characters").unwrap();
    app.wait_for(&format!("text:{}", "x".repeat(2000))).unwrap();
    app.wait_for_gone(
        "Show 1,488 more characters",
        std::time::Duration::from_secs(1),
    )
    .unwrap();
}

#[component]
fn Ratios() -> impl IntoElement {
    view()
        .p_4()
        .child(
            components::aspect_ratio_icon()
                .test_id("wide")
                .ratio(Some("16:9".into())),
        )
        .child(components::aspect_ratio_icon().test_id("unknown"))
}

#[test]
fn an_aspect_ratio_icon_is_24_points() {
    let mut app = start::<Ratios>();
    app.wait_for("id:wide").unwrap();
    for id in ["id:wide", "id:unknown"] {
        let b = app.screen().layout(id).unwrap().unwrap().bounds;
        assert_eq!((b.size.width.0, b.size.height.0), (24.0, 24.0));
    }
}

#[component]
fn AsyncCopyButtons() -> impl IntoElement {
    let ok_provider: components::CopyProvider = agentui::func::Func(std::rc::Rc::new(|| {
        Box::pin(async {
            Ok(components::CopyPayload {
                text: "async payload".into(),
                html: Some("<b>async payload</b>".into()),
                ..Default::default()
            })
        })
    }));
    let fail_provider: components::CopyProvider =
        agentui::func::Func(std::rc::Rc::new(|| Box::pin(async { Err(()) })));
    view()
        .p_4()
        .gap_2()
        .child(
            components::copy_button()
                .test_id("async-ok")
                .value("")
                .copy_provider(ok_provider),
        )
        .child(
            components::copy_button()
                .test_id("async-fail")
                .value("")
                .copy_provider(fail_provider),
        )
}

#[test]
fn copy_button_async_provider_copies_and_reports_failure() {
    let mut app = start::<AsyncCopyButtons>();
    app.wait_for("id:async-ok").unwrap();
    app.press("id:async-ok").unwrap();
    app.wait_for("role:button[Copied]").unwrap();
    assert_eq!(app.screen().clipboard(), Some("async payload"));

    app.press("id:async-fail").unwrap();
    app.wait_for("role:button[Could not copy]").unwrap();
}

//! agentui's viewer parts from Rust, headless: the bars,
//! their tools and menus, and what a file with no preview says.

use agentui::{components, ui};
use nsh_core::element::{ComponentBuilder, Idiom};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    // A desktop window wider than the 480-point viewer (the default is a 390-point phone's).
    config.viewport = Size::new(px(800.0), px(600.0));
    Headless::start(config).expect("the engine starts")
}

#[component]
fn Bars() -> impl IntoElement {
    let said = signal(SharedString::from("Ready"));
    components::viewer()
        .w(px(480.0))
        .h(px(320.0))
        .child(
            components::viewer_toolbar()
                .test_id("toolbar")
                .child(
                    components::viewer_tool_group()
                        .child(
                            components::viewer_back()
                                .test_id("back")
                                .on_press(move || said.set("Back".into())),
                        )
                        .child(components::viewer_forward().disabled(true)),
                )
                .child(
                    components::viewer_tools().child(
                        components::viewer_tool_group()
                            .child(
                                components::viewer_tool()
                                    .test_id("wrap")
                                    .label("Wrap lines")
                                    .on_press(move || said.set("Wrapped".into()))
                                    .child(ui::icon().name(ui::IconName::TextWrap)),
                            )
                            .child(
                                components::viewer_add_to_chat()
                                    .on_press(move || said.set("Added".into())),
                            )
                            .child(
                                components::viewer_menu().child(
                                    ui::dropdown_menu_item()
                                        .on_press(move || said.set("Path copied".into()))
                                        .child("Copy path"),
                                ),
                            ),
                    ),
                ),
        )
        .child(
            components::viewer_content()
                .test_id("content")
                .child(text(move || said.get()).test_id("said")),
        )
        .child(
            components::viewer_status_bar()
                .test_id("status")
                .child(components::viewer_status_button().child("Wrap"))
                .child(components::viewer_status_separator())
                .child(components::viewer_status_text().child("1.2 KB")),
        )
}

#[test]
fn a_viewers_bars_name_their_tools_and_report_presses() {
    let mut app = start::<Bars>();
    app.wait_for("role:button[Back]").unwrap();
    // Tools are named by their labels (agentui's defaults where none is given).
    for name in ["Back", "Forward", "Wrap lines", "Add to chat", "More"] {
        app.wait_for(&format!("role:button[{name}]")).unwrap();
    }
    assert!(!app.screen().enabled("role:button[Forward]").unwrap());
    app.press("id:back").unwrap();
    app.wait_for("text:Back").unwrap();
    app.press("role:button[Wrap lines]").unwrap();
    app.wait_for("text:Wrapped").unwrap();
    app.press("role:button[Add to chat]").unwrap();
    app.wait_for("text:Added").unwrap();
    // More opens the app's menu.
    app.press("role:button[More]").unwrap();
    app.press("role:menuitem[Copy path]").unwrap();
    app.wait_for("text:Path copied").unwrap();
    // The bars: a 44pt toolbar; a tool in a group's island is 28pt square.
    let screen = app.screen();
    let bar = screen.layout("id:toolbar").unwrap().unwrap();
    assert_eq!(bar.bounds.size.height, px(44.0));
    let wrap = screen.layout("id:wrap").unwrap().unwrap();
    assert_eq!(
        (wrap.bounds.size.width, wrap.bounds.size.height),
        (px(28.0), px(28.0))
    );
    assert!(screen.texts().contains(&"1.2 KB"));
}

#[component]
fn NoPreview() -> impl IntoElement {
    view()
        .w(px(480.0))
        .gap_2()
        .child(components::viewer_unsupported().test_id("plain"))
        .child(
            components::viewer_unsupported()
                .title(text("No preview for archives"))
                .child(ui::button().child("Download")),
        )
}

#[test]
fn a_file_with_no_preview_says_so_in_agentuis_words_unless_given() {
    let mut app = start::<NoPreview>();
    app.wait_for("text:No preview").unwrap();
    let screen = app.screen();
    assert_eq!(
        screen
            .count("text:This file cannot be shown here.")
            .unwrap(),
        2
    );
    assert_eq!(screen.count("text:No preview for archives").unwrap(), 1);
    assert_eq!(screen.count("role:button[Download]").unwrap(), 1);
}

#[component]
fn Codes() -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .gap_4()
        .child(
            components::qr_code()
                .test_id("pair")
                .value("https://example.com/#pair")
                .size(200.0)
                .caption(text("Scan to pair")),
        )
        .child(
            components::qr_code()
                .value("https://example.com")
                .level(components::QrCodeLevel::H)
                .label("Example code"),
        )
        .child(components::qr_code().value("acme").size(64.0).labels(
            components::PartialQrCodeLabels {
                qr_code: Some("Localized code".into()),
            },
        ))
}

#[test]
fn a_qr_code_is_an_image_named_generically_at_its_size() {
    let mut app = start::<Codes>();
    app.wait_for("text:Scan to pair").unwrap();
    let screen = app.screen();
    // Never the value: "QR code", or the app's label, or its localized name.
    for name in ["QR code", "Example code", "Localized code"] {
        assert_eq!(screen.count(&format!("role:image[{name}]")).unwrap(), 1);
    }
    let plate = screen.layout("role:image[QR code]").unwrap().unwrap();
    assert_eq!(
        (plate.bounds.size.width, plate.bounds.size.height),
        (px(200.0), px(200.0))
    );
    // agentui's default side, 160.
    let plain = screen.layout("role:image[Example code]").unwrap().unwrap();
    assert_eq!(plain.bounds.size.width, px(160.0));
}

#[component]
fn Frame() -> impl IntoElement {
    let said = signal(SharedString::from("Ready"));
    view().w(px(360.0)).h(px(400.0)).child(
        components::viewer_frame()
            .name("notes.txt")
            .has_back(true)
            .on_back(move || said.set("Back selected".into()))
            .facts(vec!["Text".into(), "".into(), "1.2 KB".into()])
            .child(text(move || said.get())),
    )
}

#[test]
fn a_frame_has_its_toolbar_content_and_facts() {
    let mut app = start::<Frame>();
    app.wait_for("text:Ready").unwrap();
    // agentui's facts: the empty one left out, a dot between the others, in one text.
    app.wait_for("text:Text · 1.2 KB").unwrap();
    let screen = app.screen();
    // A 44pt toolbar, the content to the edges, a 36pt status bar.
    let bar = screen.layout("id:viewer-toolbar").unwrap().unwrap();
    assert_eq!(bar.bounds.size.height, px(44.0));
    let content = screen.layout("id:viewer-content").unwrap().unwrap();
    assert_eq!(content.bounds.size.width, px(360.0));
    let status = screen.layout("id:viewer-status-bar").unwrap().unwrap();
    assert_eq!(status.bounds.size.height, px(36.0));
    app.press("role:button[Back]").unwrap();
    app.wait_for("text:Back selected").unwrap();
}

/// A zoom in the frame's toolbar and one in its status bar (verifying
/// `ZoomInToolbar`).
#[component]
fn ZoomPlaces() -> impl IntoElement {
    let zoom = signal(1.0_f64);
    let percent = agentui::node::Node::new(move || {
        components::viewer_zoom()
            .zoom(move || zoom.get())
            .on_zoom_change(move |z: &f64| zoom.set(*z))
    });
    view().w(px(640.0)).h(px(400.0)).child(
        components::viewer_frame()
            .name("plan.png")
            .facts(vec!["PNG".into()])
            .status_bar(true)
            // A Rust caller's slots as nodes, made where the frame places them.
            .slot_nodes(agentui::node::Nodes::of([
                ("zoom", Some(percent.clone())),
                ("controls", Some(percent.clone())),
            ]))
            .child(text(move || format!("zoom {}", zoom.get()))),
    )
}

#[test]
fn the_toolbars_zoom_is_its_percent_with_in_and_out_in_its_menu_the_status_bars_has_buttons() {
    let mut app = start::<ZoomPlaces>();
    app.wait_for("text:zoom 1").unwrap();
    let screen = app.screen();
    let mut nodes = vec![screen.accessibility(None).unwrap().unwrap()];
    while let Some(node) = nodes.pop() {
        assert!(!matches!(node.name.as_str(), "Move the bar" | "Edit"));
        nodes.extend(node.children);
    }
    // A hidden 0×0 group still casts a 1pt shadow at the zoom corner.
    // Inspect mounted nodes, including those omitted by visible selectors.
    let layout = screen.layout_nodes();
    for group in [
        "viewer-tools-group",
        "viewer-app-actions-group",
        "viewer-actions-group",
        "viewer-end-group",
    ] {
        assert!(
            !layout.iter().any(|n| n.test_id.as_deref() == Some(group)),
            "empty toolbar group {group} still mounted"
        );
    }
    // Each trigger speaks its value once, with no second offscreen output.
    assert_eq!(screen.count("label:Zoom 100%").unwrap(), 2);
    // Two percents; in and out as buttons only in the status bar, under the toolbar.
    assert_eq!(screen.count("role:button[Zoom 100%]").unwrap(), 2);
    assert_eq!(screen.count("role:button[Zoom in]").unwrap(), 1);
    assert_eq!(screen.count("role:button[Zoom out]").unwrap(), 1);
    let bar = screen.layout("id:viewer-toolbar").unwrap().unwrap().bounds;
    let zoom_in = screen
        .layout("role:button[Zoom in]")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(zoom_in.origin.y.0 >= bar.origin.y.0 + bar.size.height.0);
    // The toolbar's percent: its menu holds in and out.
    app.press("id:viewer-zoom-group >> role:button[Zoom 100%]")
        .unwrap();
    assert_eq!(app.screen().count("role:menuitem[Zoom in]").unwrap(), 1);
    app.press("role:menuitem[Zoom in]").unwrap();
    app.wait_for("text:zoom 1.25").unwrap();
}

#[component]
fn Edits() -> impl IntoElement {
    view().w(px(360.0)).h(px(400.0)).child(
        components::viewer_frame()
            .name("notes.txt")
            .edits(
                components::viewer_edit_button()
                    .label("Erase")
                    .child(ui::icon().name(ui::IconName::Cancel01)),
            )
            .child(view().flex_1()),
    )
}

#[test]
fn the_edit_bar_drags_within_what_the_viewer_shows_and_escape_puts_it_back() {
    let mut app = start::<Edits>();
    app.wait_for("id:viewer-edit-bar").unwrap();
    let screen = app.screen();
    let content = screen.layout("id:viewer-content").unwrap().unwrap().bounds;
    let bar = screen.layout("id:viewer-edit-bar").unwrap().unwrap().bounds;
    // agentui's place: 12pt over the foot of what it shows, in its middle.
    let foot = content.origin.y.0 + content.size.height.0 - bar.origin.y.0 - bar.size.height.0;
    assert!((foot - 12.0).abs() < 1.0, "{foot}");
    // Dragged far up, it stops at the top of what the viewer shows.
    app.drag(
        "role:button[Move the bar]",
        point(px(-40.0), px(-800.0)),
        Default::default(),
    )
    .unwrap();
    let moved = app
        .screen()
        .layout("id:viewer-edit-bar")
        .unwrap()
        .unwrap()
        .bounds;
    assert!((moved.origin.x.0 - bar.origin.x.0 + 40.0).abs() < 2.0);
    assert!((moved.origin.y.0 - content.origin.y.0).abs() < 1.0);
    app.press_key("escape").unwrap();
    let back = app
        .screen()
        .layout("id:viewer-edit-bar")
        .unwrap()
        .unwrap()
        .bounds;
    assert!((back.origin.x.0 - bar.origin.x.0).abs() < 1.0);
}

#[component]
fn DeepPath() -> impl IntoElement {
    let said = signal(SharedString::from("Ready"));
    let path = std::env::var("SEGS")
        .unwrap_or("var,folders,x9,a1b2c3d4e5f6g7h8i9j0,T".into())
        .split(",")
        .map(String::from)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|l| components::ViewerPathSegment {
            label: l.into(),
            selectable: true,
        })
        .collect::<Vec<_>>();
    view().w(px(320.0)).h(px(300.0)).child(
        components::viewer_frame()
            .name("visual-a1b2c3")
            .path(path)
            .on_select_segment(move |i: &f64| said.set(format!("Folder {i}").into()))
            .child(text(move || said.get())),
    )
}

#[test]
fn a_deep_path_folds_its_folders_above_into_a_menu() {
    let mut app = start::<DeepPath>();
    for id in ["id:viewer-toolbar", "id:viewer-path-group"] {
        println!(
            "L {id} {:?}",
            app.screen().layout(id).ok().flatten().map(|l| l.bounds)
        );
    }
    // agentui's DeepPath: in 320 points the folders above the nearest go into a menu.
    app.wait_for("role:button[Folders above]").unwrap();
    assert_eq!(app.screen().count("role:button[T]").unwrap(), 1);
    app.press("role:button[Folders above]").unwrap();
    app.press("role:menuitem[a1b2c3d4e5f6g7h8i9j0]").unwrap();
    app.wait_for("text:Folder 3").unwrap();
}

#[component]
fn Zoom() -> impl IntoElement {
    let zoom = signal(1.0_f64);
    let fit = signal(false);
    let query = signal(SharedString::default());
    let said = signal(SharedString::from("Ready"));
    view()
        .w(px(480.0))
        .gap_2()
        .child(
            view()
                .flex_row()
                .child(
                    components::viewer_zoom()
                        .zoom(move || zoom.get())
                        .fit(move || fit.get())
                        .has_fit(true)
                        .on_zoom_change(move |z: &f64| {
                            fit.set(false);
                            zoom.set(*z)
                        })
                        .on_fit(move || fit.set(true)),
                )
                .child(text(move || format!("zoom {}", zoom.get()))),
        )
        .child(
            components::viewer_filter()
                .test_id("filter")
                .value(move || query.get())
                .on_value_change(move |v: &SharedString| query.set(v.clone())),
        )
        .child(
            components::viewer_find()
                .test_id("find")
                .value("note")
                .variant(components::ViewerFindVariant::Inline)
                .has_close(true)
                .on_step(move |by: &f64| said.set(format!("Step {by}").into()))
                .on_close(move || said.set("Closed".into())),
        )
        .child(text(move || format!("filter {}", query.get())))
        .child(text(move || said.get()))
}

#[test]
fn a_zoom_steps_by_agentuis_steps_and_a_find_steps_and_closes_by_its_keys() {
    let mut app = start::<Zoom>();
    app.wait_for("text:zoom 1").unwrap();
    // In a status bar: out, the percent (its menu), in and Fit; in goes a step past a fifth.
    app.press("role:button[Zoom in]").unwrap();
    app.wait_for("text:zoom 1.25").unwrap();
    app.press("role:button[Zoom out]").unwrap();
    app.wait_for("text:zoom 1").unwrap();
    app.press("role:button[Zoom 100%]").unwrap();
    app.press("role:menuitemradio[200%]").unwrap();
    app.wait_for("text:zoom 2").unwrap();
    app.press("role:button[Fit]").unwrap();
    assert_eq!(
        app.screen().count("role:button[Fit]").unwrap(),
        1,
        "Fit stays, pressed"
    );
    // A filter's clear button empties it once there is something to empty.
    assert_eq!(app.screen().count("role:button[Clear filter]").unwrap(), 0);
    app.type_text("id:filter", "abc").unwrap();
    app.wait_for("text:filter abc").unwrap();
    app.press("role:button[Clear filter]").unwrap();
    app.wait_for("text:filter ").unwrap();
    // Find: Enter steps on, Shift+Enter back, Escape closes (its own view hears its field's keys).
    app.press("role:button[Next match]").unwrap();
    app.wait_for("text:Step 1").unwrap();
    app.type_text("id:find", "s").unwrap();
    app.press_key("shift+enter").unwrap();
    app.wait_for("text:Step -1").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("text:Closed").unwrap();
}

#[component]
fn Terminals() -> impl IntoElement {
    let said = signal(SharedString::from("Ready"));
    let sessions = signal(vec![
        components::TerminalSession {
            id: "build".into(),
            title: "Build".into(),
            output: "$ build\n\u{1b}[31mfailed\u{1b}[0m once\nDone.\n".into(),
            running: Some(true),
            status: Some("Running · 2m".into()),
        },
        components::TerminalSession {
            id: "test".into(),
            title: "Tests".into(),
            output: "3 checks passed\n".into(),
            running: Some(false),
            status: None,
        },
    ]);
    view()
        .w(px(640.0))
        .h(px(420.0))
        .child(
            components::terminal_viewer()
                .sessions(sessions)
                .has_stop(true)
                .has_send_to_chat(true)
                .has_new(true)
                .on_stop(move |s: &components::TerminalSession| {
                    said.set(format!("Stopped {}", s.id).into())
                })
                .on_send_to_chat(move |s: &components::TerminalSession| {
                    said.set(format!("Sent {}", s.title).into())
                })
                .on_new(move || said.set("New".into())),
        )
        .child(text(said).test_id("said"))
}

#[test]
fn terminal_viewer_tabs_output_and_session_actions() {
    let mut app = start::<Terminals>();
    app.wait_for("Build").unwrap();
    // Its output without escapes, its status, its tools and its controls.
    app.wait_for("failed once").unwrap();
    app.wait_for("Running · 2m").unwrap();
    app.press("role:button[Stop]").unwrap();
    app.wait_for("Stopped build").unwrap();
    app.press("role:button[Send output to chat]").unwrap();
    app.wait_for("Sent Build").unwrap();
    app.press("role:button[New terminal]").unwrap();
    app.wait_for("New").unwrap();
}

#[component]
fn FrameNodes() -> impl IntoElement {
    let start = agentui::node::Node::new(|| text("Start here"));
    let controls = agentui::node::Node::new(|| text("Control here"));
    view().w(px(640.0)).h(px(420.0)).child(
        components::viewer_frame()
            .name("notes.txt")
            .slot_nodes(move || {
                agentui::node::Nodes::of([
                    ("start", Some(start.clone())),
                    ("controls", Some(controls.clone())),
                ])
            })
            .child(text("Body")),
    )
}

#[test]
fn frame_places_nodes() {
    let mut app = start::<FrameNodes>();
    app.wait_for("Body").unwrap();
    eprintln!("{:?}", app.screen().texts());
    app.wait_for("Start here").unwrap();
    app.wait_for("Control here").unwrap();
}

fn overlay_items() -> Vec<components::ViewerOverlayItem> {
    ["first", "second", "third"]
        .into_iter()
        .map(|id| components::ViewerOverlayItem {
            id: id.into(),
            label: format!("{id}.png").into(),
            loading: Some(id == "third"),
            ..Default::default()
        })
        .collect()
}

#[component]
fn Overlay() -> impl IntoElement {
    let open = signal(true);
    let value = signal(SharedString::from("first"));
    let framed = signal(true);
    view()
        .child(text(move || format!("Shown {}", value.get())))
        .child(
            nsh_base::button()
                .test_id("unframe")
                .on_press(move || framed.set(false))
                .child("Unframe"),
        )
        .child(
            components::viewer_overlay()
                .open(move || open.get())
                .label(move || SharedString::from(format!("{}.png", value.get())))
                .items(overlay_items())
                .value(move || Some(value.get()))
                .on_value_change(move |id: &SharedString| value.set(id.clone()))
                .on_open_change(move |o: &bool| open.set(*o))
                .child(
                    when(
                        move || framed.get(),
                        move || {
                            components::viewer_frame()
                                .name(move || format!("{}.png", value.get()))
                                .child("Image")
                        },
                    )
                    .otherwise(|| text("Bare")),
                ),
        )
}

#[test]
fn an_overlay_puts_its_tools_in_the_viewers_titlebar_and_steps_through_its_strip() {
    // On a Mac (the strip is gone on a phone).
    let root = nsh_testing::windowed_root::<Overlay>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.viewport = Size::new(px(800.0), px(600.0));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("role:dialog[first.png]").unwrap();
    // The viewer's toolbar took the overlay's Close: no row of its own.
    app.wait_for("role:button[Close]").unwrap();
    assert_eq!(app.screen().count("id:viewer-overlay-bar").unwrap(), 0);
    // The strip names its items; the one loading is busy.
    for name in ["first.png", "second.png", "third.png"] {
        app.wait_for(&format!("role:button[{name}]")).unwrap();
    }
    // The buttons to the one before and after: disabled at the start.
    assert!(!app.screen().enabled("role:button[Previous image]").unwrap());
    app.press("role:button[Next image]").unwrap();
    app.wait_for("text:Shown second").unwrap();
    app.press("role:button[third.png]").unwrap();
    app.wait_for("text:Shown third").unwrap();
    assert!(!app.screen().enabled("role:button[Next image]").unwrap());
    // ← goes back while the focus is in it.
    app.press_key("left").unwrap();
    app.wait_for("text:Shown second").unwrap();
    // Close closes it.
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog", std::time::Duration::from_secs(2))
        .unwrap();
}

/// The playback half of agentui's MediaViewer in a frame: a recording with
/// a waveform and a transcript (a 48-second length known before it loads,
/// as the headless host loads no media), and a video.
#[component]
fn Playback() -> impl IntoElement {
    use agentui::viewers::media::{self, Media, PlaybackLabels, TranscriptCue};
    let video = signal(false);
    let copied = signal(SharedString::default());
    let audio_media = Media::new();
    let video_media = Media::new();
    let hint = Some(48.0);
    let cues = || {
        vec![
            TranscriptCue {
                start: 0.0,
                text: "First line".into(),
            },
            TranscriptCue {
                start: 9.0,
                text: "A queued message".into(),
            },
            TranscriptCue {
                start: 24.0,
                text: "Final section".into(),
            },
        ]
    };
    let audio_labels = || PlaybackLabels::agentui(false);
    let video_labels = || PlaybackLabels::agentui(true);
    let copy = media::copy_transcript(
        cues,
        audio_labels,
        Some(std::rc::Rc::new(move |t: SharedString| {
            copied.set(t);
            let (reply, replied) = agentui::answer::reply::<()>();
            reply.ok(());
            replied
        })),
        signal(None),
    );
    view()
        .w(px(720.0))
        .h(px(560.0))
        .child(
            view()
                .test_id("to-video")
                .on_press(move || video.set(true))
                .child(text("video")),
        )
        .child(text(move || copied.get()).test_id("copied"))
        .child(dynamic(move || {
            if video.get() {
                components::viewer_frame()
                    .name("demo.mp4")
                    .facts(move || media::video_facts(video_media, hint, vec!["MP4".into()]))
                    .slot_nodes(move || {
                        agentui::node::Nodes::of([(
                            "controls",
                            Some(media::media_controls(
                                video_media,
                                video_labels,
                                agentui::node::Node::none(),
                            )),
                        )])
                    })
                    .child(media::video_stage(
                        video_media,
                        || "https://example.com/demo.mp4".into(),
                        || None,
                        Vec::new,
                        || "demo.mp4".into(),
                        video_labels,
                        hint,
                    ))
                    .into_element()
            } else {
                let copy = copy.clone();
                components::viewer_frame()
                    .name("call.m4a")
                    .facts(move || media::audio_facts(audio_media, hint, vec![]))
                    .slot_nodes(move || {
                        agentui::node::Nodes::of([(
                            "controls",
                            Some(media::media_controls(
                                audio_media,
                                audio_labels,
                                copy.clone(),
                            )),
                        )])
                    })
                    .child(media::audio_body(
                        audio_media,
                        || "https://example.com/call.m4a".into(),
                        || "call.m4a".into(),
                        || Some("sam".into()),
                        || (0..96).map(|i| 0.2 + (i % 7) as f64 / 10.0).collect(),
                        cues,
                        audio_labels,
                        hint,
                    ))
                    .into_element()
            }
        }))
}

#[test]
fn a_recording_seeks_by_its_wave_keys_and_transcript() {
    let mut app = start::<Playback>();
    app.wait_for("First line").unwrap();
    let s = app.screen();
    assert!(
        s.accessibility(Some("role:button[0:00 First line]"))
            .unwrap()
            .unwrap()
            .selected
    );
    assert!(s.texts().contains(&"0:48"));
    // A line of the transcript goes there, and is the one said.
    app.press("role:button[0:09 A queued message]").unwrap();
    assert!(
        app.screen()
            .accessibility(Some("role:button[0:09 A queued message]"))
            .unwrap()
            .unwrap()
            .selected
    );
    // A press on the waveform's middle goes there (agentui's pointer down);
    // its keys: 5 seconds on, Home to the start; its bars played.
    app.press("id:media-viewer-waveform").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:adjustable[Seek]"))
            .unwrap()
            .unwrap()
            .value
            .as_deref(),
        Some("0:24 of 0:48")
    );
    app.press_key("right").unwrap();
    let s = app.screen();
    assert_eq!(
        s.accessibility(Some("role:adjustable[Seek]"))
            .unwrap()
            .unwrap()
            .value
            .as_deref(),
        Some("0:29 of 0:48")
    );
    // (i + 0.5) / 96 <= 29 / 48: the first 58 bars.
    assert_eq!(s.count("id:media-peak-played").unwrap(), 58);
    app.press_key("home").unwrap();
    assert_eq!(app.screen().count("id:media-peak-played").unwrap(), 0);
    // Play, speed, loop, copying the transcript.
    app.press("role:button[Play]").unwrap();
    app.wait_for("role:button[Pause]").unwrap();
    app.press("role:button[Speed 1×]").unwrap();
    app.wait_for("role:button[Speed 1.25×]").unwrap();
    app.press("role:button[Loop]").unwrap();
    // A toggle (agentui's `aria-pressed`): pressed, and drawn so (`bg-muted`).
    let s = app.screen();
    assert_eq!(
        s.accessibility(Some("role:button[Loop]"))
            .unwrap()
            .unwrap()
            .pressed,
        Some(nsh_core::Checked::True)
    );
    assert!(
        s.view_style("role:button[Loop]")
            .unwrap()
            .unwrap()
            .background_color
            .is_some()
    );
    app.press("role:button[Loop]").unwrap();
    let s = app.screen();
    assert_eq!(
        s.accessibility(Some("role:button[Loop]"))
            .unwrap()
            .unwrap()
            .pressed,
        Some(nsh_core::Checked::False)
    );
    app.press("role:button[Copy transcript]").unwrap();
    app.wait_for("role:button[Copied]").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|t| t.contains("0:09 A queued message"))
    );
}

#[test]
fn a_video_plays_mutes_and_seeks_by_its_keys() {
    let mut app = start::<Playback>();
    app.wait_for("First line").unwrap();
    app.press("id:to-video").unwrap();
    app.wait_for("id:media-playback").unwrap();
    app.wait_for("0:48 · MP4").unwrap();
    app.press("id:media-playback").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("0:05").unwrap();
    app.press("role:button[Mute]").unwrap();
    app.wait_for("role:button[Unmute]").unwrap();
    app.press("role:button[Play]").unwrap();
    app.wait_for("role:button[Pause]").unwrap();
}

/// An inline SVG of `w` × `h` (its size known without a host).
fn picture(w: u32, h: u32, fill: &str) -> SharedString {
    format!(
        "data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22{w}%22%20height%3D%22{h}%22%3E%3Crect%20width%3D%22{w}%22%20height%3D%22{h}%22%20fill%3D%22{fill}%22%2F%3E%3C%2Fsvg%3E"
    )
    .into()
}

/// agentui's MediaViewer of an image with two earlier versions, back and
/// forth among the app's images, and a recording beside it.
#[component]
fn Images() -> impl IntoElement {
    use components::{MediaKind, MediaViewerImageVersion};
    let said = signal(SharedString::from("none"));
    let kind = signal(MediaKind::Image);
    view()
        .w(px(800.0))
        .h(px(600.0))
        .child(
            view()
                .flex_row()
                .child(
                    view()
                        .test_id("to-audio")
                        .on_press(move || kind.set(MediaKind::Audio))
                        .child(text("audio")),
                )
                .child(text(move || said.get()).test_id("said")),
        )
        .child(
            components::media_viewer()
                .flex_1()
                .kind(kind)
                .name("hero.png")
                .src(picture(1600, 1067, "gray"))
                .alt("A neutral panel")
                .when(Some(SharedString::from("12:04")))
                .versions(vec![
                    MediaViewerImageVersion {
                        src: picture(1200, 800, "silver"),
                        alt: "The first draft".into(),
                        when: Some("12:01".into()),
                        ..Default::default()
                    },
                    MediaViewerImageVersion {
                        src: picture(1400, 900, "black"),
                        alt: "The second draft".into(),
                        ..Default::default()
                    },
                ])
                .details(vec!["PNG".into(), "412 KB".into()])
                .has_previous(true)
                .has_next(true)
                .duration(Some(48.0))
                .transcript(vec![agentui::viewers::media::TranscriptCue {
                    start: 0.0,
                    text: "First line".into(),
                }])
                .has_copy_transcript(true)
                .on_previous(move || said.set("previous".into()))
                .on_next(move || said.set("next".into()))
                .on_version_change(move |v: &f64| said.set(format!("version {v}").into()))
                .on_copy_transcript(move |e: &components::MediaViewerEvent| {
                    if let components::MediaViewerEvent::CopyTranscript { text, .. } = e {
                        said.set(text.clone())
                    }
                }),
        )
}

#[test]
fn copy_image_aligns_with_the_other_toolbar_buttons() {
    let mut app = start::<Images>();
    app.wait_for("role:button[Copy image]").unwrap();
    app.settle();
    let screen = app.screen();
    let center_y = |selector: &str| {
        let bounds = screen.layout(selector).unwrap().unwrap().bounds;
        bounds.origin.y.0 + bounds.size.height.0 / 2.0
    };
    let copy = center_y("role:button[Copy image]");
    for sibling in [
        "role:button[Compare with the original]",
        "role:button[More]",
    ] {
        let center = center_y(sibling);
        assert!(
            (copy - center).abs() <= 1.0,
            "Copy at {copy}, {sibling} at {center}"
        );
    }
}

#[test]
fn an_image_fits_zooms_and_steps_through_its_versions() {
    let mut app = start::<Images>();
    app.wait_for("id:media-viewer-image").unwrap();
    // No status bar: its facts are in More, the latest's size first.
    app.press("role:button[More]").unwrap();
    app.wait_for("1600 × 1067 · PNG · 412 KB").unwrap();
    app.press_key("escape").unwrap();
    let s = app.screen();
    // Fitted: as wide as its place, at most.
    let stage = s.layout("id:media-viewer-stage").unwrap().unwrap().bounds;
    let image = s.layout("id:media-viewer-image").unwrap().unwrap().bounds;
    assert!(
        (image.size.width.0 - stage.size.width.0).abs() < 1.0
            || (image.size.height.0 - stage.size.height.0).abs() < 1.0
    );
    // + zooms in past the place; 0 fits again.
    app.press("id:media-viewer-stage").unwrap();
    app.press_key("plus").unwrap();
    let wider = app
        .screen()
        .layout("id:media-viewer-image")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(wider.size.width.0 > image.size.width.0 + 1.0);
    app.press_key("0").unwrap();
    let back = app
        .screen()
        .layout("id:media-viewer-image")
        .unwrap()
        .unwrap()
        .bounds;
    assert!((back.size.width.0 - image.size.width.0).abs() < 1.0);
    // The arrows go to the app's others while it fits.
    app.press_key("right").unwrap();
    app.wait_for("next").unwrap();
    // The strip: three versions, the latest checked; the original shown.
    let s = app.screen();
    assert_eq!(s.count("role:radio").unwrap(), 3);
    assert_eq!(
        s.accessibility(Some("role:radio[Version 2]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(nsh_core::Checked::True)
    );
    app.press("role:radio[Original]").unwrap();
    app.wait_for("version 0").unwrap();
    app.press("role:button[More]").unwrap();
    app.wait_for("1200 × 800 · PNG · 412 KB").unwrap();
    app.press_key("escape").unwrap();
    // The original cannot be compared with itself.
    assert!(
        app.screen()
            .accessibility(Some("role:button[Compare with the original]"))
            .unwrap()
            .unwrap()
            .disabled
    );
    // Version 2, compared: the comparison, and its facts before and after.
    app.press("role:radio[Version 2]").unwrap();
    app.press("role:button[Compare with the original]").unwrap();
    app.wait_for("id:comparison-stage").unwrap();
    app.press("role:button[More]").unwrap();
    app.wait_for("Before 12:01 · After 12:04").unwrap();
}

#[test]
fn a_viewer_of_another_kind_plays_and_copies_through_the_app() {
    let mut app = start::<Images>();
    app.wait_for("id:media-viewer-image").unwrap();
    app.press("id:to-audio").unwrap();
    app.wait_for("First line").unwrap();
    app.press("role:button[Copy transcript]").unwrap();
    app.wait_for("0:00 First line").unwrap();
    app.wait_for("role:button[Copied]").unwrap();
    app.press("role:button[Speed 1×]").unwrap();
    app.wait_for("role:button[Speed 1.25×]").unwrap();
}

/// agentui's TableViewer of made-up plans (a CSV's), "@" giving the app
/// the picked cell.
#[component]
fn Plans() -> impl IntoElement {
    use components::{TableViewerColumn, parse_csv};
    let sent = signal(SharedString::from("none"));
    let csv = "plan,region,price,seats\nStarter,eu,9,\"1,204\"\nStarter,us,9,\"3,881\"\nTeam,eu,29,612\nTeam,us,29,\"1,940\"\nScale,eu,99,88\nScale,us,99,241\nStarter,apac,9,702\nTeam,apac,29,133\nScale,apac,99,12\nEnterprise,us,,9";
    let mut all = parse_csv(csv, ',');
    let head = all.remove(0);
    let columns: Vec<TableViewerColumn> = head
        .into_iter()
        .map(|n| TableViewerColumn {
            name: n.into(),
            r#type: None,
        })
        .collect();
    let rows: Vec<Vec<SharedString>> = all
        .into_iter()
        .map(|r| r.into_iter().map(SharedString::from).collect())
        .collect();
    view()
        .w(px(800.0))
        .h(px(600.0))
        .child(text(move || sent.get()).test_id("sent"))
        .child(
            components::table_viewer()
                .flex_1()
                .name("plans.csv")
                .columns(columns)
                .rows(rows)
                .total_rows(Some(1284.0))
                .details(vec!["CSV".into()])
                .has_add_to_chat(true)
                .on_add_to_chat(move |c: &Option<components::TableCellPicked>| {
                    sent.set(match c {
                        Some(c) => format!("{} {} {} {}", c.row, c.column, c.value, c.name).into(),
                        None => "null".into(),
                    })
                }),
        )
}

#[test]
fn a_table_picks_sums_sorts_and_filters_as_agentuis() {
    let mut app = start::<Plans>();
    app.wait_for("1,284 rows · 4 columns · CSV").unwrap();
    let s = app.screen();
    assert_eq!(s.count("role:columnheader[seats num]").unwrap(), 1);
    assert_eq!(s.count("role:columnheader[plan text]").unwrap(), 1);
    // A cell picked: its place and its column's sum in the status bar.
    app.press("role:cell[1,940]").unwrap();
    app.wait_for("Row 4 · seats").unwrap();
    app.wait_for("Sum 8,822").unwrap();
    app.press_key("left").unwrap();
    app.press_key("down").unwrap();
    app.wait_for("Row 5 · price").unwrap();
    app.press_key("up").unwrap();
    app.press_key("right").unwrap();
    app.press("role:button[Add to chat]").unwrap();
    app.wait_for("3 3 1,940 seats").unwrap();
    // Sorted by the picked cell's column, ascending, descending, then as given.
    app.press("role:button[Sort by seats, ascending]").unwrap();
    app.press("role:button[Sort by seats, descending]").unwrap();
    app.press("role:button[Sort by seats, ascending]").unwrap();
    // The picked cell stays the same row of `rows`.
    app.press("role:button[Add to chat]").unwrap();
    app.wait_for("3 3 1,940 seats").unwrap();
    // Filtered: the rows that hold the text, the original numbers kept.
    app.press("role:button[Filter rows]").unwrap();
    app.wait_for("id:table-filter").unwrap();
    app.type_text("id:table-filter", "apac").unwrap();
    app.wait_for("702").unwrap();
    let s = app.screen();
    // The rows of `rows` 7, 8 and 9, numbered as given; the others gone.
    for n in ["7", "8", "9"] {
        assert!(s.texts().contains(&n), "{:?}", s.texts());
    }
    assert!(!s.texts().contains(&"3,881"));
    app.press_key("escape").unwrap();
    app.wait_for("3,881").unwrap();
}

/// 5,000 rows: Shift+End picks the last cell and shows it.
#[component]
fn LongTable() -> impl IntoElement {
    components::table_viewer()
        .w(px(800.0))
        .h(px(600.0))
        .name("events.csv")
        .columns(vec![
            components::TableViewerColumn {
                name: "name".into(),
                r#type: None,
            },
            components::TableViewerColumn {
                name: "count".into(),
                r#type: None,
            },
        ])
        .rows(
            (0..5000)
                .map(|i| vec![format!("row {}", i + 1).into(), format!("{}", i + 1).into()])
                .collect::<Vec<Vec<SharedString>>>(),
        )
        .details(vec!["CSV".into()])
}

#[test]
fn a_long_table_draws_its_rows_in_view_and_goes_to_its_last_cell() {
    let mut app = start::<LongTable>();
    app.wait_for("5,000 rows · 2 columns · CSV").unwrap();
    assert!(app.screen().count("role:row").unwrap() < 80);
    app.press("role:cell[row 1]").unwrap();
    app.press_key("shift+end").unwrap();
    app.wait_for("Row 5000 · count").unwrap();
    app.wait_for("row 5000").unwrap();
}

/// agentui's CodeViewer: a JSON file embedded in a viewer, and code in a
/// block of its own.
#[component]
fn CodeFiles() -> impl IntoElement {
    let json = signal(true);
    let wrapped = signal(SharedString::from("no"));
    let source = "export function imageKey(image) {\n  if (image.content) {\n    return image.content;\n  }\n  return image.path;\n}\n";
    view()
        .w(px(800.0))
        .h(px(600.0))
        .child(
            view()
                .test_id("to-code")
                .on_press(move || json.set(false))
                .child(text("code")),
        )
        .child(text(move || wrapped.get()).test_id("wrapped"))
        .child(dynamic(move || {
            if json.get() {
                components::code_viewer()
                    .flex_1()
                    .variant(components::CodeViewerVariant::Embedded)
                    .name(Some("package.json".into()))
                    .code("{\"name\":\"acme\",\"private\":true}")
                    .on_wrap_change(move |w: &bool| wrapped.set(format!("{w}").into()))
                    .into_element()
            } else {
                components::code_viewer()
                    .flex_1()
                    .title(Some("example.ts".into()))
                    .code(source)
                    .into_element()
            }
        }))
}

#[test]
fn code_formats_finds_goes_to_lines_and_wraps_as_agentuis() {
    let mut app = start::<CodeFiles>();
    app.wait_for("JSON · 1 line").unwrap();
    app.press("role:button[Format JSON]").unwrap();
    app.wait_for("JSON · 4 lines").unwrap();
    app.press("role:button[Wrap lines]").unwrap();
    app.wait_for("true").unwrap();
    // The find: its matches, stepping, `:line`, Escape.
    app.press("role:button[Find]").unwrap();
    app.wait_for("id:code-find").unwrap();
    app.type_text("id:code-find", "a").unwrap();
    app.wait_for("1 of 3").unwrap();
    app.press("role:button[Next match]").unwrap();
    app.wait_for("2 of 3").unwrap();
    app.wait_for("Line 2").unwrap();
    app.press("role:button[Previous match]").unwrap();
    app.press("role:button[Previous match]").unwrap();
    app.wait_for("3 of 3").unwrap();
    app.press_key("cmd+a").unwrap();
    app.type_text("id:code-find", ":9").unwrap();
    app.wait_for("Line 4").unwrap();
    app.press("role:button[Close find]").unwrap();
    app.wait_for_gone("id:code-find", std::time::Duration::from_secs(2))
        .unwrap();
    // In a block of its own: its title, no JSON action.
    app.press("id:to-code").unwrap();
    app.wait_for("example.ts").unwrap();
    assert_eq!(app.screen().count("role:button[Format JSON]").unwrap(), 0);
    app.press("role:button[Find]").unwrap();
    app.type_text("id:code-find", "IMAGE.c").unwrap();
    app.wait_for("1 of 2").unwrap();
}

/// A recording whose app fails to copy its transcript (its reply a failure).
#[component]
fn Refused() -> impl IntoElement {
    components::media_viewer()
        .w(px(800.0))
        .h(px(600.0))
        .kind(components::MediaKind::Audio)
        .name("call.m4a")
        .src("https://example.com/call.m4a")
        .duration(Some(48.0))
        .transcript(vec![agentui::viewers::media::TranscriptCue {
            start: 0.0,
            text: "First line".into(),
        }])
        .has_copy_transcript(true)
        .on_copy_transcript(|e: &components::MediaViewerEvent| {
            if let components::MediaViewerEvent::CopyTranscript { reply, .. } = e {
                reply.fail("Clipboard unavailable");
            }
        })
}

#[test]
fn a_transcript_the_app_fails_to_copy_is_not_said_copied() {
    let mut app = start::<Refused>();
    app.wait_for("First line").unwrap();
    app.press("role:button[Copy transcript]").unwrap();
    app.wait_for("role:button[Copy transcript]").unwrap();
    let s = app.screen();
    assert_eq!(s.count("role:button[Copied]").unwrap(), 0);
}

/// A picture in picture over a page of two things: a page, a command.
#[component]
fn Pip() -> impl IntoElement {
    let said = signal(SharedString::from("Ready"));
    let active = signal(SharedString::from("page"));
    let open = signal(true);
    view()
        .w(px(800.0))
        .h(px(600.0))
        .child(text(move || said.get()))
        .child(
            view()
                .test_id("to-command")
                .on_press(move || active.set("command".into()))
                .child(text("Move on")),
        )
        .child(
            view().relative().flex_1().child(
                components::picture_in_picture()
                    .items(vec![
                        components::PictureInPictureItem {
                            id: "page".into(),
                            title: "Example page".into(),
                            preview: Some("example.com".into()),
                            ..Default::default()
                        },
                        components::PictureInPictureItem {
                            id: "command".into(),
                            title: "Example command".into(),
                            line: Some("Checking the app".into()),
                            status: Some("Running".into()),
                            ..Default::default()
                        },
                    ])
                    .active(move || Some(active.get()))
                    .open(move || open.get())
                    .has_expand(true)
                    .has_close(true)
                    .on_corner_change(move |c: &components::PictureInPictureCorner| {
                        said.set(format!("Corner {c:?}").into());
                    })
                    .on_tucked_change(move |t: &bool| said.set(format!("Tucked {t}").into()))
                    .on_expand(move |id: &SharedString| said.set(format!("Expanded {id}").into()))
                    .on_close(move || open.set(false)),
            ),
        )
}

/// A Mac's desktop (nsh reports a desktop idiom on iOS, the headless
/// default, as a phone).
fn mac_config<C: Component<Props = ()>>() -> EngineConfig {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::element::Os::MacOs;
    config.viewport = Size::new(px(800.0), px(600.0));
    config
}

fn start_mac<C: Component<Props = ()>>() -> Headless {
    Headless::start(mac_config::<C>()).expect("the engine starts")
}

#[test]
fn a_picture_in_picture_follows_turns_minimizes_and_closes() {
    let mut app = start_mac::<Pip>();
    // A card in the bottom end corner, 320 wide, 16 in from its place.
    app.wait_for("id:picture-in-picture").unwrap();
    app.wait_for("text:Example page").unwrap();
    // A region named by what it shows.
    app.wait_for("role:region[Example page]").unwrap();
    let s = app.screen();
    let place = s
        .layout("id:picture-in-picture-place")
        .unwrap()
        .unwrap()
        .bounds;
    let pip = s.layout("id:picture-in-picture").unwrap().unwrap().bounds;
    assert_eq!(pip.size.width, px(320.0));
    let right = place.origin.x.0 + place.size.width.0 - pip.origin.x.0 - pip.size.width.0;
    let bottom = place.origin.y.0 + place.size.height.0 - pip.origin.y.0 - pip.size.height.0;
    assert!(
        (right - 16.0).abs() < 1.0 && (bottom - 16.0).abs() < 1.0,
        "{right} {bottom}"
    );
    // Its dots: the second turns to it, a pill of its line; Follow goes back.
    app.press("role:button[2 of 2: Example command]").unwrap();
    app.wait_for("text:Checking the app").unwrap();
    app.wait_for("role:button[Follow]").unwrap();
    app.press("role:button[Follow]").unwrap();
    app.wait_for("text:Example page").unwrap();
    // The agent moves on: it follows.
    app.press("id:to-command").unwrap();
    app.wait_for("text:Checking the app").unwrap();
    // ← back to the page, the reader's pick.
    app.press("role:button[1 of 2: Example page]").unwrap();
    app.wait_for("text:Example page").unwrap();
    // Minimized, a pill whose line shows the preview again.
    app.press("role:button[Minimize]").unwrap();
    app.wait_for("role:button[Show the preview: Example page]")
        .unwrap();
    app.press("role:button[Show the preview: Example page]")
        .unwrap();
    app.wait_for("role:button[Minimize]").unwrap();
    app.press("role:button[Expand]").unwrap();
    app.wait_for("text:Expanded page").unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("id:picture-in-picture", std::time::Duration::from_secs(2))
        .unwrap();
}

#[test]
fn a_picture_in_picture_is_dragged_to_a_corner_and_tucked_by_its_keys() {
    let mut app = start_mac::<Pip>();
    app.wait_for("text:Example page").unwrap();
    // Dragged up and left past the middle: the top start corner.
    app.drag(
        "id:picture-in-picture-bar",
        point(px(-500.0), px(-300.0)),
        Default::default(),
    )
    .unwrap();
    app.wait_for("text:Corner TopStart").unwrap();
    app.wait(std::time::Duration::from_millis(600)).unwrap();
    let s = app.screen();
    let place = s
        .layout("id:picture-in-picture-place")
        .unwrap()
        .unwrap()
        .bounds;
    let pip = s.layout("id:picture-in-picture").unwrap().unwrap().bounds;
    assert!((pip.origin.x.0 - place.origin.x.0 - 16.0).abs() < 1.0);
    assert!((pip.origin.y.0 - place.origin.y.0 - 16.0).abs() < 1.0);
    // A press on its buttons is no drag.
    app.drag(
        "role:button[Minimize]",
        point(px(300.0), px(0.0)),
        Default::default(),
    )
    .unwrap();
    assert_eq!(app.screen().count("text:Corner TopEnd").unwrap(), 0);
    // Shift and → to the end; again, past it: tucked, its tab showing.
    // Its tab stop: the window itself, after the page's button.
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("shift+right").unwrap();
    app.wait_for("text:Corner TopEnd").unwrap();
    app.press_key("shift+right").unwrap();
    app.wait_for("text:Tucked true").unwrap();
    app.wait_for("role:button[Bring back: Example page]")
        .unwrap();
    app.press("role:button[Bring back: Example page]").unwrap();
    app.wait_for("text:Tucked false").unwrap();
}

/// A files viewer over a small project, the app keeping the pick.
#[component]
fn Files() -> impl IntoElement {
    use agentui::viewers::ViewerFile;
    let selected = signal(None::<SharedString>);
    let said = signal(SharedString::from("Ready"));
    let files = vec![
        ViewerFile::folder(
            "src",
            "src",
            Some(vec![
                ViewerFile::folder(
                    "src/lib",
                    "lib",
                    Some(vec![
                        ViewerFile {
                            status: Some("A".into()),
                            size: Some(300.0),
                            ..ViewerFile::file("src/lib/debounce.ts", "debounce.ts")
                        },
                        ViewerFile {
                            size: Some(1200.0),
                            ..ViewerFile::file("src/lib/utils.ts", "utils.ts")
                        },
                    ]),
                ),
                ViewerFile::folder("src/ui", "ui", None),
            ]),
        ),
        ViewerFile {
            status: Some("M".into()),
            size: Some(2048.0),
            ..ViewerFile::file("readme", "README.md")
        },
        ViewerFile {
            size: Some(90.0),
            ..ViewerFile::file("notes", "notes.txt")
        },
    ];
    view()
        .w(px(800.0))
        .h(px(600.0))
        .child(text(move || said.get()).test_id("said"))
        .child(text(move || selected.get().unwrap_or_default()).test_id("selection"))
        .child(
            components::files_viewer()
                .name("acme")
                .files(Some(files.into()))
                .selected(move || selected.get())
                .default_expanded(vec!["src".into()])
                .on_select(move |f: &agentui::viewers::ViewerFile| selected.set(Some(f.id.clone())))
                .on_open(move |f: &agentui::viewers::ViewerFile| {
                    said.set(format!("Opened {}", f.id).into())
                }),
        )
}

#[test]
fn a_files_list_picks_opens_and_folds_by_its_keys() {
    let mut app = start_mac::<Files>();
    app.wait_for("role:treeitem[src]").unwrap();
    // src open at first; its folders first, then the files, sorted.
    app.wait_for("role:treeitem[lib]").unwrap();
    // All loaded under it counted (agentui's `count` "all").
    app.wait_for("text:7 items · 2 changed").unwrap();
    let s = app.screen();
    let y = |name: &str| {
        s.layout(&format!("role:treeitem[{name}]"))
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y
            .0
    };
    assert!(y("src") < y("lib") && y("lib") < y("ui") && y("ui") < y("notes.txt"));
    assert!(y("notes.txt") < y("README.md"));
    // A press picks; ↓ the next; → opens a folder, → again goes in.
    app.press("role:treeitem[lib]").unwrap();
    app.wait_for("text:src/lib").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("role:treeitem[debounce.ts]").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:src/lib/debounce.ts").unwrap();
    app.press_key("down").unwrap();
    app.wait_for("text:src/lib/utils.ts").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Opened src/lib/utils.ts").unwrap();
    // ← to its folder, ← again folds it.
    app.press_key("left").unwrap();
    app.wait_for("text:src/lib").unwrap();
    app.press_key("left").unwrap();
    app.wait_for_gone("role:treeitem[utils.ts]", std::time::Duration::from_secs(2))
        .unwrap();
    // A folder not loaded: a loading row under it.
    app.press("role:treeitem[ui]").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("role:treeitem[Loading…]").unwrap();
    // Sorted by size, largest first the second time; folders stay first.
    app.press("role:button[Sort by Size]").unwrap();
    app.press("role:button[Sort by Size]").unwrap();
    let s = app.screen();
    let y = |name: &str| {
        s.layout(&format!("role:treeitem[{name}]"))
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y
            .0
    };
    assert!(y("src") < y("README.md") && y("README.md") < y("notes.txt"));
}

#[test]
fn a_files_filter_keeps_matches_and_their_folders() {
    let mut app = start_mac::<Files>();
    app.wait_for("role:treeitem[src]").unwrap();
    app.press("role:button[Filter]").unwrap();
    app.wait_for("id:files-filter").unwrap();
    app.type_text("id:files-filter", "debo").unwrap();
    app.wait_for("role:treeitem[debounce.ts]").unwrap();
    let s = app.screen();
    assert_eq!(s.count("role:treeitem[README.md]").unwrap(), 0);
    assert_eq!(s.count("role:treeitem[lib]").unwrap(), 1);
    // Nothing matches: "No matches".
    app.type_text("id:files-filter", "zz").unwrap();
    app.wait_for("text:No matches").unwrap();
}

#[test]
fn a_files_grid_gallery_and_columns_pick_and_open() {
    let mut app = start_mac::<Files>();
    app.wait_for("role:treeitem[src]").unwrap();
    // The grid: tiles, → picks the next, Enter opens.
    app.press("role:button[Grid]").unwrap();
    app.wait_for("id:file-tile:readme").unwrap();
    app.press("id:file-tile:readme").unwrap();
    app.wait_for("text:readme").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:Opened readme").unwrap();
    // The gallery: the picked one large over a strip; → the next.
    app.press("role:button[Gallery]").unwrap();
    app.wait_for("id:files-preview").unwrap();
    app.press("id:file-tile:readme").unwrap();
    app.press_key("left").unwrap();
    app.wait_for("text:notes").unwrap();
    // The columns: a folder picked opens its column beside.
    app.press("role:button[Columns]").unwrap();
    app.wait_for("role:listbox[acme]").unwrap();
    app.press("role:option[src]").unwrap();
    app.wait_for("role:listbox[src]").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:src/lib").unwrap();
    app.wait_for("role:listbox[lib]").unwrap();
    // A file picked: its preview beside.
    app.press("role:option[utils.ts]").unwrap();
    app.wait_for("id:files-preview").unwrap();
    // A column's border dragged: the column as much wider, kept.
    let width = |app: &mut Headless| {
        app.screen()
            .layout("role:listbox[acme]")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0
    };
    // agentui's w-44, its border inside.
    let before = width(&mut app);
    assert!((before - 176.0).abs() < 1.0, "{before}");
    app.drag(
        "role:adjustable[Resize acme column]",
        point(px(40.0), px(0.0)),
        Default::default(),
    )
    .unwrap();
    app.wait(std::time::Duration::from_millis(100)).unwrap();
    // Wider, up to what the other columns and the preview beside leave
    // it (agentui's `widestFor`: 800 − 240 − 2 × 176 = 208, its border in).
    let after = width(&mut app);
    assert!((after - 208.0).abs() < 1.0, "{before} {after}");
}

/// A PDF of four pages the app gives with their text.
#[component]
fn Pdf() -> impl IntoElement {
    view().w(px(600.0)).h(px(560.0)).child(
        components::pdf_viewer()
            .name("release-notes.pdf")
            .details(vec!["1.4 MB".into()])
            .pages(Some(
                (0..4)
                    .map(|i| components::PdfPage {
                        width: 595.0,
                        height: 842.0,
                        text: Some(
                            format!(
                                "Page {}\nComposer input\nThe composer queues a message.",
                                i + 1
                            )
                            .into(),
                        ),
                        ..Default::default()
                    })
                    .collect(),
            )),
    )
}

#[test]
fn a_pdf_goes_from_page_to_page_fits_and_finds() {
    let mut app = start_mac::<Pdf>();
    app.wait_for("id:pdf-page:0").unwrap();
    app.wait_for("text:PDF · 4 pages · 1.4 MB").unwrap();
    app.wait_for("text:1 / 4").unwrap();
    // Fitted to its width: narrower than 595.
    let page = app
        .screen()
        .layout("id:pdf-page:0")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(page.size.width.0 < 595.0, "{:?}", page.size);
    app.press("role:button[Next page]").unwrap();
    app.wait_for("text:2 / 4").unwrap();
    // The rail: a page's thumbnail goes there.
    app.press("role:button[Page 4 of 4]").unwrap();
    app.wait_for("text:4 / 4").unwrap();
    // Find: each match in the pages' text, stepping across pages.
    app.press("role:button[Find]").unwrap();
    app.wait_for("id:pdf-find").unwrap();
    app.type_text("id:pdf-find", "composer").unwrap();
    app.wait_for("text:1 of 8").unwrap();
    app.wait_for("text:1 / 4").unwrap();
    app.press("role:button[Next match]").unwrap();
    app.press("role:button[Next match]").unwrap();
    app.wait_for("text:3 of 8").unwrap();
    app.wait_for("text:2 / 4").unwrap();
    app.press("role:button[Close find]").unwrap();
    app.wait_for_gone("id:pdf-find", std::time::Duration::from_secs(2))
        .unwrap();
}

#[component]
fn GeneratedGallery() -> impl IntoElement {
    generated_gallery_with("https://example.com/landscape.png")
}

#[component]
fn BundledGallery() -> impl IntoElement {
    generated_gallery_with("asset:/acme-wide.png")
}

fn generated_gallery_with(src: &'static str) -> impl IntoElement {
    components::media_gallery()
        .w(px(752.0))
        .layout(components::MediaGalleryLayout::Flow)
        .items(vec![
            components::MediaItem {
                src: Some(src.into()),
                alt: "Acme landscape".into(),
                width: Some(1536.0),
                height: Some(1024.0),
                ..Default::default()
            },
            components::MediaItem {
                status: Some(components::MediaStatus::Pending),
                alt: "Acme portrait".into(),
                width: Some(1024.0),
                height: Some(1536.0),
                ..Default::default()
            },
        ])
}

const LANDSCAPE_PNG: &[u8] = include_bytes!("../../../gallery/tests/fixtures/acme-wide.png");

#[test]
fn a_generated_image_copies_as_png_while_another_is_pending() {
    let mut response = nsh_testing::StubResponse::default();
    response.status = 200;
    response.body = LANDSCAPE_PNG.to_vec();
    let mut config = mac_config::<GeneratedGallery>();
    config.network = Some(std::sync::Arc::new(nsh_testing::StubNetwork::new([(
        "GET https://example.com/landscape.png".to_owned(),
        response,
    )])));
    assert_gallery_copy(config);
}

#[test]
fn a_bundled_gallery_image_copies_as_png() {
    struct GalleryAssets;
    impl nsh_engine::Assets for GalleryAssets {
        fn read(&self, uri: &str) -> Result<Vec<u8>, String> {
            match uri {
                "asset:/acme-wide.png" => Ok(LANDSCAPE_PNG.to_vec()),
                _ => Err(format!("Unknown asset {uri}")),
            }
        }
    }
    let mut config = mac_config::<BundledGallery>();
    config.assets = Some(std::sync::Arc::new(GalleryAssets));
    assert_gallery_copy(config);
}

fn assert_gallery_copy(config: EngineConfig) {
    let mut app = Headless::start(config).unwrap();
    app.wait_for("role:group[Generating]").unwrap();
    app.press("role:button[Copy image]").unwrap();
    app.wait_for("role:button[Copied]").unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("role:group[Generating]").unwrap(), 1);
    let mut images = screen
        .commands()
        .iter()
        .filter_map(|(_, command)| match command {
            nsh_core::Command::SetClipboardImage(uri) => Some(uri),
            _ => None,
        });
    let (mime, bytes) = nsh_core::image::decode_data_uri(images.next().unwrap()).unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(bytes, LANDSCAPE_PNG);
    assert!(images.next().is_none());
}

/// Three images in a grid of two thumbnails, a deferred one, and two
/// recordings, from Rust.
#[component]
fn Gallery() -> impl IntoElement {
    let said = signal(SharedString::from("None"));
    let image = |alt: &'static str| components::MediaItem {
        src: Some("data:image/png;base64,iVBORw0KGgo=".into()),
        alt: alt.into(),
        width: Some(1600.0),
        height: Some(900.0),
        ..Default::default()
    };
    let recording = |title: &'static str| components::MediaItem {
        kind: Some(components::MediaKind::Audio),
        src: Some("example.wav".into()),
        title: Some(agentui::node::Content::Text(title.into())),
        duration: Some(65.0),
        ..Default::default()
    };
    view()
        .w(px(752.0))
        .gap_3()
        .child(text(move || said.get()))
        .child(
            components::media_gallery()
                .test_id("grid")
                .max(2.0)
                .items(vec![image("First"), image("Second"), image("Third")]),
        )
        .child(
            components::media_gallery()
                .test_id("sound")
                .items(vec![recording("One"), recording("Two")]),
        )
        .child(
            components::media_gallery()
                .test_id("later")
                .items(vec![components::MediaItem {
                    alt: "Deferred".into(),
                    status: Some(components::MediaStatus::Deferred),
                    file_size: Some("2.4 MB".into()),
                    has_load_request: true,
                    width: Some(640.0),
                    height: Some(480.0),
                    ..Default::default()
                }])
                .on_load_request(move |at: &f64| said.set(format!("Load {at}").into())),
        )
}

#[test]
fn a_gallery_shows_thumbnails_opens_its_viewer_loads_and_plays_one_at_a_time() {
    let mut app = start_mac::<Gallery>();
    app.wait_for("id:grid").unwrap();
    // Two thumbnails of three, the last saying how many more; three columns of twelve each.
    let screen = app.screen();
    assert_eq!(screen.count("role:button[First]").unwrap(), 1);
    assert_eq!(screen.count("role:button[Second, 1 more]").unwrap(), 1);
    assert_eq!(screen.count("role:button[Third]").unwrap(), 0);
    let tile = screen.layout("id:grid:card:0").unwrap().unwrap().bounds;
    assert_eq!(tile.size.width.0, 176.0);
    assert_eq!(tile.size.height.0, 176.0);
    // The viewer: all three, gone through and back to the start.
    app.press("role:button[Second, 1 more]").unwrap();
    app.wait_for("role:dialog[Second]").unwrap();
    app.wait_for("text:2 of 3").unwrap();
    app.press("role:button[Next image]").unwrap();
    app.wait_for("text:3 of 3").unwrap();
    app.press("role:button[Next image]").unwrap();
    app.wait_for("text:1 of 3").unwrap();
    app.press("role:dialog >> role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog", std::time::Duration::from_secs(2))
        .unwrap();
    // A deferred image: its shape kept, a button that asks for it.
    let frame = app
        .screen()
        .layout("id:later:frame:0")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!((frame.size.width.0, frame.size.height.0), (320.0, 240.0));
    app.press("role:button[Load image, 2.4 MB]").unwrap();
    app.wait_for("text:Load 0").unwrap();
    // Recordings: their length as loaded (the headless player's minute); one plays at a time.
    assert!(app.screen().shows("1:00"));
    app.press("role:group[One] >> role:button[Play]").unwrap();
    app.wait_for("role:group[One] >> role:button[Pause]")
        .unwrap();
    app.press("role:group[Two] >> role:button[Play]").unwrap();
    app.wait_for("role:group[Two] >> role:button[Pause]")
        .unwrap();
    app.wait_for("role:group[One] >> role:button[Play]")
        .unwrap();
}

/// A remote page from Rust: a picture frame, a prompt and a select, the
/// inputs it sends.
#[component]
fn Remote() -> impl IntoElement {
    let remote = signal(components::BrowserRemote::default());
    let sent = signal(Vec::<SharedString>::new());
    let frame = components::BrowserRemoteFrame {
        src: Some("data:image/png;base64,iVBORw0KGgo=".into()),
        width: 800.0,
        height: 480.0,
        ..Default::default()
    };
    view()
        .w(px(400.0))
        .child(
            nsh_base::button()
                .test_id("show")
                .on_press(move || {
                    remote.set(components::BrowserRemote {
                        frame: Some(frame.clone()),
                        ..Default::default()
                    })
                })
                .child(text("Show")),
        )
        .child(
            nsh_base::button()
                .test_id("ask")
                .on_press(move || {
                    remote.update(|r| {
                        r.dialog = Some(components::BrowserRemoteDialog {
                            r#type: components::BrowserRemoteDialogType::Confirm,
                            message: "Leave the form?".into(),
                            default_text: None,
                        })
                    })
                })
                .child(text("Ask")),
        )
        .child(
            components::browser_remote_page()
                .title("Remote page")
                .host("example.com")
                .remote(move || remote.get())
                .h(px(300.0))
                .on_input(move |i: &components::BrowserRemoteInput| {
                    if i.r#type == "dialog" {
                        remote.update(|r| r.dialog = None);
                    }
                    let said = match i.r#type.as_ref() {
                        "pointer" => format!(
                            "pointer {} {:.0} {:.0}",
                            i.action.clone().unwrap_or_default(),
                            i.x.unwrap_or(-1.0),
                            i.y.unwrap_or(-1.0)
                        ),
                        "dialog" => format!("dialog {}", i.accept == Some(true)),
                        other => other.to_string(),
                    };
                    sent.update(|s| s.push(said.into()));
                }),
        )
        .child(text(move || sent.get().join(", ")))
}

#[test]
fn a_remote_page_connects_maps_presses_and_answers_dialogs() {
    let mut app = start_mac::<Remote>();
    // Before its first frame: connecting; its room said at once.
    app.wait_for("role:progressbar[Connecting]").unwrap();
    app.wait_for("text:resize").unwrap();
    app.press("id:show").unwrap();
    app.wait_for("id:remote-picture").unwrap();
    assert_eq!(
        app.screen().count("role:progressbar[Connecting]").unwrap(),
        0
    );
    // A press in the picture, in the page's pixels (400 points show 800).
    app.press("id:browser-remote").unwrap();
    // A finger (the headless press): down and up, as a touch.
    app.wait_for("text:resize, pointer down 400 300, pointer up 400 300")
        .unwrap();
    // A script's confirm: answered no by Cancel.
    app.press("id:ask").unwrap();
    app.wait_for("text:example.com says").unwrap();
    app.press("role:button[Cancel]").unwrap();
    app.wait_for_gone("text:Leave the form?", std::time::Duration::from_secs(2))
        .unwrap();
    let texts: Vec<String> = app.screen().texts().iter().map(|t| t.to_string()).collect();
    assert!(
        texts.iter().any(|t| t.ends_with("dialog false")),
        "{texts:?}"
    );
}

/// A web page's tools from Rust: its console's errors, picking and the
/// viewport menu change the view.
#[component]
fn WebTools() -> impl IntoElement {
    let view_now = signal(components::BrowserWebView::default());
    let content = components::BrowserWebContent {
        url: "https://example.com/".into(),
        console: Some(vec![
            components::BrowserConsoleMessage {
                id: "1".into(),
                level: components::BrowserConsoleLevel::Error,
                text: "TypeError".into(),
                ..Default::default()
            },
            components::BrowserConsoleMessage {
                id: "2".into(),
                text: "Ready".into(),
                ..Default::default()
            },
        ]),
        ..Default::default()
    };
    view()
        .w(px(480.0))
        .child(
            components::browser_web_tools()
                .content(content)
                .pickable(true)
                .view(move || view_now.get())
                .on_view_change(move |v: &components::BrowserWebView| view_now.set(v.clone())),
        )
        .child(text(move || {
            let v = view_now.get();
            format!(
                "picking {} console {} device {:?}",
                v.picking, v.console, v.device
            )
        }))
}

#[test]
fn web_tools_count_errors_pick_and_size_the_viewport() {
    let mut app = start_mac::<WebTools>();
    app.wait_for("role:button[Console, 1 error]").unwrap();
    app.wait_for("id:browser-console-count").unwrap();
    app.press("role:button[Point at an element]").unwrap();
    app.wait_for("text:picking true console false device Fill")
        .unwrap();
    // The console closes picking, as agentui's.
    app.press("role:button[Console, 1 error]").unwrap();
    app.wait_for("text:picking false console true device Fill")
        .unwrap();
    app.press("role:button[Viewport]").unwrap();
    app.wait_for("text:390 × 844").unwrap();
    app.press("text:Phone").unwrap();
    app.wait_for("text:picking false console true device Phone")
        .unwrap();
}

/// A web page from Rust: stage & devices, agent bar/target/cursor & take over,
/// console & network drawer, and notices (not running / load failed).
#[component]
fn WebPageHarness() -> impl IntoElement {
    let mode = signal(0u8); // 0 = live+agent, 1 = not running, 2 = failed
    let agent_on = signal(true);
    let view_now = signal(components::BrowserWebView::default());
    let log = signal(SharedString::from("idle"));

    let content = computed(move || match mode.get() {
        1 => components::BrowserWebContent {
            url: "http://localhost:5173/".into(),
            running: Some(false),
            ..Default::default()
        },
        2 => components::BrowserWebContent {
            url: "https://example.com/".into(),
            error: Some("502 Bad Gateway".into()),
            ..Default::default()
        },
        _ => components::BrowserWebContent {
            url: "https://example.com/".into(),
            html: Some("<html><body><button>Go</button></body></html>".into()),
            agent: agent_on.get().then(|| components::BrowserAgent {
                action: Some("Clicking Go".into()),
                cursor: Some(components::BrowserAgentCursor {
                    x: 100.0,
                    y: 200.0,
                    label: Some("Click".into()),
                }),
                target: Some(components::BrowserBox {
                    x: 32.0,
                    y: 180.0,
                    width: 80.0,
                    height: 32.0,
                }),
            }),
            console: Some(vec![
                components::BrowserConsoleMessage {
                    id: "1".into(),
                    level: components::BrowserConsoleLevel::Error,
                    text: "TypeError: Missing price".into(),
                    source: Some("app.ts:10".into()),
                    count: Some(2.0),
                },
                components::BrowserConsoleMessage {
                    id: "2".into(),
                    level: components::BrowserConsoleLevel::Log,
                    text: "vite ready".into(),
                    ..Default::default()
                },
            ]),
            network: Some(vec![
                components::BrowserNetworkRequest {
                    id: "ok".into(),
                    method: "GET".into(),
                    url: "https://example.com/plans".into(),
                    status: Some(200.0),
                    time: Some(42.0),
                    size: Some(2048.0),
                },
                components::BrowserNetworkRequest {
                    id: "fail".into(),
                    method: "POST".into(),
                    url: "https://example.com/api/fail".into(),
                    status: Some(0.0),
                    time: Some(1500.0),
                    size: None,
                },
            ]),
            ..Default::default()
        },
    });

    view()
        .w(px(760.0))
        .h(px(580.0))
        .flex_col()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    nsh_base::button()
                        .test_id("mode-not-running")
                        .on_press(move || mode.set(1))
                        .child(text("NotRunning")),
                )
                .child(
                    nsh_base::button()
                        .test_id("mode-failed")
                        .on_press(move || mode.set(2))
                        .child(text("Failed")),
                )
                .child(
                    components::browser_web_tools()
                        .content(move || content.get())
                        .view(move || view_now.get())
                        .pickable(true)
                        .on_view_change(move |v: &components::BrowserWebView| {
                            view_now.set(v.clone())
                        }),
                )
                .child(text(move || log.get()).test_id("web-log")),
        )
        .child(
            components::browser_web_page()
                .title("acme")
                .content(move || content.get())
                .view(move || view_now.get())
                .has_pick(true)
                .has_take_over(true)
                .has_ask_agent(true)
                .has_refresh_network(true)
                .has_retry(true)
                .has_open_address(true)
                .has_other_address(true)
                .recent(vec![components::BrowserRecent {
                    address: "example.com/docs".into(),
                    meta: Some("1d".into()),
                }])
                .on_view_change(move |v: &components::BrowserWebView| view_now.set(v.clone()))
                .on_take_over(move || {
                    agent_on.set(false);
                    log.set("took-over".into());
                })
                .on_ask_agent(move |m: &components::BrowserConsoleMessage| {
                    log.set(format!("ask:{}", m.id).into());
                })
                .on_refresh_network(move || log.set("refreshed".into()))
                .on_retry(move || {
                    mode.set(0);
                    log.set("retried".into());
                })
                .on_open_address(move |a: &SharedString| log.set(format!("open:{a}").into()))
                .on_other_address(move || log.set("other".into())),
        )
}

#[test]
fn a_web_page_shows_agent_devices_console_and_notices() {
    let mut app = start_mac::<WebPageHarness>();
    app.wait_for("id:browser-agent-layer").unwrap();
    // Agent bar, target outline (4pt outset per agentui), and cursor.
    assert!(
        app.screen()
            .shows("Agent is using the browser · Clicking Go")
    );
    assert!(app.screen().shows("Click"));
    let layer = app
        .screen()
        .layout("id:browser-agent-layer")
        .unwrap()
        .unwrap()
        .bounds;
    let target = app
        .screen()
        .layout("id:browser-agent-target")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(target.origin.x.0 - layer.origin.x.0, 28.0);
    assert_eq!(target.origin.y.0 - layer.origin.y.0, 176.0);
    assert_eq!(target.size.width.0, 88.0);
    assert_eq!(target.size.height.0, 40.0);
    app.press("role:button[Take over]").unwrap();
    app.wait_for("text:took-over").unwrap();
    assert_eq!(app.screen().count("id:browser-agent-layer").unwrap(), 0);

    // Viewport device bezel & rotation.
    app.press("role:button[Viewport]").unwrap();
    app.press("role:menuitemradio[Phone]").unwrap();
    app.wait_for("id:browser-device-size").unwrap();
    assert!(app.screen().texts().iter().any(|t| t.contains("390 × 844")));
    app.press("role:button[Viewport]").unwrap();
    app.press("role:menuitem[Rotate]").unwrap();
    assert!(app.screen().texts().iter().any(|t| t.contains("844 × 390")));

    // Console & Network drawer.
    app.press("role:button[Console, 1 error]").unwrap();
    app.wait_for("id:console:1").unwrap();
    app.press("id:console:1 >> role:button[Ask agent]").unwrap();
    app.wait_for("text:ask:1").unwrap();
    app.press("role:tab[Network]").unwrap();
    app.wait_for("id:request:fail").unwrap();
    app.press("role:button[Refresh requests]").unwrap();
    app.wait_for("text:refreshed").unwrap();
    app.press("role:button[Close console]").unwrap();
    app.wait_for_gone("id:browser-console", std::time::Duration::from_secs(2))
        .unwrap();

    // Not running notice & recent address.
    app.press("id:mode-not-running").unwrap();
    app.wait_for("text:Nothing is running on localhost:5173")
        .unwrap();
    app.press("role:button[Open another address]").unwrap();
    app.wait_for("text:other").unwrap();
    app.press("role:button[example.com/docs · 1d]").unwrap();
    app.wait_for("text:open:example.com/docs").unwrap();

    // Load failed notice & Retry.
    app.press("id:mode-failed").unwrap();
    app.wait_for("text:Could not load example.com").unwrap();
    assert!(app.screen().shows("502 Bad Gateway"));
    app.press("role:button[Retry]").unwrap();
    app.wait_for("text:retried").unwrap();
    app.wait_for("id:browser-web-stage").unwrap();
}

#[component]
fn BrowserToolbarHarness() -> impl IntoElement {
    let tab = signal(components::BrowserTab {
        id: "t1".into(),
        pages: vec![
            components::BrowserPage {
                id: "p0".into(),
                title: "Home".into(),
                location: Some("https://example.com/".into()),
                content: components::BrowserContent::web(components::BrowserWebContent {
                    url: "https://example.com/".into(),
                    running: Some(true),
                    ..Default::default()
                }),
                ..Default::default()
            },
            components::BrowserPage {
                id: "p1".into(),
                title: "Pricing".into(),
                location: Some("https://example.com/pricing".into()),
                content: components::BrowserContent::web(components::BrowserWebContent {
                    url: "https://example.com/pricing".into(),
                    running: Some(true),
                    ..Default::default()
                }),
                ..Default::default()
            },
        ],
        index: 1,
        pane: None,
        pinned: false,
    });
    let web_view = signal(components::BrowserWebView::default());
    let log = signal(SharedString::from("ready"));
    let start = components::BrowserStart {
        actions: vec![components::BrowserStartAction {
            id: "term".into(),
            label: "Terminal".into(),
            shortcut: Some("⌘T".into()),
            ..Default::default()
        }],
        suggested: vec![components::BrowserStartLink {
            page: components::BrowserPage {
                id: "app".into(),
                title: "app.ts".into(),
                content: components::BrowserContent::code("const x = 1;", Some("ts".into())),
                ..Default::default()
            },
            ..Default::default()
        }],
        recent: vec![components::BrowserStartLink {
            page: components::BrowserPage {
                id: "docs".into(),
                title: "Docs".into(),
                content: components::BrowserContent::code("# docs", Some("md".into())),
                ..Default::default()
            },
            description: Some(agentui::node::Content::Text("example.com/docs".into())),
            time: Some(agentui::node::Content::Text("2m".into())),
        }],
    };

    view()
        .w(px(760.0))
        .h(px(580.0))
        .flex_col()
        .child(text(move || log.get()).test_id("tb-log"))
        .child(
            components::page_toolbar()
                .tab(move || tab.get())
                .web_view(move || web_view.get())
                .pickable(true)
                .on_back(move || {
                    tab.update(|t| t.index = t.index.saturating_sub(1));
                    log.set("back".into());
                })
                .on_forward(move || {
                    tab.update(|t| t.index = (t.index + 1).min(t.pages.len() - 1));
                    log.set("forward".into());
                })
                .on_reload(move || log.set("reload".into()))
                .on_submit_address(move |addr: &SharedString| {
                    log.set(format!("submit:{addr}").into())
                })
                .on_web_view_change(move |v: &components::BrowserWebView| {
                    web_view.set(v.clone());
                    log.set(format!("pick:{}", v.picking).into());
                }),
        )
        .child(
            components::start_page()
                .start(start)
                .show_address(false)
                .on_action(move |id: &SharedString| log.set(format!("action:{id}").into()))
                .on_open_link(move |pg: &components::BrowserPage| {
                    log.set(format!("link:{}", pg.id).into())
                }),
        )
}

#[test]
fn a_browser_toolbar_and_start_page_drive_address_and_links() {
    let mut app = start_mac::<BrowserToolbarHarness>();
    app.wait_for("id:browser-web-toolbar").unwrap();
    assert_eq!(app.screen().count("id:browser-address-display").unwrap(), 1);
    assert_eq!(app.screen().count("role:image[Running]").unwrap(), 1);

    app.press("role:button[Back]").unwrap();
    app.wait_for("text:back").unwrap();
    app.press("role:button[Forward]").unwrap();
    app.wait_for("text:forward").unwrap();
    app.press("role:button[Reload]").unwrap();
    app.wait_for("text:reload").unwrap();
    app.press("role:button[Point at an element]").unwrap();
    app.wait_for("text:pick:true").unwrap();

    // Start page column width & actions/links.
    let start_box = app
        .screen()
        .layout("id:browser-start")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(start_box.size.width.0 <= 784.0);
    app.press("role:button[Terminal]").unwrap();
    app.wait_for("text:action:term").unwrap();
    app.press("role:button[app.ts]").unwrap();
    app.wait_for("text:link:app").unwrap();
    app.press("role:button[Docs]").unwrap();
    app.wait_for("text:link:docs").unwrap();
}

#[component]
fn BrowserTabsHarness() -> impl IntoElement {
    let tab_page =
        |id: &'static str, title: &'static str, count: Option<f64>| components::BrowserPage {
            id: id.into(),
            title: title.into(),
            location: Some(format!("https://example.com/{id}").into()),
            count,
            content: components::BrowserContent::code(title, Some("ts".into())),
            ..Default::default()
        };
    let pane1 = components::Pane {
        id: "p1".into(),
        tabs: vec![
            components::BrowserTab {
                id: "t1".into(),
                pages: vec![tab_page("code", "Code", None)],
                index: 0,
                pane: None,
                pinned: true,
            },
            components::BrowserTab {
                id: "t2".into(),
                pages: vec![tab_page("changes", "Changes", Some(3.0))],
                index: 0,
                pane: None,
                pinned: false,
            },
            components::BrowserTab {
                id: "t3".into(),
                pages: vec![tab_page("term", "Terminal", None)],
                index: 0,
                pane: None,
                pinned: false,
            },
        ],
        active: Some("t1".into()),
    };
    let pane2 = components::Pane {
        id: "p2".into(),
        tabs: vec![components::BrowserTab {
            id: "t4".into(),
            pages: vec![tab_page("web", "Browser", None)],
            index: 0,
            pane: None,
            pinned: false,
        }],
        active: Some("t4".into()),
    };
    let panes = signal(vec![pane1, pane2]);
    let focused = signal(SharedString::from("p1"));
    let appearance = signal(components::BrowserTabAppearance::Titlebar);
    let log = signal(SharedString::from("ready"));

    let current_pane = computed(move || {
        let f = focused.get();
        panes.with(|all| {
            all.iter()
                .find(|p| p.id == f)
                .cloned()
                .unwrap_or_else(|| all[0].clone())
        })
    });
    let pane_num = computed(move || {
        let f = focused.get();
        panes.with(|all| all.iter().position(|p| p.id == f).map_or(1, |i| i + 1))
    });

    view()
        .w(px(760.0))
        .h(px(400.0))
        .flex_col()
        .child(text(move || log.get()))
        .child(
            view().h(px(52.0)).flex_row().child(
                components::browser_tab_bar()
                    .pane(move || current_pane.get())
                    .panes(move || panes.get())
                    .number(move || pane_num.get())
                    .stacked(true)
                    .has_new_tab(true)
                    .appearance(move || appearance.get())
                    .on_select_tab(move |id: &SharedString| {
                        let id = id.clone();
                        let f = focused.get_untracked();
                        panes.update(|all| {
                            if let Some(pn) = all.iter_mut().find(|p| p.id == f) {
                                pn.active = Some(id.clone());
                            }
                        });
                        log.set(format!("select:{id}").into());
                    })
                    .on_close_tab(move |id: &SharedString| {
                        let id = id.clone();
                        let f = focused.get_untracked();
                        panes.update(|all| {
                            if let Some(pn) = all.iter_mut().find(|p| p.id == f) {
                                pn.tabs.retain(|t| t.id != id);
                                if pn.active.as_ref() == Some(&id) {
                                    pn.active = pn.tabs.first().map(|t| t.id.clone());
                                }
                            }
                        });
                        log.set(format!("close:{id}").into());
                    })
                    .on_move_tab(move |m: &components::BrowserTabMove| {
                        log.set(format!("move:{}:{}:{}", m.tab, m.pane, m.index).into());
                    })
                    .on_split_tab(move |id: &SharedString| {
                        log.set(format!("split:{id}").into());
                    })
                    .on_new_tab(move || log.set("new-tab".into()))
                    .on_focus_pane(move |pid: &SharedString| {
                        focused.set(pid.clone());
                        log.set(format!("pane:{pid}").into());
                    }),
            ),
        )
}

#[test]
fn a_browser_tab_bar_selects_closes_moves_previews_and_switches_panes() {
    let mut app = start_mac::<BrowserTabsHarness>();
    app.wait_for("id:browser-bar").unwrap();

    // Pinned tab has no close button; unpinned tabs do; count is in accessible name.
    assert_eq!(app.screen().count("role:button[Close Code]").unwrap(), 0);
    assert_eq!(app.screen().count("role:tab[Changes 3]").unwrap(), 1);
    assert_eq!(app.screen().count("role:button[Close Changes]").unwrap(), 1);

    // Titlebar dividers: t1 is active -> no divider after t1; t2 & t3 unselected -> divider after t2.
    assert_eq!(app.screen().count("id:browser-tab-divider:t1").unwrap(), 0);
    assert_eq!(app.screen().count("id:browser-tab-divider:t2").unwrap(), 1);
    assert_eq!(app.screen().count("id:browser-tab-divider:t3").unwrap(), 0);

    // Selecting t2 hides both dividers (t2 is active between t1 and t3).
    app.press("role:tab[Changes 3]").unwrap();
    app.wait_for("text:select:t2").unwrap();
    assert_eq!(app.screen().count("id:browser-tab-divider:t1").unwrap(), 0);
    assert_eq!(app.screen().count("id:browser-tab-divider:t2").unwrap(), 0);

    // New tab button.
    app.press("role:button[New tab]").unwrap();
    app.wait_for("text:new-tab").unwrap();

    // Close button on unpinned tab.
    app.press("role:button[Close Terminal]").unwrap();
    app.wait_for("text:close:t3").unwrap();
    assert_eq!(app.screen().count("role:tab[Terminal]").unwrap(), 0);

    // Pane switcher dropdown in stacked mode.
    app.press("role:button[Pane 1/2]").unwrap();
    app.press("role:menuitemradio[2 Browser]").unwrap();
    app.wait_for("text:pane:p2").unwrap();
    assert_eq!(app.screen().count("role:tab[Browser]").unwrap(), 1);
}

#[component]
fn BrowserPagesHarness() -> impl IntoElement {
    let sample_diff = "--- a/app.ts\n+++ b/app.ts\n@@ -1,2 +1,2 @@\n-const a = 1;\n+const a = 2;\n export { a };\n";
    let all_pages = vec![
        components::BrowserPage {
            id: "code".into(),
            title: "app.ts".into(),
            content: components::BrowserContent::code(
                "const a = 1;\nconst b = 2;\nexport { a, b };",
                Some("ts".into()),
            ),
            ..Default::default()
        },
        components::BrowserPage {
            id: "diff".into(),
            title: "Changes".into(),
            content: components::BrowserContent::diff_text(sample_diff),
            ..Default::default()
        },
        components::BrowserPage {
            id: "table".into(),
            title: "plans.csv".into(),
            content: components::BrowserContent::table(components::BrowserTableContent {
                csv: Some("plan,seats\nStarter,4\nPro,12\n".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        components::BrowserPage {
            id: "term".into(),
            title: "pnpm dev".into(),
            content: components::BrowserContent::terminal("ready on localhost:5173\n"),
            ..Default::default()
        },
        components::BrowserPage {
            id: "files".into(),
            title: "Files".into(),
            content: components::BrowserContent::files(vec![
                components::BrowserFile::dir(
                    "src",
                    "src",
                    vec![components::BrowserFile::file("deploy.ts", "src/deploy.ts")],
                ),
                components::BrowserFile::file("package.json", "package.json"),
            ]),
            ..Default::default()
        },
        components::BrowserPage {
            id: "custom".into(),
            title: "Notes".into(),
            content: components::BrowserContent::custom(agentui::node::Content::Text(
                "Custom note body".into(),
            )),
            ..Default::default()
        },
    ];
    let tab = signal(components::BrowserTab {
        id: "t1".into(),
        pages: all_pages,
        index: 0,
        pane: None,
        pinned: false,
    });
    let log = signal(SharedString::from("ready"));

    let switch_btn = |idx: usize, name: &'static str| {
        nsh_base::button()
            .test_id(&format!("go-{name}"))
            .on_press(move || tab.update(|t| t.index = idx))
            .child(text(name))
    };

    view()
        .w(px(760.0))
        .h(px(580.0))
        .flex_col()
        .child(
            view()
                .flex_row()
                .gap_1()
                .child(text(move || log.get()))
                .child(switch_btn(0, "code"))
                .child(switch_btn(1, "diff"))
                .child(switch_btn(2, "table"))
                .child(switch_btn(3, "term"))
                .child(switch_btn(4, "files"))
                .child(switch_btn(5, "custom")),
        )
        .child(
            components::browser_page_view()
                .tab(move || tab.get())
                .page(move || tab.with(|t| t.current().cloned().unwrap_or_default()))
                .has_add_to_chat(true)
                .has_open_file(true)
                .has_new_terminal(true)
                .on_back(move || {
                    tab.update(|t| t.index = t.index.saturating_sub(1));
                    log.set("back".into());
                })
                .on_forward(move || {
                    tab.update(|t| t.index = (t.index + 1).min(t.pages.len() - 1));
                    log.set("forward".into());
                })
                .on_add_to_chat(move |e: &components::BrowserPageViewEvent| {
                    if let components::BrowserPageViewEvent::AddToChat { page, part } = e {
                        let tag = if let Some(p) = part {
                            if let Some(c) = &p.cell {
                                format!("cell:{}:{}", c.name, c.value)
                            } else if let Some(s) = &p.session {
                                format!("session:{}", s.id)
                            } else if let Some(f) = &p.file {
                                format!("file:{}", f.path)
                            } else {
                                "page".to_string()
                            }
                        } else {
                            "page".to_string()
                        };
                        log.set(format!("chat:{}:{tag}", page.id).into());
                    }
                })
                .on_open_file(move |e: &components::BrowserPageViewEvent| {
                    if let components::BrowserPageViewEvent::OpenFile { file, .. } = e {
                        log.set(format!("open:{}", file.path).into());
                    }
                })
                .on_new_terminal(move |pg: &components::BrowserPage| {
                    log.set(format!("new-term:{}", pg.id).into());
                }),
        )
}

#[test]
fn browser_page_view_renders_all_viewer_and_content_kinds() {
    let mut app = start_mac::<BrowserPagesHarness>();
    // Code page
    app.wait_for("text:TS · 3 lines").unwrap();
    app.press("role:button[Add to chat]").unwrap();
    app.wait_for("text:chat:code:page").unwrap();

    // Diff page
    app.press("id:go-diff").unwrap();
    app.wait_for("text:1 file · +1 −1").unwrap();

    // Table page (CSV parsed + cell Add to chat)
    app.press("id:go-table").unwrap();
    app.wait_for("role:cell[12]").unwrap();
    app.press("role:cell[12]").unwrap();
    app.press("role:button[Add to chat]").unwrap();
    app.wait_for("text:chat:table:cell:seats:12").unwrap();

    // Terminal page (New terminal + Send output to chat)
    app.press("id:go-term").unwrap();
    app.wait_for("role:button[New terminal]").unwrap();
    app.press("role:button[New terminal]").unwrap();
    app.wait_for("text:new-term:term").unwrap();
    app.press("role:button[Send output to chat]").unwrap();
    app.wait_for("text:chat:term:session:term").unwrap();

    // Files page (select + Add to chat + Back)
    app.press("id:go-files").unwrap();
    app.wait_for("role:treeitem[package.json]").unwrap();
    app.press("role:treeitem[package.json]").unwrap();
    app.press("role:button[Add to chat]").unwrap();
    app.wait_for("text:chat:files:file:package.json").unwrap();
    app.press("role:button[Back]").unwrap();
    app.wait_for("text:back").unwrap();

    // Custom page
    app.press("id:go-custom").unwrap();
    app.wait_for("text:Custom note body").unwrap();
}

#[component]
fn FullBrowserHarness() -> impl IntoElement {
    let note_val = signal(String::new());
    let note_node = agentui::node::Node::new(move || {
        view()
            .flex_col()
            .child(
                nsh_core::element::input()
                    .test_id("browser-note")
                    .value(move || note_val.get())
                    .on_change(move |v: &str| note_val.set(v.to_string()))
                    .w_full()
                    .h_8(),
            )
            .child(text(move || format!("note:{}", note_val.get())))
    });
    let initial = components::BrowserState {
        tabs: vec![
            components::BrowserTab {
                id: "notes".into(),
                pages: vec![components::BrowserPage {
                    id: "notes".into(),
                    title: "Notes".into(),
                    content: components::BrowserContent::custom(agentui::node::Content::Node(
                        note_node,
                    )),
                    ..Default::default()
                }],
                index: 0,
                pane: None,
                pinned: true,
            },
            components::BrowserTab {
                id: "web".into(),
                pages: vec![components::BrowserPage {
                    id: "https://example.com/".into(),
                    title: "example.com".into(),
                    location: Some("https://example.com/".into()),
                    content: components::BrowserContent::web(components::BrowserWebContent {
                        url: "https://example.com/".into(),
                        html: Some("<html><body>acme</body></html>".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                }],
                index: 0,
                pane: None,
                pinned: false,
            },
        ],
        active: Some("notes".into()),
        panes: None,
    };
    let ctrl = components::use_browser(initial);
    let log = signal(SharedString::from("ready"));
    let start = components::BrowserStart {
        actions: vec![components::BrowserStartAction {
            id: "term".into(),
            label: "Terminal".into(),
            ..Default::default()
        }],
        suggested: vec![components::BrowserStartLink {
            page: components::BrowserPage {
                id: "app.ts".into(),
                title: "app.ts".into(),
                content: components::BrowserContent::code("export const x = 1;", Some("ts".into())),
                ..Default::default()
            },
            ..Default::default()
        }],
        recent: Vec::new(),
    };

    view()
        .w(px(760.0))
        .h(px(580.0))
        .flex_col()
        .child(
            view()
                .flex_row()
                .gap_1()
                .child(text(move || log.get()))
                .child(
                    nsh_base::button()
                        .test_id("split-web")
                        .on_press(move || ctrl.split("web", components::SplitSide::End, None))
                        .child(text("Split")),
                )
                .child(
                    nsh_base::button()
                        .test_id("close-all")
                        .on_press(move || ctrl.state.set(components::BrowserState::default()))
                        .child(text("Close all")),
                ),
        )
        .child(
            components::browser()
                .state(move || ctrl.get())
                .start(Some(start))
                .on_state_change(move |next: &components::BrowserState| {
                    ctrl.state.set(next.clone());
                })
                .on_start_action(move |id: &SharedString| log.set(format!("action:{id}").into())),
        )
}

#[test]
fn new_tab_and_the_start_address_are_adjacent_keyboard_stops() {
    let mut app = start_mac::<FullBrowserHarness>();
    app.wait_for("role:button[New tab]").unwrap();
    app.press("role:button[New tab]").unwrap();
    app.wait_for("id:browser-start").unwrap();
    app.settle();
    app.press_key("shift+tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("y").unwrap();
    app.settle();
    assert_eq!(
        app.screen().input_text("id:browser-address").unwrap(),
        Some("y")
    );
    app.press_key("backspace").unwrap();
    app.press_key("shift+tab").unwrap();
    app.press_key("space").unwrap();
    app.settle();
    assert_eq!(app.screen().count("role:tab[New tab]").unwrap(), 2);
}

#[test]
fn a_browser_opens_switches_navigates_splits_and_empties() {
    let mut app = start_mac::<FullBrowserHarness>();
    app.wait_for("id:browser").unwrap();
    // Pinned tab has no close button; custom note input survives tab switching.
    assert_eq!(app.screen().count("role:button[Close Notes]").unwrap(), 0);
    app.type_text("id:browser-note", "kept").unwrap();
    app.press("role:tab[example.com]").unwrap();
    app.wait_for("id:browser-address").unwrap();
    app.press("role:tab[Notes]").unwrap();
    app.wait_for("text:note:kept").unwrap();

    // Split creates browser-dock and 2 tablists.
    assert_eq!(app.screen().count("id:browser-dock").unwrap(), 0);
    app.press("id:split-web").unwrap();
    app.wait_for("id:browser-dock").unwrap();
    assert_eq!(app.screen().count("role:tablist").unwrap(), 2);

    // Close all -> shows start page with suggested link that opens a tab again.
    app.press("id:close-all").unwrap();
    app.wait_for("id:browser-start").unwrap();
    assert_eq!(app.screen().count("role:tablist").unwrap(), 0);
    app.press("role:button[Terminal]").unwrap();
    app.wait_for("text:action:term").unwrap();
    app.press("role:button[app.ts]").unwrap();
    app.wait_for("role:tab[app.ts]").unwrap();
}

#[component]
fn TouchSmallButtons() -> impl IntoElement {
    let show = signal(false);
    view()
        .w(px(390.0))
        .p_6()
        .gap_6()
        .child(
            ui::button()
                .test_id("reveal")
                .on_press(move || show.set(true))
                .child("Show"),
        )
        .child(when(
            move || show.get(),
            move || {
                view()
                    .gap_4()
                    .child(
                        components::media_gallery_action()
                            .label("Inspect")
                            .child(ui::icon().name(ui::IconName::Copy01)),
                    )
                    .child(components::viewer_back())
            },
        ))
}

#[test]
fn small_buttons_enlarge_their_hit_area_on_touch_but_not_on_desktop() {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    let collect = |idiom: Idiom| {
        let root = nsh_testing::windowed_root::<TouchSmallButtons>()
            .tokens(agentui::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.idiom = idiom;
        config.environment.os = if idiom == Idiom::Desktop {
            nsh_core::element::Os::MacOs
        } else {
            nsh_core::element::Os::Ios
        };
        config.viewport = Size::new(px(390.0), px(600.0));
        let mut app = Headless::start(config).expect("the engine starts");
        app.wait_for("id:reveal").unwrap();
        let slops = Arc::new(Mutex::new(HashMap::<nsh_core::NodeId, EdgeInsets>::new()));
        let seen = slops.clone();
        app.observe(move |_, batch| {
            let mut map = seen.lock().unwrap();
            for item in &batch.items {
                if let nsh_core::MountItem::ViewProps { id, props } = item {
                    map.insert(*id, props.hit_slop);
                }
            }
        });
        app.press("id:reveal").unwrap();
        app.wait_for("role:button[Inspect]").unwrap();
        let inspect_id = app.screen().id("role:button[Inspect]").unwrap();
        let back_id = app.screen().id("role:button[Back]").unwrap();
        let inspect_box = app
            .screen()
            .layout("role:button[Inspect]")
            .unwrap()
            .unwrap()
            .bounds
            .size;
        let back_box = app
            .screen()
            .layout("role:button[Back]")
            .unwrap()
            .unwrap()
            .bounds
            .size;
        let map = slops.lock().unwrap();
        (
            inspect_box,
            map.get(&inspect_id).copied().unwrap_or_default(),
            back_box,
            map.get(&back_id).copied().unwrap_or_default(),
        )
    };

    // Desktop: visual size kept, zero hit_slop.
    let (di_size, di_slop, db_size, db_slop) = collect(Idiom::Desktop);
    assert_eq!((di_size.width, di_size.height), (px(24.0), px(24.0)));
    assert_eq!(di_slop, EdgeInsets::default());
    assert_eq!((db_size.width, db_size.height), (px(28.0), px(28.0)));
    assert_eq!(db_slop, EdgeInsets::default());

    // Phone (coarse pointer): visual size kept, 12pt slop on 24pt action (48pt) and 8pt on 28pt tool (44pt).
    let (pi_size, pi_slop, pb_size, pb_slop) = collect(Idiom::Phone);
    assert_eq!((pi_size.width, pi_size.height), (px(24.0), px(24.0)));
    assert_eq!(pi_slop, EdgeInsets::all(px(12.0)));
    assert_eq!((pb_size.width, pb_size.height), (px(28.0), px(28.0)));
    assert_eq!(pb_slop, EdgeInsets::all(px(8.0)));
}

#[component]
fn FilesFilterFocus() -> impl IntoElement {
    let selected = signal(None::<SharedString>);
    let files = vec![
        agentui::viewers::ViewerFile::file("readme", "README.md"),
        agentui::viewers::ViewerFile::file("cargo", "Cargo.toml"),
    ];
    components::files_viewer()
        .w(px(640.0))
        .h(px(360.0))
        .name("acme")
        .files(Some(files.into()))
        .selected(move || selected.get())
        .on_select(move |f: &agentui::viewers::ViewerFile| selected.set(Some(f.id.clone())))
}

#[test]
fn files_viewer_focuses_its_filter_when_opened_from_rust() {
    let mut app = start_mac::<FilesFilterFocus>();
    app.wait_for("text:README.md").unwrap();
    app.wait_for("text:Cargo.toml").unwrap();
    // Pressing Filter opens ViewerFilter and focuses its inner Input via TextInputMethods.
    app.press("role:button[Filter]").unwrap();
    app.wait_for("id:files-filter").unwrap();
    // Typing keys without clicking the input verifies focus moved to the filter field.
    for key in ["r", "e", "a", "d", "m", "e"] {
        app.press_key(key).unwrap();
    }
    app.wait_for_gone("text:Cargo.toml", std::time::Duration::from_secs(2))
        .unwrap();
    assert!(app.screen().shows("README.md"));
}

#[component]
fn FilesWithFileProps() -> impl IntoElement {
    let selected = signal(None::<SharedString>);
    let log = signal(SharedString::from(""));
    let files = vec![
        agentui::viewers::ViewerFile::file("keep", "keep.txt"),
        agentui::viewers::ViewerFile::file("block", "block.txt"),
    ];
    let file_props: agentui::func::Func<
        dyn Fn(&agentui::viewers::ViewerFile) -> components::FileElementProps,
    > = agentui::func::Func(std::rc::Rc::new(
        move |file: &agentui::viewers::ViewerFile| {
            let id = file.id.clone();
            let blocked = id == "block";
            components::FileElementProps {
                accessibility_label: Some(format!("File {}", file.name).into()),
                accessibility_description: Some(format!("Tag {}", file.id).into()),
                test_id: Some(format!("custom:{id}").into()),
                on_press: Some(agentui::func::Func(std::rc::Rc::new(
                    move |_: &PressEvent| {
                        log.update(|s| {
                            *s = format!("{s}{id},").into();
                        });
                        blocked
                    },
                ))),
                ..Default::default()
            }
        },
    ));
    view()
        .w(px(640.0))
        .h(px(400.0))
        .child(
            components::files_viewer()
                .flex_1()
                .name("acme")
                .files(Some(files.into()))
                .selected(move || selected.get())
                .file_props(Some(file_props))
                .on_select(move |f: &agentui::viewers::ViewerFile| {
                    selected.set(Some(f.id.clone()))
                }),
        )
        .child(text(move || {
            format!(
                "sel:{} log:{}",
                selected.get().unwrap_or_default(),
                log.get()
            )
        }))
}

#[test]
fn files_viewer_applies_file_props_attributes_and_handlers() {
    let mut app = start_mac::<FilesWithFileProps>();
    app.wait_for("id:custom:keep").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_description("id:custom:keep")
            .unwrap()
            .as_deref(),
        Some("Tag keep")
    );
    app.wait_for("role:treeitem[File keep.txt]").unwrap();
    // Pressing `block` runs on_press which returns true (preventDefault) -> selection stays empty.
    app.press("id:custom:block").unwrap();
    app.wait_for("text:sel: log:block,").unwrap();
    // Pressing `keep` runs on_press (returns false) and then selects `keep`.
    app.press("id:custom:keep").unwrap();
    app.wait_for("text:sel:keep log:block,keep,").unwrap();
}

#[component]
fn FilesRtl() -> impl IntoElement {
    let selected = signal(Some(SharedString::from("src")));
    let files = vec![agentui::viewers::ViewerFile::folder(
        "src",
        "src",
        Some(vec![agentui::viewers::ViewerFile::file("main", "main.rs")]),
    )];
    view()
        .w(px(640.0))
        .h(px(400.0))
        .child(
            components::files_viewer()
                .flex_1()
                .name("acme")
                .files(Some(files.into()))
                .selected(move || selected.get())
                .on_select(move |f: &agentui::viewers::ViewerFile| {
                    selected.set(Some(f.id.clone()))
                }),
        )
        .child(text(move || {
            format!("picked:{}", selected.get().unwrap_or_default())
        }))
}

#[test]
fn files_viewer_swaps_left_and_right_arrows_in_rtl() {
    let root = nsh_testing::windowed_root::<FilesRtl>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::element::Os::MacOs;
    config.environment.rtl = true;
    config.viewport = Size::new(px(800.0), px(600.0));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("id:file-row:src").unwrap();
    app.press("id:file-row:src").unwrap();
    // In RTL, Left expands the folder (logical Right) and second Left enters its first child.
    app.press_key("left").unwrap();
    app.wait_for("id:file-row:main").unwrap();
    app.press_key("left").unwrap();
    app.wait_for("text:picked:main").unwrap();
    // In RTL, Right moves to parent (logical Left) and second Right collapses it.
    app.press_key("right").unwrap();
    app.wait_for("text:picked:src").unwrap();
    app.press_key("right").unwrap();
    app.wait_for_gone("id:file-row:main", std::time::Duration::from_secs(2))
        .unwrap();
}

const SAMPLE_VTT: &str = "data:text/vtt,WEBVTT%0A%0A00:00.000%20--%3E%2000:04.000%0AFirst%20caption%0A%0A00:04.000%20--%3E%2000:10.000%0ASecond%20caption";

#[component]
fn VideoFeatures() -> impl IntoElement {
    components::media_viewer()
        .w(px(720.0))
        .h(px(480.0))
        .kind(components::MediaKind::Video)
        .name("demo.mp4")
        .src("demo.mp4")
        .duration(Some(60.0))
        .captions(vec![components::MediaCaptions {
            src: SAMPLE_VTT.into(),
            label: "English".into(),
            language: "en".into(),
        }])
}

#[test]
fn media_viewer_video_shows_captions_seek_preview_and_fullscreen() {
    let mut app = start_mac::<VideoFeatures>();
    app.wait_for("id:media-captions").unwrap();
    assert!(app.screen().shows("First caption"));
    // Seeking +5s advances to the second WebVTT cue.
    app.press("id:media-playback").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Second caption").unwrap();
    // Hovering the seek bar shows the floating SeekPreview bubble.
    app.hover("id:media-seek").unwrap();
    app.wait_for("id:media-bar-preview").unwrap();
    // Full screen button opens the FullScreen modal carrying captions; Escape exits it.
    app.press("role:button[Full screen]").unwrap();
    app.wait_for("id:media-fullscreen").unwrap();
    assert!(app.screen().shows("Second caption"));
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:media-fullscreen", std::time::Duration::from_secs(2))
        .unwrap();
}

#[component]
fn GalleryVideoFeatures() -> impl IntoElement {
    components::media_gallery()
        .w(px(752.0))
        .items(vec![components::MediaItem {
            kind: Some(components::MediaKind::Video),
            src: Some("demo.mp4".into()),
            alt: "Demo clip".into(),
            duration: Some(30.0),
            captions: vec![components::MediaCaptions {
                src: SAMPLE_VTT.into(),
                label: "English".into(),
                language: "en".into(),
            }],
            ..Default::default()
        }])
}

#[test]
fn media_gallery_video_shows_captions_and_fullscreen() {
    let mut app = start_mac::<GalleryVideoFeatures>();
    app.wait_for("id:media-captions").unwrap();
    assert!(app.screen().shows("First caption"));
    app.press("role:button[Full screen]").unwrap();
    app.wait_for("id:media-fullscreen").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:media-fullscreen", std::time::Duration::from_secs(2))
        .unwrap();
}

#[component]
fn ToolbarButtonSample() -> impl IntoElement {
    let count = signal(0u32);
    view()
        .p_4()
        .child(
            components::browser_toolbar().child(
                components::browser_toolbar_button()
                    .icon(Some(agentui::ui::IconName::ArrowLeft01))
                    .label("Back")
                    .on_press(move || count.update(|n| *n += 1)),
            ),
        )
        .child(text(move || format!("Pressed {}", count.get())))
}

#[test]
fn browser_toolbar_button_renders_icon_and_emits_press() {
    let mut app = start_mac::<ToolbarButtonSample>();
    app.wait_for("role:button[Back]").unwrap();
    app.press("role:button[Back]").unwrap();
    app.wait_for("Pressed 1").unwrap();
}

#[component]
fn ViewerPartsSample() -> impl IntoElement {
    let retries = signal(0u32);
    view()
        .p_4()
        .gap_3()
        .child(components::viewer_loading())
        .child(
            components::viewer_error()
                .error(Some(SharedString::from("Network offline")))
                .has_retry(true)
                .on_retry(move || retries.update(|n| *n += 1)),
        )
        .child(text(move || format!("Retries {}", retries.get())))
        .child(
            components::viewer_overlay_layout()
                .titlebar(true)
                .system_row(Some(components::ViewerOverlaySystemRow {
                    height: 52.0,
                    top: Some(8.0),
                    start: Some(24.0),
                    end: Some(40.0),
                }))
                .child(
                    components::viewer_edits_layout().docked(true).child(
                        components::viewer_frame()
                            .name("draft.png")
                            .status_bar(false)
                            .facts(vec!["PNG".into()])
                            .child(text("Inside layout")),
                    ),
                ),
        )
}

#[test]
fn viewer_loading_error_and_layout_contexts_work() {
    let mut app = start_mac::<ViewerPartsSample>();
    app.wait_for("Loading…").unwrap();
    app.wait_for("Could not load preview").unwrap();
    app.wait_for("Network offline").unwrap();
    app.wait_for("Inside layout").unwrap();
    app.press("role:button[Try again]").unwrap();
    app.wait_for("Retries 1").unwrap();
    let bar = app.screen().layout("id:viewer-toolbar").unwrap().unwrap();
    assert_eq!(bar.bounds.size.height.0, 52.0);
}

#[component]
fn ImageComparisonSample() -> impl IntoElement {
    let pos = signal(50.0f64);
    let sample = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='400' height='200'><rect width='400' height='200' fill='%23ccc'/></svg>";
    view()
        .w(px(400.0))
        .h(px(260.0))
        .child(
            components::image_comparison()
                .before(components::ComparedImage {
                    src: sample.into(),
                    alt: "Before picture".into(),
                })
                .after(components::ComparedImage {
                    src: sample.into(),
                    alt: "After picture".into(),
                })
                .default_position(50.0)
                .on_position_change(move |p: &f64| pos.set(*p)),
        )
        .child(text(move || format!("Pos {}", pos.get().round() as i32)))
}

#[test]
fn image_comparison_moves_divider_by_keys_and_reports_position() {
    let mut app = start_mac::<ImageComparisonSample>();
    app.wait_for("role:adjustable[Before and after]").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("Pos 55").unwrap();
    app.press_key("home").unwrap();
    app.wait_for("Pos 0").unwrap();
    app.press_key("end").unwrap();
    app.wait_for("Pos 100").unwrap();
}

#[component]
fn ImageEditorSample() -> impl IntoElement {
    let sample = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='800' height='450'><rect width='800' height='450' fill='%23aaa'/></svg>";
    view().w(px(640.0)).h(px(420.0)).child(
        components::image_editor()
            .src(sample)
            .alt("Draft image")
            .width(Some(800.0))
            .height(Some(450.0))
            .has_mark(true),
    )
}

#[test]
fn image_editor_zooms_and_mark_images_module_renders_pngs() {
    let mut app = start_mac::<ImageEditorSample>();
    app.wait_for("role:button[Actual size]").unwrap();
    app.press("role:button[Actual size]").unwrap();
    app.wait_for("100%").unwrap();
    app.press("role:button[Zoom in]").unwrap();
    app.wait_for("125%").unwrap();

    // Exercise the JS module entrypoint (`ImageEditor::mark_images`) directly.
    let svg = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='40' height='20'><rect width='40' height='20' fill='white'/></svg>";
    let res = components::ImageEditor::mark_images(
        svg.into(),
        vec![components::ImageMark::rect(4.0, 4.0, 10.0, 10.0)],
        Some(components::JsMarkImagesOptions {
            edge: Some(40),
            tint: Some(0.5),
            color: Some("red".into()),
        }),
    )
    .expect("mark_images succeeds on valid SVG data URI");
    assert_eq!((res.width, res.height), (40, 20));
    assert!(res.annotated.starts_with("data:image/png;base64,"));
    assert!(res.mask.starts_with("data:image/png;base64,"));
}

#[component]
fn PdfAppContentFindSample() -> impl IntoElement {
    view()
        .w(px(760.0))
        .h(px(500.0))
        .child(components::pdf_viewer().name("manual.pdf").pages(Some(vec![
            components::PdfPage {
                content: Some(agentui::node::Content::from(agentui::node::Node::new(
                    || view().p_4().child(text("Introduction to acme")),
                ))),
                width: 400.0,
                height: 300.0,
                ..Default::default()
            },
            components::PdfPage {
                content: Some(agentui::node::Content::from(agentui::node::Node::new(
                    || view().p_4().child(text("Detailed needle section")),
                ))),
                width: 400.0,
                height: 300.0,
                ..Default::default()
            },
        ])))
}

#[test]
fn pdf_viewer_finds_text_in_app_page_content_views() {
    let mut app = start_mac::<PdfAppContentFindSample>();
    app.wait_for("Introduction to acme").unwrap();
    app.press("role:button[Find]").unwrap();
    app.wait_for("id:pdf-find").unwrap();
    app.type_text("id:pdf-find", "needle").unwrap();
    app.wait_for("1 of 1").unwrap();
    app.wait_for("id:pdf-page-matches:1").unwrap();
}

const SECOND_VTT: &str =
    "data:text/vtt;charset=utf-8,WEBVTT%0A%0A00:00.000%20--%3E%2000:10.000%0APrimer%20subtitulo%0A";

#[component]
fn MultiTrackCaptionsSample() -> impl IntoElement {
    view().w(px(640.0)).h(px(420.0)).child(
        components::media_viewer()
            .kind(components::MediaKind::Video)
            .name("demo.mp4")
            .src("asset:/demo.mp4")
            .duration(Some(30.0))
            .captions(vec![
                components::MediaCaptions {
                    src: SAMPLE_VTT.into(),
                    label: "English".into(),
                    language: "en".into(),
                },
                components::MediaCaptions {
                    src: SECOND_VTT.into(),
                    label: "Español".into(),
                    language: "es".into(),
                },
            ]),
    )
}

#[test]
fn media_captions_picker_switches_tracks_and_turns_off() {
    let mut app = start_mac::<MultiTrackCaptionsSample>();
    app.wait_for("First caption").unwrap();
    app.press("id:media-captions-button").unwrap();
    app.wait_for("role:menuitemradio[Español]").unwrap();
    app.press("role:menuitemradio[Español]").unwrap();
    app.wait_for("Primer subtitulo").unwrap();
    app.press("id:media-captions-button").unwrap();
    app.press("role:menuitemradio[Off]").unwrap();
    app.wait_for_gone("id:media-captions", std::time::Duration::from_secs(2))
        .unwrap();
}

#[component]
fn ShimmerSample() -> impl IntoElement {
    let active = signal(true);
    view()
        .p_4()
        .child(agentui::shimmer::shimmer(
            move || active.get(),
            14.0,
            text("Thinking…"),
        ))
        .child(
            ui::button()
                .on_press(move || active.update(|v| *v = !*v))
                .child(text(move || if active.get() { "Pause" } else { "Resume" })),
        )
}

#[test]
fn shimmer_renders_content_and_toggles_active_state() {
    let mut app = start_mac::<ShimmerSample>();
    app.wait_for("Thinking…").unwrap();
    app.press("role:button[Pause]").unwrap();
    app.wait_for("role:button[Resume]").unwrap();
    assert!(app.screen().shows("Thinking…"));
}

#[component]
fn LongColumnFilesSample() -> impl IntoElement {
    let selected = signal(None::<SharedString>);
    let files: Vec<agentui::viewers::ViewerFile> = (0..500)
        .map(|i| agentui::viewers::ViewerFile {
            id: format!("folder-{i}").into(),
            name: format!("folder-{i:03}").into(),
            directory: true,
            children: Some(Vec::new()),
            ..Default::default()
        })
        .collect();
    view()
        .w(px(800.0))
        .h(px(600.0))
        .child(
            components::files_viewer()
                .name("acme")
                .files(Some(files.into()))
                .default_view(agentui::viewers::files::FilesView::Columns)
                .folder_action(agentui::viewers::files::FolderAction::Open)
                .selected(move || selected.get())
                .on_select(move |file: &agentui::viewers::ViewerFile| {
                    selected.set(Some(file.id.clone()));
                }),
        )
        .child(text(move || selected.get().unwrap_or_default()).test_id("picked"))
}

#[test]
fn files_viewer_long_column_end_and_home_settle_synchronously() {
    let mut app = start_mac::<LongColumnFilesSample>();
    app.wait_for("id:file-column:folder-0").unwrap();
    app.press("id:file-column:folder-0").unwrap();
    app.wait_for("id:picked").unwrap();
    for _ in 0..3 {
        app.press_key("end").unwrap();
        assert_eq!(
            app.screen()
                .accessibility(Some("id:picked"))
                .unwrap()
                .unwrap()
                .name,
            "folder-499"
        );
        app.press_key("home").unwrap();
        assert_eq!(
            app.screen()
                .accessibility(Some("id:picked"))
                .unwrap()
                .unwrap()
                .name,
            "folder-0"
        );
    }
}

fn start_rtl<C: Component<Props = ()>>() -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::element::Os::MacOs;
    config.environment.rtl = true;
    config.viewport = Size::new(px(800.0), px(600.0));
    Headless::start(config).expect("the engine starts")
}

/// agentui's corners are by the reading direction: right to left, its end
/// is the left; Shift and ← go to its end side, so past it, it tucks there.
#[test]
fn a_picture_in_picture_takes_its_corners_by_the_reading_direction() {
    let mut app = start_rtl::<Pip>();
    app.wait_for("id:picture-in-picture").unwrap();
    let s = app.screen();
    let place = s
        .layout("id:picture-in-picture-place")
        .unwrap()
        .unwrap()
        .bounds;
    let pip = s.layout("id:picture-in-picture").unwrap().unwrap().bounds;
    // Bottom end: the bottom left, 16 in.
    assert!(
        (pip.origin.x.0 - place.origin.x.0 - 16.0).abs() < 1.0,
        "{pip:?} in {place:?}"
    );
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    // → goes to the start side: the right.
    app.press_key("shift+right").unwrap();
    app.wait_for("text:Corner BottomStart").unwrap();
    app.press_key("shift+left").unwrap();
    app.wait_for("text:Corner BottomEnd").unwrap();
    app.press_key("shift+left").unwrap();
    app.wait_for("text:Tucked true").unwrap();
}

/// A terminal's long line: the output scrolls sideways (agentui's
/// `pre` with overflow-auto), as wide as the line.
#[component]
fn LongTerminal() -> impl IntoElement {
    let long = format!("{}end-of-line\nshort\n", "0123456789 ".repeat(40));
    view()
        .w(px(480.0))
        .h(px(320.0))
        .child(
            components::terminal_viewer().sessions(vec![components::TerminalSession {
                id: "long".into(),
                title: "Long".into(),
                output: long.into(),
                running: Some(false),
                status: None,
            }]),
        )
}

#[test]
fn a_terminals_long_lines_scroll_sideways() {
    let mut app = start_mac::<LongTerminal>();
    app.wait_for("id:terminal-output-scroll").unwrap();
    let s = app.screen();
    let scroller = s
        .layout("id:terminal-output-scroll")
        .unwrap()
        .unwrap()
        .bounds;
    let content = s
        .layout("id:terminal-output-content")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        content.size.width.0 > scroller.size.width.0 + 100.0,
        "{content:?} in {scroller:?}"
    );
    // As tall as the output's room: the lines scroll down within it.
    assert!((content.size.height.0 - scroller.size.height.0).abs() < 1.0);
}

/// Terminal output, made up: a long first line, then 59 build lines with a
/// colored word each.
fn build_log() -> SharedString {
    let mut output = format!("{}end-of-line\n", "0123456789 ".repeat(40));
    for i in 1..60 {
        output.push_str(&format!("\u{1b}[32mrow\u{1b}[0m {i} of the build log\n"));
    }
    output.into()
}

/// A terminal's output on its own: the only stop of the keyboard's.
#[component]
fn TallOutput() -> impl IntoElement {
    view().w(px(480.0)).h(px(320.0)).child(
        components::terminal_output()
            .output(build_log())
            .label("Output")
            .jump_to_end("Jump to end"),
    )
}

fn left_of(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .x
        .0
}

fn top_of(app: &Headless, selector: &str) -> Option<f32> {
    app.screen()
        .layout(selector)
        .unwrap()
        .map(|l| l.bounds.origin.y.0)
}

/// agentui's focused `pre`: → and ← scroll it sideways and back; Home, Page
/// Down and End down its lines. Its text is selectable.
#[test]
fn a_terminals_output_scrolls_by_its_keys() {
    let mut app = start_mac::<TallOutput>();
    app.wait_for("id:terminal-output-scroll").unwrap();
    // It opens at its end.
    app.wait_for("text:row 59 of the build log").unwrap();
    assert!(
        app.screen()
            .in_selectable_view("id:terminal-output-content")
            .unwrap()
    );
    let start = left_of(&app, "id:terminal-output-content");
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    let moved = left_of(&app, "id:terminal-output-content");
    assert!((moved - (start - 40.0)).abs() < 1.0, "{start} to {moved}");
    app.press_key("left").unwrap();
    let back = left_of(&app, "id:terminal-output-content");
    assert!((back - start).abs() < 1.0, "{start} back to {back}");
    // Home: the first lines.
    app.press_key("home").unwrap();
    app.wait_for("text:row 1 of the build log").unwrap();
    let first = top_of(&app, "text:row 1 of the build log").unwrap();
    assert!(top_of(&app, "text:row 59 of the build log").is_none());
    // Page Down: a page (its height less a line) further.
    app.press_key("pagedown").unwrap();
    let paged = top_of(&app, "text:row 1 of the build log");
    assert!(
        paged.is_none_or(|y| y < first - 200.0),
        "{first} to {paged:?}"
    );
    app.wait_for("text:row 16 of the build log").unwrap();
    // End: the last line again.
    app.press_key("end").unwrap();
    app.wait_for("text:row 59 of the build log").unwrap();
    assert!(top_of(&app, "text:row 1 of the build log").is_none());
}

/// The output in a view that hears its selection (the selection's area is
/// the outermost selectable view: nsh-testing 0.8.1 `screen.rs:2317-2335`).
#[component]
fn SelectedOutput() -> impl IntoElement {
    let said = signal(SharedString::from("none"));
    view()
        .size_full()
        .child(text(move || format!("Selected [{}]", said.get())))
        .child(
            view()
                .w(px(480.0))
                .h(px(320.0))
                .selectable(true)
                .on_text_selection_change(move |e: &nsh_core::element::TextSelectionEvent| {
                    said.set(e.text.replace('\n', "|").into());
                })
                .child(
                    components::terminal_output()
                        .output(build_log())
                        .label("Output")
                        .jump_to_end("Jump to end"),
                ),
        )
}

/// A drag across the output's lines, scrolled sideways, selects their
/// text as it reads: the ANSI codes are not in it.
#[test]
fn a_terminals_lines_select_as_plain_text_after_a_sideways_scroll() {
    let mut app = start_mac::<SelectedOutput>();
    app.wait_for("text:row 59 of the build log").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.drag(
        "text:row 56 of the build log",
        point(px(0.0), px(40.0)),
        Default::default(),
    )
    .unwrap();
    app.wait_for("text:/^Selected \\[.+\\|row 57 of the build log\\|.+\\]$/")
        .unwrap();
    let said = app
        .screen()
        .texts()
        .into_iter()
        .find(|t| t.starts_with("Selected ["))
        .unwrap();
    assert!(!said.contains('\u{1b}') && !said.contains("[32m"), "{said}");
}

/// A line of combining marks, emoji with a skin tone and a tab: the output
/// is as wide as the line draws (agentui's `pre`), not as its characters
/// count.
#[component]
fn MarkedOutput() -> impl IntoElement {
    let line = format!(
        "{}{}\tend-mark\nshort\n",
        "e\u{301}".repeat(60),
        "\u{1f44d}\u{1f3fd}".repeat(20)
    );
    view().w(px(480.0)).h(px(320.0)).child(
        components::terminal_output()
            .output(SharedString::from(line))
            .label("Output")
            .jump_to_end("Jump to end"),
    )
}

#[test]
fn a_terminals_output_is_as_wide_as_its_widest_line_draws() {
    let mut app = start_mac::<MarkedOutput>();
    app.wait_for("id:terminal-output-content").unwrap();
    let s = app.screen();
    let content = s
        .layout("id:terminal-output-content")
        .unwrap()
        .unwrap()
        .bounds;
    let line = s.layout("text:/end-mark$/").unwrap().unwrap().bounds;
    // The line, agentui's px-3 on both sides and the cursor's room.
    assert!(
        (content.size.width.0 - (line.size.width.0 + 32.0)).abs() < 1.0,
        "{content:?} for {line:?}"
    );
}

/// A grid of 60 items 140 wide. The caller writes down each key it hears
/// with the focus the grid had then, and how far down the grid is. With
/// `buttons`, each item holds a button.
fn heard_grid(buttons: bool) -> impl IntoElement {
    let focus = signal(SharedString::from("none"));
    let heard = signal(String::from("none"));
    let top = signal(0.0f64);
    let button = signal(SharedString::from("none"));
    view()
        .size_full()
        .child(text(move || format!("Focus {}", focus.get())))
        .child(text(move || format!("Button {}", button.get())))
        .child(text(move || format!("Heard {}", heard.get())))
        .child(text(move || {
            format!("Down {}", if top.get() > 0.0 { "yes" } else { "no" })
        }))
        .child(
            components::virtual_grid()
                .keys(
                    (0..60)
                        .map(|i| SharedString::from(i.to_string()))
                        .collect::<Vec<_>>(),
                )
                .min_item_width(140.0)
                .on_focus_key(move |k: &SharedString| focus.set(k.clone()))
                .on_key_down(move |k: &components::VirtualGridKey| {
                    // The focus as the key comes, before the grid moves it.
                    heard.set(format!(
                        "{} at {} shift {}",
                        k.key,
                        focus.get_untracked(),
                        k.shift_key
                    ));
                })
                .on_scroll(move |t: &f64| top.set(*t))
                .render_item(move |c: &components::VirtualGridCell| {
                    let key = c.key.clone();
                    view()
                        .h(px(64.0))
                        .child(text(format!("Item {}", c.key)))
                        .when(buttons, |v| {
                            v.child(
                                view()
                                    .test_id(&format!("open-{}", c.key))
                                    .on_press(|| {})
                                    .on_focus(move || button.set(key.clone()))
                                    .child(text("Open")),
                            )
                        })
                }),
        )
}

/// A grid right to left: ← goes on, → back; it says how far down it is.
#[component]
fn RtlGrid() -> impl IntoElement {
    heard_grid(false)
}

/// A grid whose items each hold a button.
#[component]
fn ButtonGrid() -> impl IntoElement {
    heard_grid(true)
}

/// On macOS, where a focused cell's arrows are keymap bindings.
#[test]
fn a_grid_takes_its_arrows_by_the_reading_direction_and_says_its_scroll() {
    let mut app = start_rtl::<RtlGrid>();
    app.wait_for("Item 0").unwrap();
    app.press_key("tab").unwrap();
    app.wait_for("text:Focus 0").unwrap();
    // The caller hears the key before the grid moves on.
    app.press_key("left").unwrap();
    app.wait_for("text:Focus 1").unwrap();
    app.wait_for("text:Heard ArrowLeft at 0 shift false")
        .unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Focus 0").unwrap();
    app.wait_for("text:Heard ArrowRight at 1 shift false")
        .unwrap();
    // End: the last item, scrolled down to it.
    app.press_key("end").unwrap();
    app.wait_for("text:Focus 59").unwrap();
    app.wait_for("text:Heard End at 0 shift false").unwrap();
    app.wait_for("text:Down yes").unwrap();
}

/// The raw keys: a modifier held is heard and moves nothing, and a button
/// in a cell moves the focus from its cell (agentui finds the cell around
/// the key's target). The headless platform sends raw keys on Linux only
/// (nsh-testing-0.8.1 src/headless/keyboard.rs:368-374); macOS sends them
/// (nsh-platform-macos-0.8.1 src/keyboard.rs:14-22).
#[test]
fn a_grid_hears_modified_keys_and_moves_from_a_button_in_a_cell() {
    let root = nsh_testing::windowed_root::<ButtonGrid>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = Idiom::Desktop;
    config.environment.os = nsh_core::element::Os::Linux;
    config.viewport = Size::new(px(800.0), px(600.0));
    let mut app = Headless::start(config).expect("the engine starts");
    app.wait_for("Item 0").unwrap();
    app.press_key("tab").unwrap();
    app.wait_for("text:Focus 0").unwrap();
    app.press_key("shift+left").unwrap();
    app.wait_for("text:Heard ArrowLeft at 0 shift true")
        .unwrap();
    assert!(app.screen().shows("Focus 0"));
    // The cell's button: the arrows go on from its cell.
    app.press_key("tab").unwrap();
    app.wait_for("text:Button 0").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("text:Focus 1").unwrap();
    app.wait_for("text:Heard ArrowRight at 0 shift false")
        .unwrap();
}

/// agentui's TableViewer filter takes the focus as it opens (autoFocus).
#[test]
fn a_tables_filter_takes_the_focus_and_escape_closes_it() {
    let mut app = start_mac::<Plans>();
    app.wait_for("1,284 rows · 4 columns · CSV").unwrap();
    app.press("role:button[Filter rows]").unwrap();
    app.wait_for("id:table-filter").unwrap();
    for key in ["a", "p", "a", "c"] {
        app.press_key(key).unwrap();
    }
    app.wait_for_gone("3,881", std::time::Duration::from_secs(2))
        .unwrap();
    assert!(app.screen().shows("702"));
    app.press_key("escape").unwrap();
    app.wait_for("3,881").unwrap();
    assert_eq!(app.screen().count("id:table-filter").unwrap(), 0);
}

#[test]
fn browser_pointer_reorders_splits_resizes_and_merges() {
    let mut app = start_mac::<FullBrowserHarness>();
    let notes = "role:tab[Notes]";
    let web = "role:tab[example.com]";
    let handle = "role:adjustable[Pane width]";
    app.wait_for(notes).unwrap();
    let drag_to = |app: &mut Headless, tab: &str, x: f32, dy: f32| {
        let b = app.screen().layout(tab).unwrap().unwrap().bounds;
        app.drag(
            tab,
            point(px(x - b.origin.x.0 - b.size.width.0 / 2.0), px(dy)),
            Default::default(),
        )
        .unwrap();
    };
    let before = left_of(&app, notes) + 2.0;
    drag_to(&mut app, web, before, 0.0);
    assert!(left_of(&app, web) < left_of(&app, notes));
    drag_to(&mut app, web, 740.0, 100.0);
    app.wait_for(handle).unwrap();
    let start = left_of(&app, handle);
    app.drag(handle, point(px(-60.0), px(0.0)), Default::default())
        .unwrap();
    assert!((left_of(&app, handle) - start + 60.0).abs() < 1.0);
    app.press(handle).unwrap();
    app.press_key("right").unwrap();
    assert!(left_of(&app, handle) > start);
    let before = left_of(&app, web) + 2.0;
    drag_to(&mut app, notes, before, 0.0);
    assert_eq!(app.screen().count("role:tablist").unwrap(), 1);
    assert!(left_of(&app, notes) < left_of(&app, web));
}

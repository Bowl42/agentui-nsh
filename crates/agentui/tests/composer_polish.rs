//! Comprehensive Rust headless coverage for agentui's Composer and its
//! companion parts: shelves, ComposerMessage/ComposerChip, ComposerTalkOverlay,
//! ComposerTakeover, popups anchoring, custom word counting, suggestion queries,
//! nested/async/executable suggestions, custom renderers, link cards + images,
//! quotes, Chip-variant & inline attachments, sheet row/content interleaving,
//! measured toolbar folding, completion Escape + Sparkles mark, secrets,
//! expanded Markdown preview & source styling, voice levels/shortcut/Always/
//! live/inputs/maxDuration/dictationSpaces, disabled/stopping/sent-editing/
//! paste-report/drops/dark mode, and ComposerMethods.

use std::rc::Rc;
use std::time::Duration;

use agentui::components::{
    self, ComposerAttachment, ComposerAttachmentsVariant, ComposerChipVariant, ComposerEditing,
    ComposerLink, ComposerMention, ComposerPart, ComposerPlacement, ComposerPopups, ComposerQuote,
    ComposerSecret, ComposerStatus, ComposerSuggestion, ComposerSuggestionStatus,
    ComposerSuggestionTitle, ComposerTalkOverlayLabels, ComposerTalkTarget, ComposerToolItem,
    ComposerUpload, ComposerValue, ComposerVoiceInput, ComposerVoiceSubmit,
    composer_dictation_spaces, composer_markdown, composer_text,
};
use nsh_core::element::{ComponentBuilder, Idiom};
use nsh_core::platform::{ColorScheme, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    start_with::<C>(Idiom::Desktop, Os::MacOs, ColorScheme::Light, 760.0, 720.0)
}

fn start_with<C: Component<Props = ()>>(
    idiom: Idiom,
    os: Os,
    scheme: ColorScheme,
    width: f32,
    height: f32,
) -> Headless {
    let root = nsh_testing::windowed_root::<C>().tokens(agentui::theme::snapshot_tokens());
    let mut config = EngineConfig::new(root);
    config.environment.idiom = idiom;
    config.environment.os = os;
    config.environment.color_scheme = scheme;
    config.viewport = Size::new(px(width), px(height));
    Headless::start(config).expect("the engine starts")
}

// 1. ComposerShelf, ComposerShelfBar, ComposerShelfTab
#[component]
fn ShelvesDemo() -> impl IntoElement {
    let count = signal(3.0f64);
    let pressed = signal(0u32);
    let dismissed = signal(false);
    view()
        .p_4()
        .gap_4()
        .child(
            nsh_base::button()
                .test_id("stash")
                .child("Stash a draft")
                .on_press(move || count.update(|n| *n += 1.0)),
        )
        .child(
            components::composer()
                .one_line(Some(false))
                .shelves(
                    view()
                        .gap_0()
                        .child(
                            components::composer_shelf_tab()
                                .text(Some("Stash".into()))
                                .count(move || Some(count.get()))
                                .on_press(move || pressed.update(|n| *n += 1)),
                        )
                        .child(
                            components::composer_shelf()
                                .test_id(Some("upper".into()))
                                .last(false)
                                .child(
                                    components::composer_shelf_bar()
                                        .icon(view().test_id("shelf-icon").w_4().h_4())
                                        .text(Some("Working in a sandbox".into()))
                                        .detail(Some("Local container".into())),
                                ),
                        )
                        .child(when(
                            move || !dismissed.get(),
                            move || {
                                components::composer_shelf()
                                    .test_id(Some("lower".into()))
                                    .first(false)
                                    .child(
                                        components::composer_shelf_bar()
                                            .text(Some("Full access kept".into()))
                                            .actions(
                                                nsh_base::button()
                                                    .test_id("dismiss")
                                                    .child("Dismiss")
                                                    .on_press(move || dismissed.set(true)),
                                            ),
                                    )
                            },
                        )),
                )
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Tab presses: {}", pressed.get())))
}

#[test]
fn shelves_stack_shoulder_tab_pulses_and_leading_line_aligns() {
    let mut app = start::<ShelvesDemo>();
    app.wait_for("id:upper").unwrap();
    app.wait_for("id:lower").unwrap();
    app.wait_for("Working in a sandbox").unwrap();
    app.wait_for("Local container").unwrap();
    let upper = app.screen().layout("id:upper").unwrap().unwrap().bounds;
    let lower = app.screen().layout("id:lower").unwrap().unwrap().bounds;
    let frame = app
        .screen()
        .layout("id:composer:frame")
        .unwrap()
        .unwrap()
        .bounds;
    let tab = app
        .screen()
        .layout("id:composer:shelf-tab")
        .unwrap()
        .unwrap()
        .bounds;
    let icon = app
        .screen()
        .layout("id:shelf-icon")
        .unwrap()
        .unwrap()
        .bounds;
    // Joined without a gap, inset 8pt from frame, icon aligned to 16pt leading line.
    assert!((upper.origin.y.0 + upper.size.height.0 - lower.origin.y.0).abs() < 1.0);
    assert!(upper.size.width.0 < frame.size.width.0);
    assert!(tab.size.width.0 < frame.size.width.0);
    assert!((icon.origin.x.0 - frame.origin.x.0 - 16.0).abs() <= 1.0);
    // Count pulse on increment, clears after 150ms.
    assert!(!app.screen().matches("id:composer:shelf-tab:pulse").unwrap());
    app.press("id:stash").unwrap();
    app.wait_for("role:button[Stash 4]").unwrap();
    assert!(app.screen().matches("id:composer:shelf-tab:pulse").unwrap());
    app.wait_for_gone("id:composer:shelf-tab:pulse", Duration::from_secs(2))
        .unwrap();
    app.press("role:button[Stash 4]").unwrap();
    app.wait_for("Tab presses: 1").unwrap();
    app.press("id:dismiss").unwrap();
    app.wait_for_gone("id:lower", Duration::from_secs(1))
        .unwrap();
}

// 2. ComposerChip & ComposerMessage (inline chips + LongText folding)
#[component]
fn MessageAndChipDemo() -> impl IntoElement {
    let opened = signal(String::new());
    let link_opened = signal(String::new());
    let long_run = format!("Why does this fail? {}", "YWJjZGVm".repeat(32768));
    let sent_parts = vec![
        ComposerPart::text("Check "),
        ComposerPart::attachment(ComposerAttachment {
            id: "spec".into(),
            name: "spec.pdf".into(),
            ..Default::default()
        }),
        ComposerPart::text(" and "),
        ComposerPart::mention(ComposerMention {
            id: "sam".into(),
            label: "sam".into(),
            trigger: "@".into(),
        }),
        ComposerPart::text(" per "),
        ComposerPart {
            link: Some(ComposerLink {
                url: "https://example.com/guide".into(),
                title: Some("Build guide".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        ComposerPart::text("."),
    ];
    view()
        .p_4()
        .gap_3()
        .child(
            components::composer_chip()
                .test_id(Some("chip-upload".into()))
                .variant(ComposerChipVariant::Raised)
                .value(ComposerPart::attachment(ComposerAttachment {
                    id: "u1".into(),
                    name: "bundle.tar".into(),
                    upload: Some(ComposerUpload {
                        progress: Some(0.5),
                        ..Default::default()
                    }),
                    ..Default::default()
                })),
        )
        .child(
            components::composer_chip()
                .test_id(Some("chip-link".into()))
                .resolving(true)
                .value(ComposerPart {
                    link: Some(ComposerLink {
                        url: "https://example.com/acme".into(),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
        )
        .child(
            components::composer_message()
                .test_id(Some("sent-msg".into()))
                .value(sent_parts)
                .opens(true)
                .opens_links(true)
                .on_open(move |part: &ComposerPart| {
                    if let Some(a) = &part.attachment {
                        opened.set(a.id.to_string());
                    } else if let Some(m) = &part.mention {
                        opened.set(format!("mention:{}", m.id));
                    }
                })
                .on_open_link(move |link: &ComposerLink| {
                    link_opened.set(link.url.to_string());
                }),
        )
        .child(
            view().w(px(384.0)).child(
                components::composer_message()
                    .test_id(Some("sent-long".into()))
                    .value(vec![ComposerPart::text(long_run)]),
            ),
        )
        .child(text(move || format!("Opened: {}", opened.get())))
        .child(text(move || format!("Link: {}", link_opened.get())))
}

#[test]
fn composer_chip_and_composer_message_render_inline_chips_and_fold_long_runs() {
    let mut app = start::<MessageAndChipDemo>();
    app.wait_for("id:chip-upload").unwrap();
    app.wait_for("bundle.tar").unwrap();
    app.wait_for("50%").unwrap();
    app.wait_for("example.com/acme").unwrap();
    app.wait_for("role:button[spec.pdf]").unwrap();
    assert_eq!(
        app.screen()
            .layout("id:sent-chip:spec")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .height
            .0,
        24.0
    );
    app.press("role:button[spec.pdf]").unwrap();
    app.wait_for("Opened: spec").unwrap();
    app.press("role:button[@sam]").unwrap();
    app.wait_for("Opened: mention:sam").unwrap();
    app.press("role:link[Build guide]").unwrap();
    app.wait_for("Link: https://example.com/guide").unwrap();
    // Long run is folded by LongText with bounded height.
    app.wait_for("role:button[Show 261,632 more characters]")
        .unwrap();
    let long_box = app.screen().layout("id:sent-long").unwrap().unwrap().bounds;
    assert!(long_box.size.height.0 < 600.0);
}

// 3. ComposerTalkOverlay standalone component
#[component]
fn TalkOverlayDemo() -> impl IntoElement {
    let target = signal(ComposerTalkTarget::Send);
    let measured = signal(0u32);
    view()
        .flex_1()
        .child(
            nsh_base::button()
                .test_id("pick-cancel")
                .child("Cancel mode")
                .on_press(move || target.set(ComposerTalkTarget::Cancel)),
        )
        .child(
            components::composer_talk_overlay()
                .top(640.0)
                .center(Some(500.0))
                .target(target)
                .starting(false)
                .seconds(6.0)
                .countdown(Some("4s left".into()))
                .levels(Some(vec![0.1, 0.5, 0.9, 0.4]))
                .words("Review the acme build.")
                .labels(ComposerTalkOverlayLabels::default())
                .on_measure(move |_: &components::ComposerTalkMeasure| {
                    measured.update(|n| *n += 1)
                }),
        )
        .child(text(move || format!("Measured: {}", measured.get())))
}

#[test]
fn composer_talk_overlay_renders_arc_targets_and_rolling_levels() {
    let mut app =
        start_with::<TalkOverlayDemo>(Idiom::Desktop, Os::MacOs, ColorScheme::Light, 900.0, 760.0);
    app.wait_for("id:hold:overlay").unwrap();
    app.wait_for("0:06").unwrap();
    app.wait_for("4s left").unwrap();
    app.wait_for("Release to send").unwrap();
    app.wait_for("Review the acme build.").unwrap();
    let arc = app.screen().layout("id:hold:arc").unwrap().unwrap().bounds;
    let cancel = app
        .screen()
        .layout("id:hold:cancel")
        .unwrap()
        .unwrap()
        .bounds;
    let edit = app.screen().layout("id:hold:edit").unwrap().unwrap().bounds;
    let shape = app
        .screen()
        .layout("id:hold:shape")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(arc.origin.y.0 + arc.size.height.0, 760.0);
    assert_eq!((shape.origin.x.0 + shape.size.width.0 / 2.0).round(), 500.0);
    assert_eq!(cancel.size.height.0, 48.0);
    assert_eq!(edit.origin.y.0, cancel.origin.y.0);
    assert!(edit.origin.x.0 > cancel.origin.x.0 + cancel.size.width.0);
}

// 4. ComposerTakeover (reveal, set aside, resume, stop, hold-while-typing)
#[component]
fn TakeoverDemo() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Keep this draft")]);
    let has_request = signal(false);
    let aside = signal(false);
    let stopped = signal(0u32);
    let revealed = signal(0u32);
    let req_node = agentui::node::shown(
        move || has_request.get(),
        move || {
            nsh_base::button()
                .test_id("allow")
                .child("Allow once")
                .on_press(move || has_request.set(false))
        },
    );
    view()
        .p_4()
        .gap_3()
        .child(
            nsh_base::button()
                .test_id("ask")
                .child("Ask")
                .on_press(move || has_request.set(true)),
        )
        .child(
            components::composer_takeover()
                .slot_nodes(move || agentui::node::Nodes::of([("request", req_node.get())]))
                .status(Some("Needs your approval".into()))
                .stoppable(true)
                .aside(aside)
                .can_set_aside(true)
                .hold_while_typing(200.0)
                .on_aside_change(move |a: &bool| aside.set(*a))
                .on_stop(move || stopped.update(|n| *n += 1))
                .on_reveal(move || revealed.update(|n| *n += 1))
                .child(
                    components::composer()
                        .value(move || Some(value.get()))
                        .on_value_change(move |e: &components::ComposerEvent| {
                            if let components::ComposerEvent::ValueChange(v, _) = e {
                                value.set(v.clone());
                            }
                        })
                        .child(components::composer_editor())
                        .child(components::composer_toolbar().child(components::composer_submit())),
                ),
        )
        .child(text(move || {
            format!("Draft: {}", composer_text(&value.get()))
        }))
        .child(text(move || format!("Stopped: {}", stopped.get())))
        .child(text(move || format!("Revealed: {}", revealed.get())))
}

#[test]
fn composer_takeover_reveals_sets_aside_and_returns_focus() {
    let mut app = start::<TakeoverDemo>();
    app.wait_for("Draft: Keep this draft").unwrap();
    app.press("id:ask").unwrap();
    app.wait_for("id:allow").unwrap();
    app.wait_for("Revealed: 1").unwrap();
    // Stop button in takeover bar fires Stop.
    app.press("role:button[Stop]").unwrap();
    app.wait_for("Stopped: 1").unwrap();
    // Chat instead sets the request aside and restores the composer.
    app.press("role:button[Chat instead]").unwrap();
    app.wait_for("role:button[Back to question]").unwrap();
    app.type_text("id:composer:editor", " and more").unwrap();
    app.wait_for("Draft: Keep this draft and more").unwrap();
    // Resume & resolve returns focus to the editor.
    app.press("role:button[Back to question]").unwrap();
    app.wait_for("id:allow").unwrap();
    app.press("id:allow").unwrap();
    app.wait_for_gone("id:allow", Duration::from_secs(1))
        .unwrap();
    app.press_key("shift+1").unwrap();
    app.wait_for("Draft: Keep this draft and more!").unwrap();
}

// 5. popups: Trigger vs Composer
#[component]
fn PopupsModeDemo() -> impl IntoElement {
    let mode = signal(SharedString::from("agent"));
    let by_trigger = signal(false);
    view()
        .flex_1()
        .justify_end()
        .p_8()
        .child(
            nsh_base::button()
                .test_id("toggle-popups")
                .child("By trigger")
                .on_press(move || by_trigger.update(|b| *b = !*b)),
        )
        .child(
            components::composer()
                .one_line(Some(false))
                .popups(move || {
                    if by_trigger.get() {
                        ComposerPopups::Trigger
                    } else {
                        ComposerPopups::Composer
                    }
                })
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(
                            components::composer_select()
                                .value(move || Some(mode.get()))
                                .on_value_change(move |v: &SharedString| mode.set(v.clone()))
                                .child(
                                    components::composer_select_trigger()
                                        .test_id(Some("mode-btn".into()))
                                        .child(
                                            components::composer_select_value()
                                                .text(move || Some(mode.get())),
                                        ),
                                )
                                .child(
                                    components::composer_select_content().title("Mode").child(
                                        components::composer_select_list()
                                            .child(
                                                components::composer_select_item()
                                                    .value("agent")
                                                    .text(Some("Agent".into())),
                                            )
                                            .child(
                                                components::composer_select_item()
                                                    .value("plan")
                                                    .text(Some("Plan".into())),
                                            ),
                                    ),
                                ),
                        )
                        .child(components::composer_spacer())
                        .child(components::composer_submit()),
                ),
        )
}

#[test]
fn popups_trigger_anchors_to_trigger_and_composer_anchors_to_frame() {
    let mut app = start::<PopupsModeDemo>();
    app.wait_for("id:mode-btn").unwrap();
    // Default (Composer): popup sits 8pt above the composer frame.
    app.press("id:mode-btn").unwrap();
    app.wait_for("role:dialog[Mode]").unwrap();
    app.wait_until("above frame", Duration::from_secs(2), |s| {
        let (Ok(Some(p)), Ok(Some(f))) =
            (s.layout("role:dialog[Mode]"), s.layout("id:composer:frame"))
        else {
            return false;
        };
        (p.bounds.origin.y.0 + p.bounds.size.height.0 + 8.0 - f.bounds.origin.y.0).abs() <= 1.0
    })
    .unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("role:dialog[Mode]", Duration::from_secs(1))
        .unwrap();
    // Switch to Trigger: popup anchors closer to the trigger button (lower than frame top).
    app.press("id:toggle-popups").unwrap();
    app.press("id:mode-btn").unwrap();
    app.wait_for("role:dialog[Mode]").unwrap();
    app.wait_until("above trigger", Duration::from_secs(2), |s| {
        let (Ok(Some(p)), Ok(Some(t))) = (s.layout("role:dialog[Mode]"), s.layout("id:mode-btn"))
        else {
            return false;
        };
        p.bounds.origin.y.0 + p.bounds.size.height.0 <= t.bounds.origin.y.0 + 1.0
    })
    .unwrap();
}

// 6 & 7. count_words, word_count, expanded Markdown Preview (markdownOf + heading offset),
//        and expanded Markdown source styling
#[component]
fn ExpandedDemo() -> impl IntoElement {
    let body = vec![
        ComposerPart::text("## Release notes\n\n### Upgrade\n\nSee "),
        ComposerPart {
            link: Some(ComposerLink {
                url: "https://example.com/guide".into(),
                title: Some("Build guide".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        ComposerPart::text(" and "),
        ComposerPart::attachment(ComposerAttachment {
            id: "f1".into(),
            name: "spec.pdf".into(),
            ..Default::default()
        }),
        ComposerPart::text(
            "\n\n```sh\nnpm run build\n```\n\nLine 6\nLine 7\nLine 8\nLine 9\nLine 10",
        ),
    ];
    let value = signal(body);
    let use_override = signal(false);
    view()
        .p_4()
        .child(
            nsh_base::button()
                .test_id("use-word-override")
                .child("Override words")
                .on_press(move || use_override.set(true)),
        )
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .attachment_placement(ComposerPlacement::Inline)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .count_words(Some(agentui::func::Func(
                    Rc::new(|_t: SharedString| 42.0) as Rc<dyn Fn(SharedString) -> f64>
                )))
                .word_count(move || use_override.get().then_some(99.0))
                .preview_heading_offset(2.0)
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
}

#[test]
fn expanded_word_count_markdown_of_preview_and_source_styling() {
    // Unit-check composer_markdown (agentui markdownOf).
    let md = composer_markdown(&[
        ComposerPart::text("Read "),
        ComposerPart {
            link: Some(ComposerLink {
                url: "https://example.com/guide".into(),
                title: Some("Build guide".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        ComposerPart::text(" with "),
        ComposerPart::attachment(ComposerAttachment {
            id: "a".into(),
            name: "spec.pdf".into(),
            ..Default::default()
        }),
    ]);
    assert_eq!(
        md,
        "Read [Build guide](https://example.com/guide) with spec.pdf"
    );

    let mut app = start::<ExpandedDemo>();
    app.wait_for("label:Expand").unwrap();
    app.press("label:Expand").unwrap();
    app.wait_for("id:composer:expanded-header").unwrap();
    // Custom Rust count_words Func reports 42 words.
    app.wait_for("Draft · 42 words").unwrap();
    // word_count override takes precedence (for TSX callers).
    app.press("id:use-word-override").unwrap();
    app.wait_for("Draft · 99 words").unwrap();
    // Preview tab renders markdownOf (link title + file name) and heading_offset (+2 -> level 4).
    app.press("role:tab[Preview]").unwrap();
    app.wait_for("id:composer:preview").unwrap();
    app.wait_for("role:header[Release notes]").unwrap();
    let h = app
        .screen()
        .accessibility(Some("role:header[Release notes]"))
        .unwrap()
        .unwrap();
    assert_eq!(h.level, Some(4));
    let texts = app.screen().texts();
    assert!(texts.iter().any(|t| t.contains("Build guide")));
    assert!(texts.iter().any(|t| t.contains("spec.pdf")));
    assert!(!texts.iter().any(|t| t.contains("[Build guide]")));
    // Escape collapses from Preview back to normal editor.
    app.press_key("escape").unwrap();
    app.wait_for("label:Expand").unwrap();
}

// 8. Suggestions: SuggestionQueryChange, nested opens, executes, Loading/Failed, titles
#[component]
fn SuggestionsFullDemo() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let status = signal(ComposerSuggestionStatus::Ready);
    let query_log = signal(String::new());
    let path_log = signal(String::new());
    let exec_log = signal(String::new());
    let items = vec![
        ComposerSuggestion {
            id: "files".into(),
            label: "Files".into(),
            trigger: "@".into(),
            opens: Some(vec![
                ComposerSuggestion {
                    id: "app".into(),
                    label: "app.ts".into(),
                    trigger: "@".into(),
                    ..Default::default()
                },
                ComposerSuggestion {
                    id: "readme".into(),
                    label: "README.md".into(),
                    trigger: "@".into(),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        },
        ComposerSuggestion {
            id: "clear".into(),
            label: "clear".into(),
            trigger: "/".into(),
            executes: true,
            ..Default::default()
        },
    ];
    view()
        .flex_1()
        .justify_end()
        .p_4()
        .gap_2()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .suggestions(items)
                .suggestion_status(status)
                .suggestion_titles(vec![
                    ComposerSuggestionTitle {
                        trigger: "@".into(),
                        title: "Workspace".into(),
                    },
                    ComposerSuggestionTitle {
                        trigger: "/".into(),
                        title: "Commands".into(),
                    },
                ])
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_suggestion_query_change(move |q: &Option<SharedString>| {
                    query_log.set(match q {
                        Some(s) => format!("open:{s}"),
                        None => "closed".into(),
                    });
                })
                .on_suggestion_path_change(move |p: &Vec<SharedString>| {
                    path_log.set(p.iter().map(|s| s.as_ref()).collect::<Vec<_>>().join("/"));
                })
                .on_suggestion_execute(move |id: &SharedString| exec_log.set(id.to_string()))
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    nsh_base::button()
                        .test_id("set-loading")
                        .child("Loading")
                        .on_press(move || status.set(ComposerSuggestionStatus::Loading)),
                )
                .child(
                    nsh_base::button()
                        .test_id("set-failed")
                        .child("Failed")
                        .on_press(move || status.set(ComposerSuggestionStatus::Failed)),
                )
                .child(
                    nsh_base::button()
                        .test_id("set-ready")
                        .child("Ready")
                        .on_press(move || status.set(ComposerSuggestionStatus::Ready)),
                ),
        )
        .child(text(move || format!("Query: {}", query_log.get())))
        .child(text(move || format!("Path: {}", path_log.get())))
        .child(text(move || format!("Exec: {}", exec_log.get())))
}

#[test]
fn suggestions_nested_executes_async_status_titles_and_query_change() {
    let mut app = start::<SuggestionsFullDemo>();
    app.wait_for("id:composer:editor").unwrap();
    // Loading state
    app.press("id:set-loading").unwrap();
    app.type_text("id:composer:editor", "@").unwrap();
    app.wait_for("role:listbox[Workspace]").unwrap();
    app.wait_for("Loading…").unwrap();
    app.wait_for("Query: open:").unwrap();
    // Failed state
    app.press("id:set-failed").unwrap();
    app.wait_for("Search failed. Try again.").unwrap();
    // Ready + nested group navigation
    app.press("id:set-ready").unwrap();
    app.wait_for("role:option[Files]").unwrap();
    app.press("role:option[Files]").unwrap();
    app.wait_for("Path: files").unwrap();
    app.wait_for("role:option[app.ts]").unwrap();
    // Query updates as user types
    app.type_text("id:composer:editor", "app").unwrap();
    app.wait_for("Query: open:app").unwrap();
    // Choose mention closes list and emits None query
    app.press_key("enter").unwrap();
    app.wait_for("Query: closed").unwrap();
    // Executable command runs without inserting
    app.type_text("id:composer:editor", "/cl").unwrap();
    app.wait_for("role:listbox[Commands]").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("Exec: clear").unwrap();
}

// 9 & 10. render_mention, unconditional render_link_icon, ComposerLink.image,
//         OpenLink, Show as URL, Quote card + OpenQuote + id
#[component]
fn ChipsRenderersDemo() -> impl IntoElement {
    let value = signal(vec![
        ComposerPart::mention(ComposerMention {
            id: "sam".into(),
            label: "sam".into(),
            trigger: "@".into(),
        }),
        ComposerPart::text(" "),
        ComposerPart {
            link: Some(ComposerLink {
                url: "https://example.com/guide".into(),
                title: Some("Build guide".into()),
                description: Some("How to build acme.".into()),
                image: Some("data:image/png;base64,iVBORw0KGgo=".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        ComposerPart::text(" "),
        ComposerPart {
            quote: Some(ComposerQuote {
                id: Some("q-42".into()),
                text: "Line one.\nLine two.".into(),
                source: Some("Answer".into()),
            }),
            ..Default::default()
        },
    ]);
    let opened_link = signal(String::new());
    let opened_quote = signal(String::new());
    view()
        .flex_1()
        .justify_end()
        .p_6()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .opens_links(true)
                .opens_quotes(true)
                .render_mention(|m: &ComposerMention| {
                    text(format!("custom:{}", m.label)).test_id(&format!("custom-mention:{}", m.id))
                })
                .render_link_icon(|l: &ComposerLink| {
                    text("L").test_id(&format!("custom-link-icon:{}", l.url))
                })
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_open_link(move |l: &ComposerLink| opened_link.set(l.url.to_string()))
                .on_open_quote(move |q: &ComposerQuote| {
                    opened_quote.set(format!(
                        "{}:{}",
                        q.id.as_deref().unwrap_or(""),
                        q.source.as_deref().unwrap_or("")
                    ))
                })
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("OpenLink: {}", opened_link.get())))
        .child(text(move || format!("OpenQuote: {}", opened_quote.get())))
        .child(text(move || {
            format!("Draft: {}", composer_text(&value.get()))
        }))
}

#[test]
fn render_mention_link_icon_card_image_open_link_and_quote_card() {
    let mut app = start::<ChipsRenderersDemo>();
    // Custom mention renderer & unconditional render_link_icon (link has kind: None).
    app.wait_for("id:custom-mention:sam").unwrap();
    app.wait_for("text:custom:sam").unwrap();
    app.wait_for("id:custom-link-icon:https://example.com/guide")
        .unwrap();
    // Hover link chip: card shows top image, description, Open link & Show as URL.
    app.hover("id:editable-chip:https://example.com/guide")
        .unwrap();
    app.wait_for("How to build acme.").unwrap();
    app.wait_for("id:link-card:https://example.com/guide:image")
        .unwrap();
    app.press("role:link[Open]").unwrap();
    app.wait_for("OpenLink: https://example.com/guide").unwrap();
    app.press("Show as URL").unwrap();
    app.wait_for_gone(
        "id:editable-chip:https://example.com/guide",
        Duration::from_secs(1),
    )
    .unwrap();
    // Select quote chip by pressing it: card opens, Enter emits OpenQuote with id + source.
    app.press("id:editable-chip:Line one.\nLine two.").unwrap();
    app.wait_for("Answer").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("OpenQuote: q-42:Answer").unwrap();
    // Hovering opens the card again and Remove deletes the quote chip.
    app.hover("id:editable-chip:Line one.\nLine two.").unwrap();
    app.wait_for("role:button[Remove]").unwrap();
    app.press("role:button[Remove]").unwrap();
    app.wait_for_gone(
        "id:editable-chip:Line one.\nLine two.",
        Duration::from_secs(1),
    )
    .unwrap();
}

// 11. Attachments: Chip variant preview + progress bar + overflow; Inline file chip card
#[component]
fn AttachmentsChipAndInlineDemo() -> impl IntoElement {
    let value = signal(vec![
        ComposerPart::attachment(ComposerAttachment {
            id: "img".into(),
            name: "hero.png".into(),
            mime: Some("image/png".into()),
            preview: Some("data:image/png;base64,iVBORw0KGgo=".into()),
            upload: Some(ComposerUpload {
                progress: Some(0.45),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ComposerPart::attachment(ComposerAttachment {
            id: "f1".into(),
            name: "report-alpha-long-name.pdf".into(),
            detail: Some("12 pages".into()),
            ..Default::default()
        }),
        ComposerPart::attachment(ComposerAttachment {
            id: "f2".into(),
            name: "report-beta-long-name.pdf".into(),
            detail: Some("8 pages".into()),
            ..Default::default()
        }),
        ComposerPart::attachment(ComposerAttachment {
            id: "f3".into(),
            name: "report-gamma-long-name.pdf".into(),
            detail: Some("4 pages".into()),
            ..Default::default()
        }),
        ComposerPart::text("Review"),
    ]);
    let opened = signal(String::new());
    let retried = signal(String::new());
    let inline_value = signal(vec![
        ComposerPart::text("See "),
        ComposerPart::attachment(ComposerAttachment {
            id: "inline-bad".into(),
            name: "broken.png".into(),
            mime: Some("image/png".into()),
            preview: Some("data:image/png;base64,iVBORw0KGgo=".into()),
            upload: Some(ComposerUpload {
                error: Some("Upload timed out".into()),
                ..Default::default()
            }),
            ..Default::default()
        }),
    ]);
    view()
        .p_4()
        .gap_4()
        .w(px(460.0))
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .opens_attachments(true)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_open_attachment(move |id: &SharedString| opened.set(id.to_string()))
                .child(components::composer_attachments().variant(ComposerAttachmentsVariant::Chip))
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(
            components::composer()
                .value(move || Some(inline_value.get()))
                .attachment_placement(ComposerPlacement::Inline)
                .retries_attachments(true)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        inline_value.set(v.clone());
                    }
                })
                .on_retry_attachment(move |id: &SharedString| retried.set(id.to_string()))
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Opened: {}", opened.get())))
        .child(text(move || format!("Retried: {}", retried.get())))
}

#[test]
fn attachments_chip_variant_shows_preview_progress_and_inline_card_retries() {
    let mut app = start::<AttachmentsChipAndInlineDemo>();
    app.wait_for("id:attachment:img").unwrap();
    // Chip variant now renders the 16x16 preview thumbnail and foot progress bar.
    app.wait_for("id:attachment:img:image").unwrap();
    app.wait_for("id:attachment:img:progress").unwrap();
    let img_thumb = app
        .screen()
        .layout("id:attachment:img:image")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(
        (img_thumb.size.width.0, img_thumb.size.height.0),
        (16.0, 16.0)
    );
    app.press("hero.png").unwrap();
    app.wait_for("Opened: img").unwrap();
    // Inline file chip renders inside the editor and its card offers Retry and Remove.
    app.wait_for("id:editable-chip:inline-bad").unwrap();
    app.hover("id:editable-chip:inline-bad").unwrap();
    app.wait_for("role:button[Retry]").unwrap();
    app.press("role:button[Retry]").unwrap();
    app.wait_for("Retried: inline-bad").unwrap();
}

// 12. Sheet row/content interleaving
#[component]
fn InterleavedSheetDemo() -> impl IntoElement {
    let items = vec![
        ComposerToolItem {
            id: "first".into(),
            label: "First row".into(),
            ..Default::default()
        },
        ComposerToolItem {
            id: "picker".into(),
            label: "Inline picker".into(),
            content: true,
            ..Default::default()
        },
        ComposerToolItem {
            id: "last".into(),
            label: "Last row".into(),
            ..Default::default()
        },
    ];
    view().p_4().w(px(360.0)).child(
        components::composer()
            .one_line(Some(false))
            .fold_tools(true)
            .tool_items(items)
            .render_tool_content(|id: &SharedString| {
                view()
                    .test_id(&format!("interleaved:{id}"))
                    .h_10()
                    .px_4()
                    .justify_center()
                    .child(text("Custom picker middle"))
            })
            .child(components::composer_editor())
            .child(
                components::composer_toolbar()
                    .child(components::composer_tools().child(text("Wide tool")))
                    .child(components::composer_submit()),
            ),
    )
}

#[test]
fn sheet_interleaves_tool_rows_and_custom_tool_content_in_order() {
    let mut app = start::<InterleavedSheetDemo>();
    app.wait_for("label:Options").unwrap();
    app.press("label:Options").unwrap();
    app.wait_for("role:button[First row]").unwrap();
    app.wait_for("id:interleaved:picker").unwrap();
    app.wait_for("role:button[Last row]").unwrap();
    let first = app
        .screen()
        .layout("role:button[First row]")
        .unwrap()
        .unwrap()
        .bounds;
    let middle = app
        .screen()
        .layout("id:interleaved:picker")
        .unwrap()
        .unwrap()
        .bounds;
    let last = app
        .screen()
        .layout("role:button[Last row]")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(first.origin.y.0 < middle.origin.y.0);
    assert!(middle.origin.y.0 < last.origin.y.0);
}

// 13. renderToolbar (ComposerTools::measure)
#[component]
fn MeasuredToolsDemo() -> impl IntoElement {
    let width = signal(640.0f32);
    let level = signal(0u8);
    view()
        .p_4()
        .gap_3()
        .child(
            nsh_base::button()
                .test_id("shrink")
                .child("Shrink")
                .on_press(move || width.set(340.0)),
        )
        .child(
            nsh_base::button()
                .test_id("widen")
                .child("Widen")
                .on_press(move || width.set(640.0)),
        )
        .child(
            view().w(move || px(width.get())).child(
                components::composer()
                    .one_line(Some(false))
                    .child(components::composer_editor())
                    .child(
                        components::composer_toolbar()
                            .child(
                                components::composer_tools()
                                    .measure(true)
                                    .on_layout_change(move |e: &components::ComposerToolsEvent| {
                                        let components::ComposerToolsEvent::LayoutChange(_, lvl) =
                                            e;
                                        level.set(*lvl as u8);
                                    })
                                    .child(text("Permissions")),
                            )
                            .child(components::composer_submit()),
                    ),
            ),
        )
        .child(text(move || format!("Level: {}", level.get())))
}

#[test]
fn render_toolbar_measured_tools_fold_and_unfold() {
    let mut app = start::<MeasuredToolsDemo>();
    app.wait_for("Level: 0").unwrap();
    app.press("id:shrink").unwrap();
    app.wait_for("label:Options").unwrap();
    app.press("id:widen").unwrap();
    app.wait_for_gone("label:Options", Duration::from_secs(2))
        .unwrap();
}

// 14. Completion: Sparkles mark, Escape dismisses before stopping, Tab accepts even in fence
#[component]
fn CompletionDemo() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Write the notes")]);
    let completion = signal(Some(SharedString::from(" and run tests")));
    let accepted = signal(0u32);
    let dismissed = signal(0u32);
    let stopped = signal(0u32);
    view()
        .p_4()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .status(ComposerStatus::Running)
                .completion(completion)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_completion_accept(move || {
                    accepted.update(|n| *n += 1);
                    completion.set(None);
                })
                .on_completion_dismiss(move || dismissed.update(|n| *n += 1))
                .on_stop(move || stopped.update(|n| *n += 1))
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || {
            format!("Draft: {}", composer_text(&value.get()))
        }))
        .child(text(move || format!("Accepted: {}", accepted.get())))
        .child(text(move || format!("Dismissed: {}", dismissed.get())))
        .child(text(move || format!("Stopped: {}", stopped.get())))
}

#[test]
fn completion_shows_sparkles_dismisses_on_escape_and_accepts_on_tab() {
    let mut app = start::<CompletionDemo>();
    app.wait_for("id:composer:completion-mark").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.wait_for("id:composer:editor:completion").unwrap();
    // First Escape dismisses completion without stopping the running turn.
    app.press_key("escape").unwrap();
    app.wait_for("Dismissed: 1").unwrap();
    assert!(app.shows("Stopped: 0"));
    app.wait_for_gone("id:composer:completion-mark", Duration::from_secs(1))
        .unwrap();
    // Second Escape stops the running turn.
    app.press_key("escape").unwrap();
    app.wait_for("Stopped: 1").unwrap();
    // Typing brings back completion (value changed), and Tab accepts it.
    app.type_text("id:composer:editor", "!").unwrap();
    app.wait_for("id:composer:editor:completion").unwrap();
    app.press_key("tab").unwrap();
    app.wait_for("Accepted: 1").unwrap();
    app.wait_for("Draft: Write the notes! and run tests")
        .unwrap();
}

// 15. Secret shelf: KeepSecret & SaveSecret
#[component]
fn SecretDemo() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Use example-secret-sentinel")]);
    let kept = signal(false);
    let saved = signal(0u32);
    view()
        .p_4()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .secret(move || {
                    if !kept.get()
                        && composer_text(&value.get()).contains("example-secret-sentinel")
                    {
                        Some(ComposerSecret {
                            text: "example-secret-sentinel".into(),
                            name: "EXAMPLE_KEY".into(),
                        })
                    } else {
                        None
                    }
                })
                .secret_savable(true)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_keep_secret(move |_: &ComposerSecret| kept.set(true))
                .on_save_secret(move |_: &ComposerSecret| {
                    saved.update(|n| *n += 1);
                    value.set(vec![
                        ComposerPart::text("Use "),
                        ComposerPart::mention(ComposerMention {
                            id: "secret:example".into(),
                            label: "EXAMPLE_KEY".into(),
                            trigger: "$".into(),
                        }),
                    ]);
                })
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("Saved: {}", saved.get())))
        .child(text(move || {
            format!("Draft: {}", composer_text(&value.get()))
        }))
}

#[test]
fn secret_shelf_saves_and_keeps_detected_secrets() {
    let mut app = start::<SecretDemo>();
    app.wait_for("id:composer:secret").unwrap();
    app.wait_for("role:button[Save as $EXAMPLE_KEY]").unwrap();
    app.press("role:button[Save as $EXAMPLE_KEY]").unwrap();
    app.wait_for("Saved: 1").unwrap();
    app.wait_for("Draft: Use $EXAMPLE_KEY").unwrap();
    app.wait_for_gone("id:composer:secret", Duration::from_secs(1))
        .unwrap();
}

// 16. Voice: levels, Always submit, inputs chooser, ready, live preview, shortcut label,
//     max_duration countdown, and Unicode dictationSpaces
#[component]
fn VoiceAdvancedDemo() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    let sent = signal(String::new());
    let chosen_input = signal(SharedString::default());
    let inputs_opened = signal(0u32);
    let duration = signal(Some(25.0f64));
    let mic = component_ref::<components::ComposerVoice>();
    view()
        .p_4()
        .gap_2()
        .child(
            nsh_base::button()
                .test_id("hit-limit")
                .child("Hit limit")
                .on_press(move || duration.set(Some(30.0))),
        )
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .attachment_placement(ComposerPlacement::Inline)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_submit(move |s: &components::ComposerSubmission| {
                    sent.set(format!("{} (talk={})", composer_text(&s.value), s.talk));
                })
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(components::composer_spacer())
                        .child(
                            components::composer_voice()
                                .component_ref(&mic)
                                .ready(true)
                                .live(true)
                                .transcript(Some("Deploy acme".into()))
                                .interim(Some("now".into()))
                                .levels(Some(vec![0.2, 0.7, 0.9, 0.3]))
                                .shortcut(Some("AltRight".into()))
                                .duration(duration)
                                .max_duration(Some(30.0))
                                .submit_on_finish(ComposerVoiceSubmit::Always)
                                .inputs(Some(vec![
                                    ComposerVoiceInput {
                                        id: "usb".into(),
                                        label: "USB headset".into(),
                                    },
                                    ComposerVoiceInput {
                                        id: "unnamed".into(),
                                        label: "".into(),
                                    },
                                ]))
                                .input(chosen_input)
                                .on_inputs_open(move || inputs_opened.update(|n| *n += 1))
                                .on_input_change(move |id: &SharedString| {
                                    chosen_input.set(id.clone())
                                })
                                .on_start(move |take: &u32| {
                                    if let Some(m) = mic.api::<components::ComposerVoiceMethods>() {
                                        m.started(*take);
                                    }
                                })
                                .on_finish(move |take: &u32| {
                                    if let Some(m) = mic.api::<components::ComposerVoiceMethods>() {
                                        m.finished(*take, Some("Deploy acme now".into()));
                                    }
                                }),
                        )
                        .child(components::composer_submit()),
                ),
        )
        .child(text(move || format!("Sent: {}", sent.get())))
        .child(text(move || format!("Input: {}", chosen_input.get())))
        .child(text(move || format!("InputsOpen: {}", inputs_opened.get())))
}

#[test]
fn voice_levels_shortcut_inputs_live_max_duration_always_and_dictation_spaces() {
    // Full Unicode dictationSpaces checks (agentui src/lib/dictation.ts).
    assert_eq!(composer_dictation_spaces("Hello", "world", ""), (" ", ""));
    assert_eq!(composer_dictation_spaces("Hello,", "world", ""), (" ", ""));
    assert_eq!(
        composer_dictation_spaces("Hello", "(acme)", "end"),
        (" ", " ")
    );
    assert_eq!(
        composer_dictation_spaces("Hello ", "world", " end"),
        ("", "")
    );
    assert_eq!(composer_dictation_spaces("Привет", "мир", ""), (" ", ""));
    assert_eq!(
        composer_dictation_spaces("ファイル名を", "rename", ""),
        ("", "")
    );
    assert_eq!(composer_dictation_spaces("你好", "世界", ""), ("", ""));
    assert_eq!(
        composer_dictation_spaces("\u{FFFC}", "world", "\u{FFFC}"),
        (" ", " ")
    );
    assert_eq!(composer_dictation_spaces("Hello", "", "world"), ("", ""));

    let mut app = start::<VoiceAdvancedDemo>();
    app.wait_for("id:composer:microphone").unwrap();
    // Shortcut default description names Right Alt.
    let desc = app
        .screen()
        .accessibility(Some("id:composer:microphone"))
        .unwrap()
        .unwrap()
        .description;
    assert_eq!(desc.as_deref(), Some("Hold Right Alt to talk"));
    // Inputs chooser lists System default, USB headset, and numbered unnamed device.
    app.press("id:composer:inputs").unwrap();
    app.wait_for("InputsOpen: 1").unwrap();
    app.wait_for("role:menuitemradio[USB headset]").unwrap();
    app.wait_for("role:menuitemradio[Microphone 2]").unwrap();
    app.press("role:menuitemradio[USB headset]").unwrap();
    app.wait_for("Input: usb").unwrap();
    // Start recording: live preview, countdown ("5s left"), and wave with levels.
    app.press("id:composer:microphone").unwrap();
    app.wait_for("id:composer:live").unwrap();
    app.wait_for("5s left").unwrap();
    let wave = app
        .screen()
        .layout("id:composer:recording:wave")
        .unwrap()
        .unwrap()
        .bounds;
    assert_eq!(wave.size.width.0, 96.0);
    // Hitting max_duration finishes and submit_on_finish == Always submits immediately.
    app.press("id:hit-limit").unwrap();
    app.wait_for("Sent: Deploy acme now (talk=true)").unwrap();
}

// 17. Disabled, Stopping, Sent editing, submit_reason, PasteReport, DropFiles, Dark mode
#[component]
fn StatesAndIoDemo() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Initial draft")]);
    let disabled = signal(false);
    let status = signal(ComposerStatus::Ready);
    let editing = signal(ComposerEditing::None);
    let stopped = signal(0u32);
    let cancelled = signal(0u32);
    let pasted = signal(String::new());
    let dropped = signal(String::new());
    let picked = signal(0u32);
    let me = component_ref::<components::Composer>();
    view()
        .p_4()
        .gap_2()
        .child(
            nsh_base::button()
                .test_id("toggle-disabled")
                .child("Disable")
                .on_press(move || disabled.update(|d| *d = !*d)),
        )
        .child(
            nsh_base::button()
                .test_id("set-stopping")
                .child("Stopping")
                .on_press(move || status.set(ComposerStatus::Stopping)),
        )
        .child(
            nsh_base::button()
                .test_id("set-sent-edit")
                .child("Edit sent")
                .on_press(move || editing.set(ComposerEditing::Sent)),
        )
        .child(
            nsh_base::button()
                .test_id("call-methods")
                .child("Call methods")
                .on_press(move || {
                    if let Some(m) = me.api::<components::ComposerMethods>() {
                        m.pick_files();
                        m.attach(vec![ComposerPart::attachment(ComposerAttachment {
                            id: "m1".into(),
                            name: "attached.txt".into(),
                            ..Default::default()
                        })]);
                        m.set_selection(0, 7);
                        m.insert(vec![ComposerPart::text("Edited")]);
                    }
                }),
        )
        .child(
            components::composer()
                .component_ref(&me)
                .value(move || Some(value.get()))
                .disabled(disabled)
                .status(status)
                .editing(editing)
                .cancellable(true)
                .submit_disabled(true)
                .paste_behavior(components::ComposerPasteBehavior::Report)
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .on_stop(move || stopped.update(|n| *n += 1))
                .on_cancel_edit(move || {
                    cancelled.update(|n| *n += 1);
                    editing.set(ComposerEditing::None);
                })
                .on_attach(move || picked.update(|n| *n += 1))
                .on_paste(move |p: &components::ComposerPaste| pasted.set(p.text.to_string()))
                .on_drop_files(move |d: &components::ComposerDrop| {
                    dropped.set(format!("{} inline={}", d.uris.join(","), d.inline));
                })
                .child(components::composer_attachments())
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(components::composer_spacer())
                        .child(
                            components::composer_submit().reason(Some("Waiting for upload".into())),
                        ),
                ),
        )
        .child(text(move || format!("Stopped: {}", stopped.get())))
        .child(text(move || format!("Cancelled: {}", cancelled.get())))
        .child(text(move || format!("Pasted: {}", pasted.get())))
        .child(text(move || format!("Dropped: {}", dropped.get())))
        .child(text(move || format!("Picked: {}", picked.get())))
        .child(text(move || {
            format!("Draft: {}", composer_text(&value.get()))
        }))
}

#[test]
fn disabled_stopping_sent_editing_paste_report_drop_methods_and_dark_mode() {
    let mut app =
        start_with::<StatesAndIoDemo>(Idiom::Desktop, Os::MacOs, ColorScheme::Dark, 760.0, 720.0);
    app.wait_for("id:composer:editor").unwrap();
    // Submit disabled with reason description.
    let send = app
        .screen()
        .accessibility(Some("id:composer:submit"))
        .unwrap()
        .unwrap();
    assert!(send.disabled);
    assert_eq!(send.description.as_deref(), Some("Waiting for upload"));
    // PasteReport reports paste without inserting.
    let mut pe = nsh_core::PasteEvent::default();
    pe.text = "reported text".into();
    app.paste("id:composer:editor", &pe).unwrap();
    app.wait_for("Pasted: reported text").unwrap();
    assert!(app.shows("Draft: Initial draft"));
    // DropFiles on editor reports inline=true.
    app.drop_files("id:composer:editor", vec!["file:///acme/a.png".into()])
        .unwrap();
    app.wait_for("Dropped: file:///acme/a.png inline=true")
        .unwrap();
    // ComposerMethods: pick_files, attach, set_selection, insert.
    app.press("id:call-methods").unwrap();
    app.wait_for("Picked: 1").unwrap();
    app.wait_for("attached.txt").unwrap();
    app.wait_for("Draft: Edited draft").unwrap();
    // Sent editing shelf + Cancel.
    app.press("id:set-sent-edit").unwrap();
    app.wait_for("Editing your message").unwrap();
    app.press("text:Cancel").unwrap();
    app.wait_for("Cancelled: 1").unwrap();
    // Stopping state disables Stop and ignores Escape.
    app.press("id:set-stopping").unwrap();
    app.type_text("id:composer:editor", "").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.shows("Stopped: 0"));
    assert!(!app.screen().enabled("id:composer:submit").unwrap());
    // Disabled state blocks pick_files and marks editor disabled.
    app.press("id:toggle-disabled").unwrap();
    app.press("id:call-methods").unwrap();
    assert!(app.shows("Picked: 1"));
    assert!(
        app.screen()
            .accessibility(Some("id:composer:editor"))
            .unwrap()
            .unwrap()
            .disabled
    );
}

// 18. App shortcut with OverFocused::Always fires over a focused composer
#[component]
fn OverFocusedShortcutDemo() -> impl IntoElement {
    let value = signal(vec![ComposerPart::text("Keep typing")]);
    let over_hits = signal(0u32);
    let plain_hits = signal(0u32);
    on_key_with(
        "ctrl+r",
        nsh_core::element::KeyOptions {
            when: nsh_core::keymap::When::Always,
            over_focused: nsh_core::keymap::OverFocused::Always,
            ..Default::default()
        },
        move |_| over_hits.update(|n| *n += 1),
    );
    on_key_with(
        "ctrl+l",
        nsh_core::element::KeyOptions {
            when: nsh_core::keymap::When::Always,
            ..Default::default()
        },
        move |_| plain_hits.update(|n| *n += 1),
    );
    view()
        .p_4()
        .gap_2()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .child(components::composer_editor())
                .child(components::composer_toolbar().child(components::composer_submit())),
        )
        .child(text(move || format!("OverFocused: {}", over_hits.get())))
        .child(text(move || format!("Plain: {}", plain_hits.get())))
        .child(text(move || {
            format!("Draft: {}", composer_text(&value.get()))
        }))
}

#[test]
fn app_binding_with_over_focused_always_fires_while_composer_focused() {
    let mut app = start::<OverFocusedShortcutDemo>();
    app.wait_for("id:composer:editor").unwrap();
    app.type_text("id:composer:editor", " here").unwrap();
    app.wait_for("Draft: Keep typing here").unwrap();
    // OverFocused::Always wins over RichEditor's focused Control+letter table.
    app.press_key("ctrl+r").unwrap();
    app.wait_for("OverFocused: 1").unwrap();
    // Plain When::Always without OverFocused::Always stays consumed by RichEditor.
    app.press_key("ctrl+l").unwrap();
    assert!(app.shows("Plain: 0"));
    // Editor still keeps focus and takes typing cleanly afterwards.
    app.press_key("2").unwrap();
    app.wait_for("Draft: Keep typing here2").unwrap();
}

// 19. Phone compact composer: clearing after an outside press stays in two-row
// mode whether the 150ms idle-collapse timer already fired or is still pending.
#[component]
fn PhoneTwoRowsDemo() -> impl IntoElement {
    let value = signal(ComposerValue::new());
    view()
        .p_4()
        .gap_4()
        .child(
            components::composer()
                .value(move || Some(value.get()))
                .on_value_change(move |e: &components::ComposerEvent| {
                    if let components::ComposerEvent::ValueChange(v, _) = e {
                        value.set(v.clone());
                    }
                })
                .child(components::composer_editor())
                .child(
                    components::composer_toolbar()
                        .child(components::composer_spacer())
                        .child(components::composer_voice().ready(true))
                        .child(components::composer_submit()),
                ),
        )
        .child(nsh_base::button().child("Outside"))
}

#[test]
fn phone_clearing_after_outside_press_cancels_idle_collapse_deterministically() {
    let mut app =
        start_with::<PhoneTwoRowsDemo>(Idiom::Phone, Os::Ios, ColorScheme::Light, 390.0, 844.0);
    app.wait_until("starts one-line 48pt", Duration::from_secs(3), |s| {
        s.layout("id:composer:frame")
            .ok()
            .flatten()
            .is_some_and(|l| (l.bounds.size.height.0 - 48.0).abs() < 0.5)
    })
    .unwrap();
    app.type_text("id:composer:editor", "draft").unwrap();
    app.wait_for("label:Send").unwrap();

    // Case 1: outside-press timer already elapsed (>= 150ms) before clear.
    app.press("Outside").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    app.clear("id:composer:editor").unwrap();
    app.wait_for("label:Voice input").unwrap();
    app.wait_until(
        "stays two-row 88pt after late clear",
        Duration::from_secs(3),
        |s| {
            s.layout("id:composer:frame")
                .ok()
                .flatten()
                .is_some_and(|l| (l.bounds.size.height.0 - 88.0).abs() < 0.5)
        },
    )
    .unwrap();

    // Case 2: outside-press timer still pending (< 150ms) during clear must be cancelled.
    app.type_text("id:composer:editor", "again").unwrap();
    app.wait_for("label:Send").unwrap();
    app.press("Outside").unwrap();
    app.clear("id:composer:editor").unwrap();
    app.wait_for("label:Voice input").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    app.wait_until(
        "stays two-row 88pt after timer window",
        Duration::from_secs(3),
        |s| {
            s.layout("id:composer:frame")
                .ok()
                .flatten()
                .is_some_and(|l| (l.bounds.size.height.0 - 88.0).abs() < 0.5)
        },
    )
    .unwrap();

    // Pressing outside while empty collapses back to 48pt.
    app.press("Outside").unwrap();
    app.wait_until("collapses to 48pt", Duration::from_secs(3), |s| {
        s.layout("id:composer:frame")
            .ok()
            .flatten()
            .is_some_and(|l| (l.bounds.size.height.0 - 48.0).abs() < 0.5)
    })
    .unwrap();
}

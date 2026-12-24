//! ComposerChip and ComposerMessage: agentui's standalone 24-point chip and
//! sent-message renderer (`src/components/composer.tsx#ComposerChip`,
//! `#ComposerMessage`). Read-only native RichEditor node views preserve inline
//! order and native button/link roles; long unbroken runs fold via `LongText`.
// tsx2rs-override: src/components/composer.tsx#ComposerChip
// source-sha256: 6aa868bc0ef8c3328a5f6ca73663c21564e24d8f0e4698906167a1234e97121f
// source-rev: af666c4
// tsx2rs-override: src/components/composer.tsx#ComposerMessage
// source-sha256: 095c08ea8f368093a6dbd562dea98af2a133282638d2d39167a76cf59f4f7bcd
// source-rev: af666c4

use nsh_base::rich_editor::model::Node;
use nsh_core::element::ImageSrc;

use super::*;
use crate::components::long_text::{LongTextLabels, long_text};

/// The surface of a [`ComposerChip`] (agentui's `variant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerChipVariant {
    /// Muted ground inside the composer (default).
    #[default]
    Muted,
    /// Raised page ground on a sent message's bubble tint.
    Raised,
}

/// The props of [`ComposerChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerChipProps {
    /// The chip part (mention, file, link, or quote).
    pub value: Prop<ComposerPart>,
    /// Surface variant (`Muted` in the editor, `Raised` on a bubble tint).
    #[prop(default)]
    pub variant: Prop<ComposerChipVariant>,
    /// Whether a link's title is currently being fetched.
    #[prop(default)]
    pub resolving: Prop<bool>,
    /// Keyboard/node selection highlight.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Custom icon in place of the default (e.g. a link's kind).
    pub icon: Prop<Option<Slot>>,
    /// Trailing action control (e.g. a remove button).
    pub action: Prop<Option<Slot>>,
    /// Optional custom content in place of the default chip body.
    pub children: Prop<Children>,
    /// Whether custom `children` replace the default body.
    #[prop(default)]
    pub custom_content: Prop<bool>,
    /// Optional test identifier.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `ComposerChip`: a 24-point inline chip for a mention, file, link,
/// or quote, with upload progress bar, error emphasis, resolving spinner, and
/// selection ring.
#[component]
pub fn ComposerChip(props: ComposerChipProps) -> impl IntoElement {
    let tid = untracked(|| props.test_id.get());
    let composer = use_context::<ComposerCx>();
    let labels = move || composer.map(|c| c.labels.get()).unwrap_or_default();
    let failed = move || {
        props.value.with(|p| {
            p.attachment
                .as_ref()
                .and_then(|a| a.upload.as_ref())
                .is_some_and(|u| u.error.is_some())
        })
    };
    let progress = move || {
        props.value.with(|p| {
            p.attachment
                .as_ref()
                .and_then(|a| a.upload.as_ref())
                .filter(|u| u.error.is_none())
                .and_then(|u| u.progress.filter(|p| *p < 1.0))
        })
    };
    let uploading = move || {
        props.value.with(|p| {
            p.attachment
                .as_ref()
                .and_then(|a| a.upload.as_ref())
                .is_some_and(|u| u.error.is_none() && u.progress.is_none_or(|p| p < 1.0))
        })
    };
    let has_icon = move || props.icon.with(Option::is_some);
    let has_action = move || props.action.with(Option::is_some);
    let body = when(
        move || props.custom_content.get(),
        move || {
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(props.children)
        },
    )
    .otherwise(move || {
        view()
            .flex_row()
            .items_center()
            .gap_1()
            .min_w_0()
            .child(dynamic(move || {
                let part = props.value.get();
                if let Some(m) = part.mention {
                    return text(format!("{}{}", m.trigger, m.label))
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .into_element();
                }
                if let Some(q) = part.quote {
                    let collapsed = q.text.split_whitespace().collect::<Vec<_>>().join(" ");
                    return view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .min_w_0()
                        .child(
                            glyph_stroked(|| IconName::QuoteDown, None, "2")
                                .size(px(14.0))
                                .flex_shrink_0()
                                .text_color(color::muted_foreground),
                        )
                        .child(text(collapsed).truncate().min_w_0().flex_shrink(1.0))
                        .into_element();
                }
                if let Some(a) = part.attachment {
                    let is_failed = failed();
                    let is_up = uploading();
                    let detail = chips::file_detail(&a, &labels());
                    let leading: AnyElement = if is_failed {
                        glyph_stroked(|| IconName::Alert02, None, "2")
                            .size(px(14.0))
                            .flex_shrink_0()
                            .text_color(color::foreground)
                            .into_element()
                    } else if let Some(src) = a.preview.clone() {
                        image(move || ImageSrc::from(src.to_string()))
                            .size_4()
                            .flex_shrink_0()
                            .rounded(px(crate::theme::number::radius_xs()))
                            .style_when(move || is_up, |s| s.opacity(0.5))
                            .into_element()
                    } else if has_icon() {
                        view()
                            .flex_shrink_0()
                            .child(props.icon.place(|e| e))
                            .into_element()
                    } else {
                        let icon = attachments::icon_of(&a);
                        glyph_stroked(move || icon, None, "2")
                            .size(px(14.0))
                            .flex_shrink_0()
                            .text_color(color::muted_foreground)
                            .into_element()
                    };
                    return view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .min_w_0()
                        .child(leading)
                        .child(
                            text(a.name)
                                .truncate()
                                .min_w_0()
                                .flex_shrink(1.0)
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(match detail {
                            Some(d) => text(d)
                                .truncate()
                                .min_w_0()
                                .flex_shrink(1.0)
                                .text_size(px(crate::theme::number::text_xs()))
                                .style_with(move |s| {
                                    s.text_color(if is_failed {
                                        color::foreground()
                                    } else {
                                        color::muted_foreground()
                                    })
                                })
                                .into_element(),
                            None => view().hidden().into_element(),
                        })
                        .into_element();
                }
                if let Some(l) = part.link {
                    if props.resolving.get() || l.resolving {
                        let stripped = l
                            .url
                            .trim_start_matches("https://")
                            .trim_start_matches("http://")
                            .to_owned();
                        return view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .min_w_0()
                            .child(crate::ui::spinner::spinner())
                            .child(
                                text(stripped)
                                    .truncate()
                                    .min_w_0()
                                    .flex_shrink(1.0)
                                    .text_color(color::muted_foreground),
                            )
                            .into_element();
                    }
                    let (title, detail) = chips::link_words(&l);
                    let leading: AnyElement = if has_icon() {
                        view()
                            .flex_shrink_0()
                            .child(props.icon.place(|e| e))
                            .into_element()
                    } else if let Some(src) = l.icon {
                        image(move || ImageSrc::from(src.to_string()))
                            .size_4()
                            .flex_shrink_0()
                            .rounded(px(crate::theme::number::radius_xs()))
                            .into_element()
                    } else {
                        glyph_stroked(|| IconName::Globe02, None, "2")
                            .size(px(14.0))
                            .flex_shrink_0()
                            .text_color(color::muted_foreground)
                            .into_element()
                    };
                    return view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .min_w_0()
                        .child(leading)
                        .child(
                            text(title)
                                .truncate()
                                .min_w_0()
                                .flex_shrink(1.0)
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(match detail {
                            Some(d) => text(d)
                                .truncate()
                                .min_w_0()
                                .flex_shrink(1.0)
                                .text_size(px(crate::theme::number::text_xs()))
                                .text_color(color::muted_foreground)
                                .into_element(),
                            None => view().hidden().into_element(),
                        })
                        .into_element();
                }
                view().into_element()
            }))
    });

    let chip = view()
        .relative()
        .flex_row()
        .items_center()
        .gap_1()
        .h_6()
        .max_w_64()
        .min_w_0()
        .overflow_hidden()
        .rounded(px(crate::theme::number::radius_sm()))
        .inset_ring(px(1.0))
        .text_size(px(crate::theme::number::text_xs()))
        .line_height(nsh_core::LineHeight::Points(px(24.0)))
        .style_with(move |s| {
            let s = s.ps_1().pe(px(if has_action() { 4.0 } else { 8.0 }));
            let bg = match props.variant.get() {
                ComposerChipVariant::Muted => color::muted(),
                ComposerChipVariant::Raised => color::background(),
            };
            let s = if props.selected.get() {
                s.bg(color::accent())
                    .inset_ring(px(2.0))
                    .inset_ring_color(color::foreground())
            } else if failed() {
                s.bg(bg).inset_ring_color(color::foreground().opacity(0.4))
            } else {
                s.bg(bg).inset_ring_color(color::border())
            };
            if props.resolving.get() {
                s.text_color(color::muted_foreground())
            } else {
                s.text_color(color::foreground())
            }
        })
        .child(body)
        .child(
            view()
                .absolute()
                .left_0()
                .bottom_0()
                .h_0p5()
                .bg(color::foreground)
                .style_with(move |s| match progress() {
                    Some(p) => s.w(relative(p.clamp(0.0, 1.0) as f32)),
                    None => s.hidden(),
                }),
        )
        .child(when(has_action, move || props.action.place(|e| e)));

    match tid {
        Some(id) => chip.test_id(&id),
        None => chip,
    }
}

/// The props of [`ComposerMessage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerMessageProps {
    /// The sent message parts (text, attachments, mentions, links, quotes).
    #[prop(default)]
    pub value: Prop<ComposerValue>,
    /// Whether pressing a file, mention, or quote chip opens it (`Open` event).
    #[prop(default)]
    pub opens: Prop<bool>,
    /// Whether pressing a link opens it in the app (`OpenLink` event) instead
    /// of the system browser.
    #[prop(default)]
    pub opens_links: Prop<bool>,
    /// Custom icon renderer for links.
    pub render_link_icon: Prop<Option<Renderer<ComposerLink>>>,
    /// Custom renderer for mention chips.
    pub render_mention: Prop<Option<Renderer<ComposerMention>>>,
    /// Labels for long-run folding (`LongText`).
    #[prop(default)]
    pub long_text_labels: Prop<LongTextLabels>,
    /// Optional test identifier.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// Events of [`ComposerMessage`].
#[derive(Debug, Clone, PartialEq, Event)]
// An event's payload is its listener's argument: boxing one changes the public event API.
#[allow(clippy::large_enum_variant)]
pub enum ComposerMessageEvent {
    /// A file, mention, or quote chip was pressed (`opens` is true).
    #[args(part)]
    Open(ComposerPart),
    /// A link chip was pressed (`opens_links` is true).
    #[args(link)]
    OpenLink(ComposerLink),
}

#[derive(Clone, Copy)]
struct MessageCx {
    opens: Memo<bool>,
    opens_links: Memo<bool>,
    render_link_icon: Memo<Option<Renderer<ComposerLink>>>,
    render_mention: Memo<Option<Renderer<ComposerMention>>>,
    on_open: Stored<Rc<dyn Fn(ComposerPart)>>,
    on_open_link: Stored<Rc<dyn Fn(ComposerLink)>>,
}

fn has_long_run(parts: &[ComposerPart]) -> bool {
    parts.iter().any(|part| {
        part.text.as_ref().is_some_and(|t| {
            t.split_whitespace()
                .any(|run| run.encode_utf16().count() > 1024)
        })
    })
}

fn sent_chip_element(msg: MessageCx, part: ComposerPart) -> AnyElement {
    if let Some(link) = part.link {
        let label = link.title.clone().unwrap_or_else(|| {
            link.url
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .to_owned()
                .into()
        });
        let url = link.url.clone();
        let link_for_icon = link.clone();
        let link_for_press = link.clone();
        let opens_in_app = untracked(|| msg.opens_links.get());
        let leading: AnyElement = if let Some(r) = untracked(|| msg.render_link_icon.get()) {
            view()
                .flex_shrink_0()
                .child(r.render(
                    format!("sent-link-icon:{}", link_for_icon.url),
                    link_for_icon,
                ))
                .into_element()
        } else if let Some(src) = link.icon.clone() {
            image(move || ImageSrc::from(src.to_string()))
                .size_4()
                .flex_shrink_0()
                .rounded(px(crate::theme::number::radius_xs()))
                .into_element()
        } else {
            glyph_stroked(|| IconName::Link01, None, "2")
                .size(px(14.0))
                .flex_shrink_0()
                .text_color(color::muted_foreground)
                .into_element()
        };
        return nsh_base::link()
            .href(Some(url))
            .open_with(if opens_in_app {
                nsh_base::LinkOpenWith::App
            } else {
                nsh_base::LinkOpenWith::System
            })
            .accessibility_label(Some(label.clone()))
            .on_press(move || {
                if opens_in_app {
                    let f = msg.on_open_link.with(|f| f.clone());
                    f(link_for_press.clone());
                }
            })
            .h_6()
            .px_1()
            .flex_row()
            .items_center()
            .gap_1()
            .rounded(px(crate::theme::number::radius_sm()))
            .bg(color::secondary)
            .hover(|s| s.bg(color::secondary_hover()))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(leading)
            .child(
                text(label)
                    .text_size(px(crate::theme::number::text_2sm()))
                    .font_weight(FontWeight::MEDIUM)
                    .number_of_lines(1),
            )
            .into_element();
    }

    let (chip_id, label, body): (SharedString, SharedString, AnyElement) =
        if let Some(a) = &part.attachment {
            let leading: AnyElement = if let Some(src) = a.preview.clone() {
                image(move || ImageSrc::from(src.to_string()))
                    .size_4()
                    .flex_shrink_0()
                    .rounded(px(crate::theme::number::radius_xs()))
                    .into_element()
            } else {
                let icon = attachments::icon_of(a);
                glyph_stroked(move || icon, None, "2")
                    .size(px(14.0))
                    .flex_shrink_0()
                    .text_color(color::muted_foreground)
                    .into_element()
            };
            let el = view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(leading)
                .child(
                    text(a.name.clone())
                        .text_size(px(crate::theme::number::text_2sm()))
                        .font_weight(FontWeight::MEDIUM)
                        .number_of_lines(1),
                )
                .into_element();
            (a.id.clone(), a.name.clone(), el)
        } else if let Some(m) = &part.mention {
            let text_label: SharedString = format!("{}{}", m.trigger, m.label).into();
            let el: AnyElement = if let Some(r) = untracked(|| msg.render_mention.get()) {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(r.render(format!("sent-mention:{}", m.id), m.clone()))
                    .into_element()
            } else {
                text(text_label.clone())
                    .text_size(px(crate::theme::number::text_2sm()))
                    .font_weight(FontWeight::MEDIUM)
                    .number_of_lines(1)
                    .into_element()
            };
            (m.id.clone(), text_label, el)
        } else if let Some(q) = &part.quote {
            let line: SharedString = q
                .text
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .into();
            let el = view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    glyph_stroked(|| IconName::QuoteDown, None, "2")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(color::muted_foreground),
                )
                .child(
                    text(line.clone())
                        .text_size(px(crate::theme::number::text_2sm()))
                        .font_weight(FontWeight::MEDIUM)
                        .number_of_lines(1),
                )
                .into_element();
            (SharedString::from("quote"), line, el)
        } else {
            return view().into_element();
        };

    let tid = format!("sent-chip:{chip_id}");
    if untracked(|| msg.opens.get()) {
        nsh_base::button()
            .test_id(&tid)
            .accessibility_label(Some(label))
            .on_press(move || {
                let f = msg.on_open.with(|f| f.clone());
                f(part.clone());
            })
            .h_6()
            .px_1()
            .flex_row()
            .items_center()
            .gap_1()
            .rounded(px(crate::theme::number::radius_sm()))
            .bg(color::secondary)
            .hover(|s| s.bg(color::secondary_hover()))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child(body)
            .into_element()
    } else {
        view()
            .test_id(&tid)
            .h_6()
            .px_1()
            .flex_row()
            .items_center()
            .gap_1()
            .rounded(px(crate::theme::number::radius_sm()))
            .bg(color::secondary)
            .child(body)
            .into_element()
    }
}

struct SentChipView;

impl NodeView for SentChipView {
    fn create(&self, cx: &NodeViewCx, _node: &Node) -> AnyElement {
        let msg = use_context::<MessageCx>();
        let node = cx.node();
        dynamic(move || {
            let Some(msg) = msg else {
                return view().into_element();
            };
            let part = node.with(|n| {
                if n.ty().name() == "mention" {
                    let attr = |k: &str| -> SharedString {
                        n.attrs()
                            .get(k)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned()
                            .into()
                    };
                    Some(ComposerPart::mention(ComposerMention {
                        id: attr("id"),
                        label: attr("label"),
                        trigger: attr("mentionSuggestionChar"),
                    }))
                } else {
                    chips::part_of(n)
                }
            });
            match part {
                Some(p) => sent_chip_element(msg, p),
                None => view().into_element(),
            }
        })
        .into_element()
    }

    fn update(&self, _node: &Node, _d: &[Decoration]) -> bool {
        true
    }
}

fn sent_schema() -> Schema {
    let mut spec = starter::schema_spec();
    let (name, mention) = suggestion::mention_node("mention", "@");
    spec.nodes.push((name, mention));
    spec.nodes.extend(chips::nodes());
    Schema::new(spec).expect("composer message schema")
}

fn inline_message(
    parts: Memo<ComposerValue>,
    tid: Option<SharedString>,
    msg: MessageCx,
) -> AnyElement {
    let schema = sent_schema();
    let initial = untracked(|| parts.get());
    let doc = schema
        .node_from_json(&document_of(&initial))
        .expect("composer message document");
    let state = EditorState::create(EditorStateConfig::new(schema.clone()).doc(doc))
        .expect("composer message state");
    let views = NodeViews::new()
        .with("mention", Arc::new(SentChipView))
        .with("linkChip", Arc::new(SentChipView))
        .with("quoteChip", Arc::new(SentChipView))
        .with("fileChip", Arc::new(SentChipView));
    let session = EditorSession::new(state, views);
    let session_sync = session.clone();
    let last = stored(initial);
    effect(move || {
        let next = parts.get();
        if last.with(|prev| *prev == next) {
            return;
        }
        last.replace(next.clone());
        if let Ok(doc) = schema.node_from_json(&document_of(&next)) {
            let s = session_sync.state();
            let mut tr = s.tr();
            if tr
                .replace_with(0, s.doc().content().size(), doc.content().clone())
                .is_ok()
            {
                let _ = session_sync.dispatch(tr);
            }
        }
    });
    let mut classes = RichEditorClasses::default();
    classes.content = Some("p-0 text-foreground text-(length:--text-2sm)".into());
    provide_context(msg);
    let editor = rich_editor()
        .editor(session)
        .editable(false)
        .min_w_0()
        .classes(classes);
    match tid {
        Some(id) => editor.test_id(&id).into_element(),
        None => editor.into_element(),
    }
}

/// agentui's `ComposerMessage`: renders a sent message's text and inline chips
/// in their original order, with clickable file/mention/quote chips (`Open`),
/// native link chips (`OpenLink`), and `LongText` folding for long unbroken runs.
#[component]
pub fn ComposerMessage(
    props: ComposerMessageProps,
    cx: Scope<ComposerMessageEvent>,
) -> impl IntoElement {
    let tid = untracked(|| props.test_id.get());
    let parts = computed(move || props.value.get());
    let msg = MessageCx {
        opens: computed(move || props.opens.get()),
        opens_links: computed(move || props.opens_links.get()),
        render_link_icon: computed(move || props.render_link_icon.get()),
        render_mention: computed(move || props.render_mention.get()),
        on_open: stored(
            Rc::new(move |p: ComposerPart| cx.emit(ComposerMessageEvent::Open(p)))
                as Rc<dyn Fn(ComposerPart)>,
        ),
        on_open_link: stored(Rc::new(move |l: ComposerLink| {
            cx.emit(ComposerMessageEvent::OpenLink(l))
        }) as Rc<dyn Fn(ComposerLink)>),
    };
    let long = computed(move || parts.with(|v| has_long_run(v)));
    let labels = props.long_text_labels;
    dynamic(move || {
        if long.get() {
            let root = view().min_w_0().child(each(
                move || parts.get().into_iter().enumerate().collect::<Vec<_>>(),
                |(i, _)| *i,
                move |item, _| {
                    let (_, part) = item.get();
                    if let Some(t) = part.text {
                        long_text()
                            .labels(move || labels.get())
                            .children(t)
                            .into_element()
                    } else {
                        sent_chip_element(msg, part)
                    }
                },
            ));
            match tid.clone() {
                Some(id) => root.test_id(&id).into_element(),
                None => root.into_element(),
            }
        } else {
            inline_message(parts, tid.clone(), msg)
        }
    })
}

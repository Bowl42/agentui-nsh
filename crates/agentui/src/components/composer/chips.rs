//! Chips in the composer's text besides mentions (agentui's `ChipNode`): a
//! link, its title and host (or its address), and a quote, its first line
//! behind a quote mark. Each is an inline atom of the editor's document,
//! its fields the node's attributes, drawn by a node view as agentui's
//! `ComposerChip`: 24 points in a 28-point line.

use nsh_base::rich_editor::model::{AttrSpec, Node, NodeSpec, TextRender};
use nsh_core::element::ImageSrc;

use super::*;
use crate::scroll::scroll;

/// An address in the message (agentui's `ComposerLink`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerLink {
    /// Its address.
    pub url: SharedString,
    /// Its page's title, once the app resolved it.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Words after the title in grey (default: its host, unless the title
    /// starts with it).
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// Its site's icon's address.
    #[prop(skip_none)]
    pub icon: Option<SharedString>,
    /// What it is, for the app (`"review"`, `"issue"`).
    #[prop(skip_none)]
    pub kind: Option<SharedString>,
    /// Its page's summary.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// When the app fetched it.
    #[prop(skip_none)]
    pub fetched: Option<SharedString>,
    /// Preview image address shown at the top of the link card.
    #[prop(skip_none)]
    pub image: Option<SharedString>,
    /// Sent as a preview of its page, not a plain link (agentui's
    /// `preview`, the paste bar's Preview).
    #[prop(default)]
    pub preview: bool,
    /// The app is resolving it: its chip shows a spinner and its address.
    #[prop(default)]
    pub resolving: bool,
}

/// Quoted text in the message (agentui's `ComposerQuote`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerQuote {
    /// Optional app identifier for the quoted record.
    #[prop(skip_none)]
    pub id: Option<SharedString>,
    /// What is quoted, whole.
    pub text: SharedString,
    /// Where it is from.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
}

const LINK_ATTRS: [&str; 10] = [
    "url",
    "title",
    "detail",
    "icon",
    "kind",
    "description",
    "fetched",
    "image",
    "preview",
    "resolving",
];
const QUOTE_ATTRS: [&str; 3] = ["id", "text", "source"];
const FILE_ATTRS: [&str; 5] = ["id", "name", "mime", "preview", "detail"];

fn atom(attrs: &[&str], text: impl Fn(&Node) -> String + Send + Sync + 'static) -> NodeSpec {
    let mut spec = NodeSpec::default();
    spec.group = Some("inline".into());
    spec.inline = true;
    spec.atom = true;
    spec.selectable = true;
    spec.attrs = attrs
        .iter()
        .map(|a| {
            let mut attr = AttrSpec::default();
            attr.default = Some(Value::Null);
            attr.rendered = false;
            ((*a).to_owned(), attr)
        })
        .collect();
    spec.render_text = Some(TextRender::new(text));
    spec
}

fn attr(node: &Node, key: &str) -> Option<SharedString> {
    node.attrs()
        .get(key)
        .and_then(Value::as_str)
        .map(|s| SharedString::from(s.to_owned()))
}

pub(super) fn flag(node: &Node, key: &str) -> bool {
    node.attrs().get(key).and_then(Value::as_bool) == Some(true)
}

/// The schema's link and quote nodes.
pub(super) fn nodes() -> [(String, NodeSpec); 3] {
    [
        (
            "fileChip".into(),
            atom(&FILE_ATTRS, |n| {
                attr(n, "name").map(|t| t.to_string()).unwrap_or_default()
            }),
        ),
        (
            "linkChip".into(),
            atom(&LINK_ATTRS, |n| {
                attr(n, "url").map(|u| u.to_string()).unwrap_or_default()
            }),
        ),
        (
            "quoteChip".into(),
            atom(&QUOTE_ATTRS, |n| {
                attr(n, "text").map(|t| t.to_string()).unwrap_or_default()
            }),
        ),
    ]
}

fn opt(v: &Option<SharedString>) -> Value {
    v.as_ref().map_or(Value::Null, |s| Value::from(s.as_ref()))
}

/// The document node of a link or a quote part.
pub(super) fn node_json(part: &ComposerPart) -> Option<Value> {
    if let Some(a) = &part.attachment {
        return Some(object(vec![
            ("type", Value::from("fileChip")),
            (
                "attrs",
                object(vec![
                    ("id", Value::from(a.id.as_ref())),
                    ("name", Value::from(a.name.as_ref())),
                    ("mime", opt(&a.mime)),
                    ("preview", opt(&a.preview)),
                    ("detail", opt(&a.detail)),
                ]),
            ),
        ]));
    }
    if let Some(l) = &part.link {
        return Some(object(vec![
            ("type", Value::from("linkChip")),
            (
                "attrs",
                object(vec![
                    ("url", Value::from(l.url.as_ref())),
                    ("title", opt(&l.title)),
                    ("detail", opt(&l.detail)),
                    ("icon", opt(&l.icon)),
                    ("kind", opt(&l.kind)),
                    ("description", opt(&l.description)),
                    ("fetched", opt(&l.fetched)),
                    ("image", opt(&l.image)),
                    ("preview", Value::Bool(l.preview)),
                    ("resolving", Value::Bool(l.resolving)),
                ]),
            ),
        ]));
    }
    if let Some(q) = &part.quote {
        return Some(object(vec![
            ("type", Value::from("quoteChip")),
            (
                "attrs",
                object(vec![
                    ("id", opt(&q.id)),
                    ("text", Value::from(q.text.as_ref())),
                    ("source", opt(&q.source)),
                ]),
            ),
        ]));
    }
    None
}

/// A link or quote node as a part.
pub(super) fn part_of(node: &Node) -> Option<ComposerPart> {
    match node.ty().name() {
        "fileChip" => Some(ComposerPart::attachment(ComposerAttachment {
            id: attr(node, "id").unwrap_or_default(),
            name: attr(node, "name").unwrap_or_default(),
            mime: attr(node, "mime"),
            preview: attr(node, "preview"),
            detail: attr(node, "detail"),
            upload: None,
        })),
        "linkChip" => Some(ComposerPart {
            link: Some(ComposerLink {
                url: attr(node, "url").unwrap_or_default(),
                title: attr(node, "title"),
                detail: attr(node, "detail"),
                icon: attr(node, "icon"),
                kind: attr(node, "kind"),
                description: attr(node, "description"),
                fetched: attr(node, "fetched"),
                image: attr(node, "image"),
                preview: flag(node, "preview"),
                resolving: flag(node, "resolving"),
            }),
            ..Default::default()
        }),
        "quoteChip" => Some(ComposerPart {
            quote: Some(ComposerQuote {
                id: attr(node, "id"),
                text: attr(node, "text").unwrap_or_default(),
                source: attr(node, "source"),
            }),
            ..Default::default()
        }),
        _ => None,
    }
}

/// A quote as plain text: its lines as a Markdown quote, a blank line after
/// (agentui's `chipText`).
pub(super) fn quote_text(q: &ComposerQuote) -> String {
    let lines: Vec<String> = q.text.split('\n').map(|l| format!("> {l}")).collect();
    format!("{}\n\n", lines.join("\n"))
}

/// A link's host, without "www." (agentui's `hostOf`).
fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host).to_owned()
}

/// A chip's frame: 24 points, its ring the border's (agentui's `Chip`).
pub(super) fn chip_frame(id: String) -> View {
    view()
        .test_id(&format!("editable-chip:{id}"))
        .relative()
        .flex_row()
        .h_6()
        .max_w_64()
        .min_w_0()
        .items_center()
        .gap_1()
        .overflow_hidden()
        .px_2()
        .whitespace_nowrap()
        .inset_ring(px(1.0))
        .text_size(px(crate::theme::number::text_2sm()))
        .line_height(nsh_core::LineHeight::Points(px(24.0)))
        .rounded(px(crate::theme::number::radius_md()))
        .style_with(|s| {
            s.bg(color::muted())
                .text_color(color::foreground())
                .inset_ring_color(color::border())
                .dark(|s| s.bg(color::background()))
        })
}

/// Which chip's card shows (agentui's `ChipCardTarget`): one selected
/// (by the keyboard or a press), else one the pointer rests on.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct CardTarget {
    /// Where its node is.
    pub(super) pos: usize,
    /// Its test id's stem (`editable-chip:{id}`).
    pub(super) id: String,
    pub(super) part: ComposerPart,
    /// Selected, not pointed at.
    pub(super) selected: bool,
}

/// The chips in the text and the one whose card shows: the composer's
/// editor provides it, its node views register their frames in it.
#[derive(Clone, Copy)]
pub(super) struct ChipCards {
    refs: Stored<std::collections::HashMap<String, ElementRef>>,
    pub(super) card: Signal<Option<CardTarget>>,
    timer: Stored<Option<Spawned<()>>>,
}

impl ChipCards {
    pub(super) fn new() -> Self {
        Self {
            refs: stored(Default::default()),
            card: signal(None),
            timer: stored(None),
        }
    }

    fn frame_ref(self, id: &str) -> ElementRef {
        self.refs
            .with(|r| *r.entry(id.to_owned()).or_insert_with(element_ref))
    }

    /// The card follows the selection: a chip selected shows its own, a
    /// selection elsewhere closes a selected one's (agentui's update
    /// listener).
    pub(super) fn follow(self, state: &EditorState) {
        let sel = state.selection();
        let selected = sel.as_node().and_then(|n| {
            let node = n.node();
            let part = part_of(node)?;
            Some(CardTarget {
                pos: sel.from(),
                id: chip_id(node),
                part,
                selected: true,
            })
        });
        let current = self.card.get_untracked();
        match (selected, current) {
            (Some(next), Some(cur)) if cur == next => {}
            (Some(next), _) => self.card.set(Some(next)),
            (None, Some(cur)) if cur.selected => self.card.set(None),
            _ => {}
        }
    }

    /// A blur closes a selected chip's card.
    pub(super) fn blur(self) {
        if self
            .card
            .with_untracked(|c| c.as_ref().is_some_and(|c| c.selected))
        {
            self.card.set(None);
        }
    }

    /// The pointer on a chip (`Some`) or off it: its card after 300 ms, or
    /// gone after 150 (agentui's `hoverChip`); a selected one's stays.
    fn hover(self, target: Option<CardTarget>) {
        if let Some(t) = self.timer.replace(None) {
            t.cancel();
        }
        let delay = if target.is_some() { 300 } else { 150 };
        let card = self.card;
        let t = set_timeout(std::time::Duration::from_millis(delay), move || {
            if card.with_untracked(|c| c.as_ref().is_some_and(|c| c.selected)) {
                return;
            }
            card.set(target);
        });
        self.timer.replace(Some(t));
    }

    fn hold(self) {
        if let Some(t) = self.timer.replace(None) {
            t.cancel();
        }
    }
}

/// A chip node's test id stem: a file's or mention's id, a link's address,
/// a quote's text (the TSX library's).
fn chip_id(node: &Node) -> String {
    let key = match node.ty().name() {
        "linkChip" => "url",
        "quoteChip" => "text",
        _ => "id",
    };
    attr(node, key).map(|s| s.to_string()).unwrap_or_default()
}

/// A chip in the text: its frame, selected as its node is (agentui's
/// `data-selected`: the accent, a ring of the foreground), a press
/// selecting it, the pointer on it showing its card.
pub(super) fn text_chip(cx: &NodeViewCx, id: String) -> View {
    let cards = use_context::<ChipCards>();
    let selected = cx.selected();
    let frame = chip_frame(id.clone()).style_when(
        move || selected.get(),
        |s| {
            s.style_with(|s| {
                s.bg(color::accent())
                    .inset_ring(px(crate::theme::number::line_mark()))
                    .inset_ring_color(color::foreground())
            })
        },
    );
    let Some(cards) = cards else { return frame };
    let session = cx.session.clone();
    let get_pos = cx.get_pos();
    let node = cx.node();
    let target = {
        let get_pos = get_pos.clone();
        let id = id.clone();
        move || {
            let pos = get_pos()?;
            let part = node.with_untracked(part_of)?;
            Some(CardTarget {
                pos,
                id: id.clone(),
                part,
                selected: false,
            })
        }
    };
    let enter = target.clone();
    frame
        .element_ref(&cards.frame_ref(&id))
        .on_press(move || {
            if let Some(pos) = get_pos() {
                let state = session.state();
                let mut tr = state.tr();
                tr.set_selection(nsh_base::rich_editor::state::NodeSelection::create(
                    state.doc(),
                    pos,
                ));
                let _ = session.dispatch(tr);
                session.focus();
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if let Some(t) = enter() {
                cards.hover(Some(t));
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| cards.hover(None))
}

/// What a selected chip says (agentui's `selectedText`): its words, and a
/// picture's detail.
fn chip_words(part: &ComposerPart, labels: &ComposerLabels) -> String {
    if let Some(a) = &part.attachment {
        let mut words = vec![a.name.to_string()];
        if let Some(d) = file_detail(a, labels) {
            words.push(d.to_string());
        } else if a.preview.is_some()
            && let Some(d) = &a.detail
        {
            words.push(d.to_string());
        }
        return words.join(", ");
    }
    if let Some(l) = &part.link {
        let (title, detail) = link_words(l);
        return std::iter::once(title.to_string())
            .chain(detail.map(|d| d.to_string()))
            .collect::<Vec<_>>()
            .join(", ");
    }
    if let Some(q) = &part.quote {
        return format!(
            "{}: {}",
            labels.quote,
            q.text.split_whitespace().collect::<Vec<_>>().join(" ")
        );
    }
    String::new()
}

/// A file chip's detail (agentui's `ChipContent`): why it failed, how far
/// it uploaded, else its detail unless a picture says what it is.
pub(super) fn file_detail(a: &ComposerAttachment, labels: &ComposerLabels) -> Option<SharedString> {
    match &a.upload {
        Some(u) if u.error.is_some() => u.error.clone(),
        Some(u) => match u.progress {
            Some(p) if p < 1.0 => Some(format!("{}%", (p.clamp(0.0, 1.0) * 100.0).round()).into()),
            Some(_) => (a.preview.is_none()).then(|| a.detail.clone()).flatten(),
            None => Some((labels.uploading)(None)),
        },
        None => (a.preview.is_none()).then(|| a.detail.clone()).flatten(),
    }
}

/// A link chip's title and the words after it: its host unless the title
/// starts with it (agentui's).
pub(super) fn link_words(l: &ComposerLink) -> (SharedString, Option<SharedString>) {
    let host = host_of(&l.url);
    let detail = match &l.title {
        Some(t) => l
            .detail
            .clone()
            .or_else(|| (!t.starts_with(&host)).then(|| host.clone().into())),
        None => None,
    };
    let title = l.title.clone().unwrap_or_else(|| {
        l.url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .to_owned()
            .into()
    });
    (title, detail)
}

/// The chip's grey words after its name (agentui's `ChipDetail`).
fn detail_text(words: impl Fn() -> Option<SharedString> + 'static) -> Text {
    let shown = computed(words);
    text(move || shown.get().unwrap_or_default())
        .truncate()
        .min_w_0()
        .flex_shrink(1.0)
        .text_size(px(crate::theme::number::text_xs()))
        .text_color(color::muted_foreground)
        .style_when(move || shown.with(Option::is_none), |s| s.hidden())
}

/// A link's icon: the app's for it (`render_link_icon`), its site's, or a
/// globe.
fn link_icon(
    composer: Option<ComposerCx>,
    link: impl Fn() -> ComposerLink + 'static,
) -> AnyElement {
    let link = computed(link);
    dynamic(move || {
        let l = link.get();
        if let Some(r) = composer.and_then(|c| c.render_link_icon.get()) {
            return view()
                .flex_shrink_0()
                .child(r.render(format!("link-icon:{}", l.url), l))
                .into_element();
        }
        match l.icon {
            Some(src) => image(move || ImageSrc::from(src.to_string()))
                .size_4()
                .flex_shrink_0()
                .rounded(px(crate::theme::number::radius_xs()))
                .into_element(),
            None => glyph_stroked(|| IconName::Globe02, None, "2")
                .size(px(14.0))
                .flex_shrink_0()
                .text_color(color::muted_foreground)
                .into_element(),
        }
    })
    .into_element()
}

/// A link in the text: its icon, title and host (agentui's link chip);
/// while the app resolves it, a spinner and its address.
pub(super) struct LinkView;

impl NodeView for LinkView {
    fn create(&self, cx: &NodeViewCx, node: &Node) -> AnyElement {
        let url = attr(node, "url").unwrap_or_default();
        let composer = use_context::<ComposerCx>();
        let node = cx.node();
        let link = move || node.with(|n| part_of(n).and_then(|p| p.link).unwrap_or_default());
        let resolving = move || node.with(|n| flag(n, "resolving"));
        let words = computed(move || link_words(&link()));
        text_chip(cx, url.to_string())
            .style_when(resolving, |s| {
                s.style_with(|s| s.text_color(color::muted_foreground()))
            })
            .child(dynamic(move || {
                if resolving() {
                    let label = composer
                        .map(|c| c.labels.get().resolving)
                        .unwrap_or_default();
                    view()
                        .role(AccessibilityRole::Progressbar)
                        .optional_label(move || Some(label.clone()))
                        .child(
                            view()
                                .accessibility_elements_hidden(true)
                                .child(crate::ui::spinner::spinner()),
                        )
                        .into_element()
                } else {
                    link_icon(composer, link)
                }
            }))
            .child(
                text(move || {
                    if resolving() {
                        link()
                            .url
                            .trim_start_matches("https://")
                            .trim_start_matches("http://")
                            .to_owned()
                            .into()
                    } else {
                        words.get().0
                    }
                })
                .truncate()
                .min_w_0()
                .flex_shrink(1.0)
                .style_when(move || !resolving(), |s| s.font_weight(FontWeight::MEDIUM)),
            )
            .child(detail_text(
                move || if resolving() { None } else { words.get().1 },
            ))
            .into_element()
    }

    fn update(&self, _node: &Node, _d: &[Decoration]) -> bool {
        true
    }
}

/// A quote in the text: a quote mark and its words on one line.
pub(super) struct QuoteView;

impl NodeView for QuoteView {
    fn create(&self, cx: &NodeViewCx, node: &Node) -> AnyElement {
        let first = attr(node, "text").unwrap_or_default();
        let node = cx.node();
        let line = move || {
            node.with(|n| {
                attr(n, "text")
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        };
        text_chip(cx, first.to_string())
            .child(
                glyph_stroked(|| IconName::QuoteDown, None, "2")
                    .size(px(14.0))
                    .flex_shrink_0()
                    .text_color(color::muted_foreground),
            )
            .child(text(line).truncate().min_w_0().flex_shrink(1.0))
            .into_element()
    }

    fn update(&self, _node: &Node, _d: &[Decoration]) -> bool {
        true
    }
}

/// A file in the text (agentui's `ChipContent`): its picture or icon (an
/// alert when it failed), its name, its detail; uploading, a bar along its
/// foot.
pub(super) struct FileView;

impl NodeView for FileView {
    fn create(&self, cx: &NodeViewCx, node: &Node) -> AnyElement {
        let id = attr(node, "id").unwrap_or_default();
        let composer = use_context::<ComposerCx>();
        let node = cx.node();
        // The value's file of this id: its upload state is the app's.
        let file = computed(move || {
            let own = node.with(|n| part_of(n).and_then(|p| p.attachment).unwrap_or_default());
            composer
                .and_then(|c| {
                    c.value.with(|v| {
                        v.iter()
                            .filter_map(|p| p.attachment.as_ref())
                            .find(|a| a.id == own.id)
                            .cloned()
                    })
                })
                .unwrap_or(own)
        });
        let labels = move || composer.map(|c| c.labels.get()).unwrap_or_default();
        let failed = move || file.with(|a| a.upload.as_ref().is_some_and(|u| u.error.is_some()));
        let progress = move || {
            file.with(|a| match &a.upload {
                Some(u) if u.error.is_none() => u.progress.filter(|p| *p < 1.0),
                _ => None,
            })
        };
        let pictured = move || file.with(|a| a.preview.is_some()) && !failed();
        let image_id = format!("editable-chip:{id}:image");
        text_chip(cx, id.to_string())
            .style_when(pictured, |s| s.ps_1())
            .style_when(failed, |s| {
                s.style_with(|s| s.inset_ring_color(color::foreground().opacity(0.4)))
            })
            .child(dynamic(move || {
                if failed() {
                    glyph_stroked(|| IconName::Alert02, None, "2")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(color::foreground)
                        .into_element()
                } else if let Some(src) = file.with(|a| a.preview.clone()) {
                    image(move || ImageSrc::from(src.to_string()))
                        .test_id(&image_id)
                        .size_4()
                        .flex_shrink_0()
                        .rounded(px(crate::theme::number::radius_xs()))
                        .style_when(move || progress().is_some(), |s| s.opacity(0.5))
                        .into_element()
                } else {
                    let icon = file.with(super::attachments::icon_of);
                    glyph_stroked(move || icon, None, "2")
                        .size(px(14.0))
                        .flex_shrink_0()
                        .text_color(color::muted_foreground)
                        .into_element()
                }
            }))
            .child(
                text(move || file.with(|a| a.name.clone()))
                    .test_id(&format!("editable-chip:{id}:name"))
                    .truncate()
                    .min_w_0()
                    .flex_shrink(1.0)
                    .font_weight(FontWeight::MEDIUM)
                    .style_when(failed, |s| s.min_w_16()),
            )
            .child(
                detail_text(move || file.with(|a| file_detail(a, &labels())))
                    .style_when(failed, |s| {
                        s.style_with(|s| s.text_color(color::foreground()))
                    }),
            )
            .child(
                view()
                    .test_id(&format!("editable-chip:{id}:progress"))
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
            .into_element()
    }

    fn update(&self, _node: &Node, _d: &[Decoration]) -> bool {
        true
    }
}

/// A selected chip's words for a screen reader (agentui's live region: a
/// chip selected by the keyboard has no caret to read it out).
pub(super) fn selected_words(composer: ComposerCx, cards: ChipCards) -> impl IntoElement {
    text(move || {
        cards
            .card
            .with(|c| c.as_ref().filter(|c| c.selected).map(|c| c.part.clone()))
            .map(|part| {
                let labels = composer.labels.get();
                (labels.selected)(chip_words(&part, &labels).into())
            })
            .unwrap_or_default()
    })
    .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
    .absolute()
    .w(px(1.0))
    .h(px(1.0))
    .overflow_hidden()
    .opacity(0.0)
}

/// A card action: a ghost button, 28 points, its icon and words in grey,
/// its key after them (agentui's `action`, `Button variant="ghost"
/// size="sm"`, and its `Kbd`).
fn card_action(
    label: SharedString,
    icon: IconName,
    key: Option<&'static str>,
    press: impl Fn() + 'static,
) -> AnyElement {
    let words = label.clone();
    let b = nsh_base::button()
        .accessibility_label(move || Some(label.clone()))
        .focusable(false)
        .relative()
        .h_7()
        .flex_row()
        .items_center()
        .gap_1()
        .px_2()
        .rounded(px(crate::theme::number::radius_md()))
        .text_size(px(crate::theme::number::text_xs()))
        .text_color(color::muted_foreground)
        .hover(|s| s.style_with(|s| s.bg(color::accent()).text_color(color::foreground())))
        .on_press(press)
        .child(glyph_stroked(move || icon, None, "2").size(px(14.0)))
        .child(text(words));
    match key {
        Some(k) => b
            .child(
                view()
                    .ms(px(2.0))
                    .h_4()
                    .min_w_4()
                    .px_1()
                    .items_center()
                    .justify_center()
                    .inset_ring(px(1.0))
                    .rounded(px(crate::theme::number::radius_sm()))
                    .style_with(|s| s.inset_ring_color(color::border()))
                    .accessibility_elements_hidden(true)
                    .child(
                        text(k)
                            .text_size(px(crate::theme::number::text_2xs()))
                            .text_color(color::subtle_foreground),
                    ),
            )
            .into_element(),
        None => b.into_element(),
    }
}

/// The card of the chip `cards` names (agentui's `ChipCard`), over it, its
/// start on the chip's: a quote's words, a file's picture, name, detail
/// and error, a link's site, title and summary; then its actions.
pub(super) fn card(composer: ComposerCx, cards: ChipCards) -> impl IntoElement {
    let target = computed(move || {
        cards
            .card
            .with(|c| c.as_ref().map(|c| (c.id.clone(), c.part.mention.is_none())))
    });
    dynamic(move || {
        let Some((id, shown)) = target.get() else {
            return view().hidden().into_element();
        };
        if !shown {
            return view().hidden().into_element();
        }
        let anchor = cards.frame_ref(&id);
        let part = move || {
            cards
                .card
                .with(|c| c.as_ref().map(|c| c.part.clone()))
                .unwrap_or_default()
        };
        let pos = move || cards.card.with(|c| c.as_ref().map(|c| c.pos));
        let labels = move || composer.labels.get();
        let session = move || composer.session.with(|s| s.clone());
        let close = move || cards.card.set(None);
        let remove = move || {
            if let (Some(s), Some(at)) = (session(), pos()) {
                let state = s.state();
                let mut tr = state.tr();
                if let Some(node) = state.doc().node_at(at)
                    && tr.delete(at, at + node.node_size()).is_ok()
                {
                    let _ = s.dispatch(tr);
                }
                close();
                s.focus();
            }
        };
        let show_as_url = move || {
            if let (Some(s), Some(at), Some(l)) = (session(), pos(), part().link) {
                let state = s.state();
                let mut tr = state.tr();
                if let Some(node) = state.doc().node_at(at) {
                    tr.insert_text(&l.url, Some(at), Some(at + node.node_size()));
                    let _ = s.dispatch(tr);
                }
                close();
                s.focus();
            }
        };
        let p = untracked(part);
        let file = p.attachment.clone();
        let failed = file
            .as_ref()
            .and_then(|_| untracked(|| current_file(composer, &p)))
            .and_then(|a| a.upload.and_then(|u| u.error));
        let retries = failed.is_some() && untracked(|| composer.retries_attachments.get());
        let width = if file.is_some() {
            if retries { 320.0 } else { 256.0 }
        } else {
            336.0
        };
        let body: AnyElement =
            if let Some(q) = p.quote.clone() {
                view()
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .px_3()
                            .pt_3()
                            .pb_2()
                            .text_size(px(crate::theme::number::text_xs()))
                            .text_color(color::muted_foreground)
                            .child(glyph_stroked(|| IconName::QuoteDown, None, "2").size(px(14.0)))
                            .child(text(move || labels().quote))
                            .child(text("·").style_when(
                                {
                                    let none = q.source.is_none();
                                    move || none
                                },
                                |s| s.hidden(),
                            ))
                            .child(text(q.source.clone().unwrap_or_default())),
                    )
                    .child(scroll().max_h_40().px_3().pb_2().child(
                        text(q.text.clone()).text_size(px(crate::theme::number::text_2sm())),
                    ))
                    .into_element()
            } else if let Some(a) = file.clone() {
                let picture = a
                    .preview
                    .clone()
                    .filter(|_| a.mime.as_deref().is_some_and(|m| m.starts_with("image/")));
                view()
                    .child(match picture {
                        Some(src) => image(move || ImageSrc::from(src.to_string()))
                            .h_40()
                            .w_full()
                            .bg(color::muted)
                            .into_element(),
                        None => view().hidden().into_element(),
                    })
                    .child(
                        view()
                            .flex_row()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_3()
                            .pt_3()
                            .pb_2()
                            .text_size(px(crate::theme::number::text_2sm()))
                            .child(text(a.name.clone()).truncate())
                            .child(match a.detail.clone() {
                                Some(d) => text(d)
                                    .flex_shrink_0()
                                    .text_size(px(crate::theme::number::text_xs()))
                                    .text_color(color::subtle_foreground)
                                    .into_element(),
                                None => view().hidden().into_element(),
                            }),
                    )
                    .child(match failed.clone() {
                        Some(e) => view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .px_3()
                            .pb_2()
                            .text_size(px(crate::theme::number::text_xs()))
                            .child(
                                glyph_stroked(|| IconName::Alert02, None, "2")
                                    .size(px(14.0))
                                    .flex_shrink_0(),
                            )
                            .child(text(e))
                            .into_element(),
                        None => view().hidden().into_element(),
                    })
                    .into_element()
            } else {
                let l = p.link.clone().unwrap_or_default();
                let host = host_of(&l.url);
                let line = match &l.fetched {
                    Some(t) => format!("{host} · {}", (labels().fetched)(t.clone())),
                    None => host,
                };
                let lk = l.clone();
                let inner = view()
                    .test_id(&format!("link-card:{}", l.url))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .text_size(px(crate::theme::number::text_xs()))
                            .text_color(color::muted_foreground)
                            .child(link_icon(Some(composer), move || lk.clone()))
                            .child(text(line).truncate()),
                    )
                    .child(
                        text(l.title.clone().unwrap_or_else(|| l.url.clone()))
                            .mt_1()
                            .text_size(px(crate::theme::number::text_sm()))
                            .line_height(nsh_core::LineHeight::Points(px(20.0)))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(match l.description.clone() {
                        Some(d) => text(d)
                            .mt_0p5()
                            .number_of_lines(2)
                            .text_size(px(crate::theme::number::text_xs()))
                            .text_color(color::muted_foreground)
                            .into_element(),
                        None => view().hidden().into_element(),
                    });
                let card_image = l.image.clone();
                view()
                    .child(match card_image {
                        Some(src) => image(move || ImageSrc::from(src.to_string()))
                            .test_id(&format!("link-card:{}:image", l.url))
                            .h_32()
                            .w_full()
                            .bg(color::muted)
                            .into_element(),
                        None => view().hidden().into_element(),
                    })
                    .child(view().px_3().pt_3().pb_2().child(inner))
                    .into_element()
            };
        let mut actions = view()
            .flex_row()
            .gap_0p5()
            .border_t_1()
            .border_color(color::border)
            .px_1()
            .py_1();
        if let Some(l) = p.link.clone() {
            let opens_in_app = untracked(|| composer.opens_links.get());
            let words = untracked(labels).open;
            let url = l.url.clone();
            actions = actions
                .child(
                    nsh_base::link()
                        .href(Some(url.clone()))
                        .open_with(if opens_in_app {
                            nsh_base::LinkOpenWith::App
                        } else {
                            nsh_base::LinkOpenWith::System
                        })
                        .accessibility_label(Some(words.clone()))
                        .on_press(move || {
                            if opens_in_app {
                                let f = composer.open_link.with(|f| f.clone());
                                f(l.clone());
                            }
                        })
                        .relative()
                        .h_7()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .rounded(px(crate::theme::number::radius_md()))
                        .text_size(px(crate::theme::number::text_xs()))
                        .text_color(color::muted_foreground)
                        .hover(|s| {
                            s.style_with(|s| s.bg(color::accent()).text_color(color::foreground()))
                        })
                        .child(glyph_stroked(|| IconName::LinkSquare02, None, "2").size(px(14.0)))
                        .child(text(words)),
                )
                .child(card_action(
                    untracked(labels).show_as_url,
                    IconName::Link01,
                    None,
                    show_as_url,
                ));
        } else if let Some(q) = p.quote.clone() {
            if untracked(|| composer.opens_quotes.get()) {
                actions = actions.child(card_action(
                    untracked(labels).open,
                    IconName::ArrowExpand01,
                    Some("↵"),
                    move || {
                        let f = composer.open_quote.with(|f| f.clone());
                        f(q.clone());
                        close();
                    },
                ));
            }
        } else if let Some(a) = file.clone() {
            if untracked(|| composer.opens_attachments.get()) {
                let id = a.id.clone();
                actions = actions.child(card_action(
                    untracked(labels).open,
                    IconName::ArrowExpand01,
                    Some("↵"),
                    move || {
                        let f = composer.open_attachment.with(|f| f.clone());
                        f(id.clone());
                        close();
                    },
                ));
            }
            if retries {
                let id = a.id.clone();
                actions = actions.child(card_action(
                    untracked(labels).retry,
                    IconName::Refresh,
                    None,
                    move || {
                        let f = composer.retry_attachment.with(|f| f.clone());
                        f(id.clone());
                    },
                ));
            }
        }
        actions = actions.child(card_action(
            untracked(labels).remove,
            IconName::Cancel01,
            (p.link.is_none()).then_some("⌫"),
            remove,
        ));
        overlay()
            .anchor(&anchor)
            .placement(Placement::Top)
            .align(Align::Start)
            .offset(px(8.0))
            .child(
                view()
                    .w(px(width))
                    .max_w(relative(1.0))
                    .overflow_hidden()
                    .rounded(px(crate::theme::number::radius_lg()))
                    .bg(color::popover)
                    .text_color(color::popover_foreground)
                    .shadow_lg()
                    .on_mouse_enter(move |_: &MouseEvent| cards.hold())
                    .on_mouse_leave(move |_: &MouseEvent| cards.hover(None))
                    .child(body)
                    .child(actions),
            )
            .into_element()
    })
}

/// The value's file for a chip's: its upload state is the app's.
fn current_file(composer: ComposerCx, part: &ComposerPart) -> Option<ComposerAttachment> {
    let id = &part.attachment.as_ref()?.id;
    composer.value.with(|v| {
        v.iter()
            .filter_map(|p| p.attachment.as_ref())
            .find(|a| &a.id == id)
            .cloned()
    })
}

//! PdfViewer: agentui's `src/components/pdf-viewer.tsx`, written by hand
//!: a PDF to read in a
//! ViewerFrame. With the app's `pages` (rendered as it likes): the pages'
//! rail, the pages one under another, going from page to page, zoom, and a
//! find bar. With only a `src`: the platform's own PDF viewer in a web
//! view, told the page and zoom. agentui finds in the pages' text layer
//! (the DOM's text) and marks it with CSS highlights; an nsh page's content
//! is the app's own views, which nothing can search, so a page gives its
//! text (`text`, port-only) to find in, and a page with no content of its
//! own shows that text, its matches marked.
// tsx2rs-override: src/components/pdf-viewer.tsx#PdfViewer
// source-sha256: 58cc6b6b0b16e4ee54688885be129ffdabc703d29837af88253d26851b5eef85
// source-rev: 00d0a93

use nsh_core::{LineHeight, element::WebNavigation, keymap::When, prelude::*};

use crate::scroll::scroll;
use crate::{
    components::viewer::{
        ViewerLabels, ViewerPathSegment, viewer_find, viewer_frame, viewer_status_value,
        viewer_tool, viewer_zoom,
    },
    func::Func,
    node::{Content, Node, Nodes},
    theme::{color, number},
    ui::icon::{IconName, glyph_stroked},
    viewers::zoom::next_zoom,
};

/// A page as the app rendered it, at its size at 100% (agentui's `PdfPage`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct PdfPage {
    /// Its content: the app's rendering (a TSX app's JSX comes back through
    /// `render_part`).
    pub content: Option<Content>,
    /// Its small picture in the pages' rail; by default a blank page.
    pub thumbnail: Option<Content>,
    /// Its width at 100%, in points.
    pub width: f64,
    /// Its height at 100%, in points.
    pub height: f64,
    /// Its text, for the find bar (port-only: agentui reads the page's
    /// text layer); shown, its matches marked, where it has no content.
    pub text: Option<SharedString>,
}

/// What a PDF viewer asks its `render_part` for: a page's node given with no
/// Rust form (a TSX app's JSX).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct PdfPart {
    /// The page's index, from 0.
    pub index: f64,
    /// `"content"` or `"thumbnail"`.
    pub part: SharedString,
}

/// "2 / 12", or "Page 2 of 12": the page and the count, if known.
pub type SayPdfPage = dyn Fn(f64, Option<f64>) -> SharedString;
/// "2 of 5": the current match and the count.
pub type SayPdfMatches = dyn Fn(f64, f64) -> SharedString;
/// "12 pages".
pub type SayPdfCount = dyn Fn(f64) -> SharedString;

/// agentui's `PdfViewerLabels`: each agentui's default unless given.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct PdfViewerLabels {
    /// "Find".
    #[prop(default = PdfViewerLabels::default().find)]
    pub find: SharedString,
    /// "Previous match".
    #[prop(default = PdfViewerLabels::default().previous_match)]
    pub previous_match: SharedString,
    /// "Next match".
    #[prop(default = PdfViewerLabels::default().next_match)]
    pub next_match: SharedString,
    /// "Close find".
    #[prop(default = PdfViewerLabels::default().close_find)]
    pub close_find: SharedString,
    /// "2 of 5".
    #[prop(default = PdfViewerLabels::default().matches)]
    pub matches: Func<SayPdfMatches>,
    /// "No matches".
    #[prop(default = PdfViewerLabels::default().no_matches)]
    pub no_matches: SharedString,
    /// "Previous page".
    #[prop(default = PdfViewerLabels::default().previous_page)]
    pub previous_page: SharedString,
    /// "Next page".
    #[prop(default = PdfViewerLabels::default().next_page)]
    pub next_page: SharedString,
    /// "2 / 12".
    #[prop(default = PdfViewerLabels::default().page)]
    pub page: Func<SayPdfPage>,
    /// "Page 2 of 12", for a screen reader.
    #[prop(default = PdfViewerLabels::default().page_name)]
    pub page_name: Func<SayPdfPage>,
    /// "Pages": the rail.
    #[prop(default = PdfViewerLabels::default().pages)]
    pub pages: SharedString,
    /// The facts' "12 pages".
    #[prop(default = PdfViewerLabels::default().page_count)]
    pub page_count: Func<SayPdfCount>,
}

impl Default for PdfViewerLabels {
    fn default() -> Self {
        use std::rc::Rc;
        Self {
            find: "Find".into(),
            previous_match: "Previous match".into(),
            next_match: "Next match".into(),
            close_find: "Close find".into(),
            matches: Func(Rc::new(|current: f64, total: f64| {
                SharedString::from(format!("{current} of {total}"))
            })),
            no_matches: "No matches".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page: Func(Rc::new(|page: f64, count: Option<f64>| {
                SharedString::from(match count {
                    Some(c) if c > 0.0 => format!("{page} / {c}"),
                    _ => format!("{page}"),
                })
            })),
            page_name: Func(Rc::new(|page: f64, count: Option<f64>| {
                SharedString::from(match count {
                    Some(c) if c > 0.0 => format!("Page {page} of {c}"),
                    _ => format!("Page {page}"),
                })
            })),
            pages: "Pages".into(),
            page_count: Func(Rc::new(|n: f64| {
                SharedString::from(format!("{n} {}", if n == 1.0 { "page" } else { "pages" }))
            })),
        }
    }
}

/// The props of [`PdfViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PdfViewerProps {
    /// Caller-supplied page and find formatters.
    pub format_labels: Prop<Option<crate::func::FormatLabels>>,
    /// agentui's `src`: the file, for the platform's viewer where the app has
    /// no `pages`.
    pub src: Prop<Option<SharedString>>,
    /// agentui's `pages`.
    pub pages: Prop<Option<Vec<PdfPage>>>,
    /// agentui's `pageCount`: how many pages, if the app knows.
    pub page_count: Prop<Option<f64>>,
    /// agentui's `page`: the page shown, from 1; the app's to keep.
    pub page: Prop<Option<f64>>,
    /// agentui's `details`: facts after its own.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// agentui's `labels`, its own words.
    #[prop(default)]
    pub labels: Prop<PdfViewerLabels>,
    /// agentui's `labels`, its frame's words.
    #[prop(default)]
    pub frame_labels: Prop<ViewerLabels>,
    /// Renders a page's node given with no Rust form (a TSX app's JSX).
    pub render_part: Prop<Option<Renderer<PdfPart>>>,
    /// agentui's `icon` (a PDF's).
    pub icon: Prop<Option<Slot>>,
    /// The frame's `menu`.
    pub menu: Prop<Option<Slot>>,
    /// The frame's `actions`.
    pub actions: Prop<Option<Slot>>,
    /// The frame's `start`.
    pub start: Prop<Option<Slot>>,
    /// The frame's `name`.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The frame's `path`.
    #[prop(default)]
    pub path: Prop<Vec<ViewerPathSegment>>,
    /// The frame's `download` URL.
    pub download: Prop<Option<SharedString>>,
    /// The frame's Back (`onBack` given).
    #[prop(default)]
    pub has_back: Prop<bool>,
    /// The frame's Forward (`onForward` given).
    #[prop(default)]
    pub has_forward: Prop<bool>,
    /// The frame's Download (`onDownload` given).
    #[prop(default)]
    pub has_download: Prop<bool>,
    /// The frame's Add to chat (`onAddToChat` given).
    #[prop(default)]
    pub has_add_to_chat: Prop<bool>,
    /// agentui's `className`, on the frame.
    pub class: Prop<Option<SharedString>>,
}

/// The events of a [`PdfViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PdfViewerEvent {
    /// `onPageChange`: from 1.
    #[args(page)]
    PageChange(f64),
    /// The platform's viewer loaded the file (port-only).
    Load,
    /// The frame's Back.
    Back,
    /// The frame's Forward.
    Forward,
    /// The frame's Download.
    Download,
    /// The frame's Add to chat.
    AddToChat,
    /// The frame's path segment picked.
    #[args(index)]
    SelectSegment(f64),
}

/// The pages' gap and padding, in points (agentui's `gap`).
const GAP: f32 = 16.0;

/// agentui's ink of a page (pages are white in either theme): its matches
/// tinted by it, the current one darker.
fn page_ink(share: f32) -> AdaptiveColor {
    AdaptiveColor::from(Hsla::from(Rgba {
        r: 0.094,
        g: 0.094,
        b: 0.106,
        a: share,
    }))
}

/// Context provided to app-rendered [`PdfPage::content`] views so they can
/// react to active find queries inside [`PdfViewer`].
///
/// Note: `nsh-core 0.8.1` (`element/element_ref.rs:215-654`) provides subtree
/// `text_content()` extraction (which [`PdfViewer`] uses to find and jump to
/// matches in app page views), but has no DOM `Range` / CSS Custom Highlight
/// API for painting inline highlights over arbitrary opaque child subtrees.
#[derive(Clone, Copy)]
pub struct PdfFindContext {
    /// Current find query (empty when find is closed).
    pub query: Signal<SharedString>,
    /// Zero-based page index of this page view.
    pub page_index: usize,
    /// Zero-based page index containing the active find match, if any.
    pub current_match_page: Memo<Option<usize>>,
}

/// Where `query` is in the pages' texts (using `extracted` fallback text read
/// from app page views via `ElementRef::text_content()` when `page.text` is
/// omitted): `(page, start, end)`, in order.
pub(crate) fn page_matches_with(
    pages: &[PdfPage],
    extracted: &[SharedString],
    query: &str,
) -> Vec<(usize, usize, usize)> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    pages
        .iter()
        .enumerate()
        .flat_map(|(i, p)| {
            let source = p
                .text
                .as_deref()
                .or_else(|| match &p.content {
                    Some(Content::Text(value)) => Some(value.as_str()),
                    _ => None,
                })
                .or_else(|| extracted.get(i).map(SharedString::as_str))
                .unwrap_or("");
            crate::components::conversation_find::text_matches(source, query.trim())
                .into_iter()
                .map(move |(a, b)| (i, a, b))
        })
        .collect()
}

/// The platform's viewer's address: the file, told the page and zoom.
pub(crate) fn address(src: &str, page: f64, scale: f64) -> String {
    format!(
        "{src}#page={page}&zoom={}&toolbar=0&navpanes=0",
        (scale * 100.0).round()
    )
}

/// An inline PDF (`data:application/pdf;base64,…`) in a page of its own:
/// a web view shows a document it is given, not a data address.
pub(crate) fn inline_document(src: &str) -> Option<String> {
    let body = src.strip_prefix("data:application/pdf;base64,")?;
    if !body.bytes().all(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'\n' | b'\r' | b' ')
    }) {
        return None;
    }
    Some(format!(
        "<!doctype html><html><head><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"></head><body style=\"margin:0;height:100vh\"><embed type=\"application/pdf\" width=\"100%\" height=\"100%\" src=\"{src}\"></body></html>"
    ))
}

/// agentui's `PdfViewer`: a PDF to read.
#[component]
pub fn PdfViewer(props: PdfViewerProps, cx: Scope<PdfViewerEvent>) -> impl IntoElement {
    let p = props;
    let updates = crate::func::LabelUpdates::new();
    let localized = computed(move || {
        let mut labels = p.labels.get();
        if let Some(formats) = p.format_labels.get() {
            for (name, field) in [
                ("page", &mut labels.page),
                ("pageName", &mut labels.page_name),
            ] {
                if let Some(format) = formats.formatter(updates, name) {
                    let default = field.clone();
                    *field = Func(std::rc::Rc::new(move |page: f64, count: Option<f64>| {
                        format(
                            page.to_string(),
                            count.map(|value| value.to_string()).unwrap_or_default(),
                            default(page, count),
                        )
                    }));
                }
            }
            if let Some(format) = formats.formatter(updates, "matches") {
                let default = labels.matches;
                labels.matches = Func(std::rc::Rc::new(move |current: f64, total: f64| {
                    format(
                        current.to_string(),
                        total.to_string(),
                        default(current, total),
                    )
                }));
            }
            if let Some(format) = formats.formatter(updates, "pageCount") {
                let default = labels.page_count;
                labels.page_count = Func(std::rc::Rc::new(move |count: f64| {
                    format(count.to_string(), String::new(), default(count))
                }));
            }
        }
        labels
    });
    let labels = move || localized.get();
    let has_pages = computed(move || p.pages.with(Option::is_some));
    let pages_len = computed(move || p.pages.with(|ps| ps.as_ref().map(Vec::len)));
    let count = move || {
        pages_len
            .get()
            .map(|n| n as f64)
            .or_else(|| p.page_count.get())
    };
    let own_page = signal(1.0f64);
    let page = move || p.page.get().unwrap_or_else(|| own_page.get());
    // "fit" (None) or a scale.
    let zoom = signal(if untracked(|| has_pages.get()) {
        None
    } else {
        Some(1.0f64)
    });
    let room = signal(0.0f32);
    let widest = computed(move || {
        p.pages
            .with(|ps| ps.iter().flatten().map(|x| x.width).fold(0.0f64, f64::max))
    });
    let scale = computed(move || {
        let fitted = if widest.get() > 0.0 && room.get() > 0.0 {
            ((f64::from(room.get()) - f64::from(GAP) * 2.0) / widest.get()).clamp(0.1, 1.0)
        } else {
            1.0
        };
        zoom.get().unwrap_or(fitted)
    });
    let set_page = move |next: f64| {
        own_page.set(next);
        cx.emit(PdfViewerEvent::PageChange(next));
    };

    // Where each page starts in the scroll, at this scale.
    let tops = computed(move || {
        let s = scale.get() as f32;
        let mut at = GAP + 4.0;
        p.pages.with(|ps| {
            ps.iter()
                .flatten()
                .map(|x| {
                    let top = at;
                    at += x.height as f32 * s + GAP;
                    top
                })
                .collect::<Vec<_>>()
        })
    });
    let scroller = element_ref();
    let going = stored(false);
    let go_to = move |next: f64| {
        let target = next.max(1.0).min(untracked(count).unwrap_or(next));
        set_page(target);
        let top = tops.with_untracked(|t| t.get(target as usize - 1).copied());
        if let Some(top) = top {
            going.replace(true);
            scroller.scroll_to(point(px(0.0), px((top - GAP).max(0.0))), false);
            request_animation_frame(move |_| {
                going.replace(false);
            });
        }
    };

    // Find, in the pages' texts (plus text extracted from app page views via
    // `ElementRef::text_content()` when `page.text` is omitted).
    let finding = signal(false);
    let query = signal(SharedString::default());
    let hit = signal(0i64);
    let extracted_texts = signal(Vec::<SharedString>::new());
    let matches = computed(move || {
        let q = query.get();
        if !finding.get() {
            return Vec::new();
        }
        p.pages.with(|ps| {
            extracted_texts.with(|ext| page_matches_with(ps.as_deref().unwrap_or(&[]), ext, &q))
        })
    });
    let current = computed(move || {
        let n = matches.with(Vec::len) as i64;
        if n == 0 {
            None
        } else {
            Some((hit.get().rem_euclid(n)) as usize)
        }
    });
    let current_match_page = computed(move || {
        let at = current.get()?;
        matches.with(|m| m.get(at).map(|x| x.0))
    });
    // In view: the current match's page.
    effect(move || {
        let Some(at) = current.get() else { return };
        let page_of = matches.with(|m| m.get(at).map(|x| x.0));
        if let Some(i) = page_of {
            untracked(|| go_to(i as f64 + 1.0));
        }
    });
    let open_find = move || finding.set(true);
    let close_find = move || {
        finding.set(false);
        scroller.focus();
        // Let the field and its match controls unmount before resetting
        // their input. A new find session may already have opened.
        nsh_core::element::after_render(move || {
            if finding.try_get() == Some(false) {
                query.set(SharedString::default());
            }
        });
    };

    // Keys: Cmd or Ctrl+F while the focus is in it; + − 0 on the pages.
    let root = element_ref();
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            };
            on_key_with("cmd+f", keys, move |_| open_find());
            on_key_with("ctrl+f", keys, move |_| open_find());
        });
    });
    let on_pages = signal(false);
    effect(move || {
        if !on_pages.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            let step =
                move |by: f64| zoom.set(Some(next_zoom(scale.get_untracked(), by, 0.1, 4.0)));
            on_key_with("plus", keys, move |_| step(1.0));
            on_key_with("=", keys, move |_| step(1.0));
            on_key_with("-", keys, move |_| step(-1.0));
            on_key_with("0", keys, move |_| {
                if has_pages.get_untracked() {
                    zoom.set(None);
                }
            });
        });
    });

    let part =
        move |index: usize, name: &'static str, content: &Option<Content>| -> Option<AnyElement> {
            match content {
                Some(Content::None) => p.render_part.get().map(|r| {
                    r.render(
                        format!("{index}:{name}"),
                        PdfPart {
                            index: index as f64,
                            part: name.into(),
                        },
                    )
                    .into_element()
                }),
                Some(c) => Some(c.place()),
                None => None,
            }
        };

    // A page's text with its matches marked, the current one darker.
    let page_text = move |index: usize| {
        dynamic(move || {
            let text_of = p.pages.with(|ps| {
                ps.as_ref()
                    .and_then(|ps| ps.get(index))
                    .and_then(|page| {
                        page.text
                            .clone()
                            .or_else(|| page.content.as_ref().map(Content::text))
                    })
                    .unwrap_or_default()
            });
            let marks: Vec<(usize, usize, bool)> = matches.with(|m| {
                let cur = current.get();
                m.iter()
                    .enumerate()
                    .filter(|(_, x)| x.0 == index)
                    .map(|(n, x)| (x.1, x.2, Some(n) == cur))
                    .collect()
            });
            let mut out = text("")
                .test_id(&format!("pdf-text:{index}"))
                .style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                });
            let mut at = 0;
            for (a, b, now) in marks {
                if a > at {
                    out = out.child(text(SharedString::from(text_of[at..a].to_owned())));
                }
                out = out.child(
                    text(SharedString::from(text_of[a..b].to_owned()))
                        .style_with(move |s| s.bg(page_ink(if now { 0.3 } else { 0.14 }))),
                );
                at = b;
            }
            if at < text_of.len() {
                out = out.child(text(SharedString::from(text_of[at..].to_owned())));
            }
            let custom = p.pages.with(|pages| {
                pages
                    .as_ref()
                    .and_then(|pages| pages.get(index))
                    .is_some_and(|page| page.content.is_some())
            });
            view()
                .style_with(move |style| if custom { style } else { style.p_8() })
                .child(out)
                .into_element()
        })
    };

    let page_view = move |index: usize| {
        let size = move || {
            p.pages.with(|ps| {
                ps.as_ref()
                    .and_then(|ps| ps.get(index))
                    .map_or((0.0, 0.0), |x| (x.width, x.height))
            })
        };
        let mode = computed(move || {
            p.pages.with(|ps| {
                ps.as_ref()
                    .and_then(|ps| ps.get(index))
                    .map_or((None, false), |page| {
                        let inline = match &page.content {
                            Some(Content::Text(value)) => {
                                page.text.as_ref().is_none_or(|text| text == value)
                            }
                            _ => false,
                        };
                        (page.content.clone(), inline)
                    })
            })
        });
        let inner = dynamic(move || {
            let (content, inline) = mode.get();
            let page_content_ref = element_ref();
            let custom = if inline {
                None
            } else {
                part(index, "content", &content)
            };
            match custom {
                Some(e) => {
                    // Extract rendered text from app-supplied page views on layout
                    // (and when find opens) so Find counts matches and jumps to
                    // matching pages even when `page.text` was not provided.
                    effect(move || {
                        let needs = p.pages.with(|ps| {
                            ps.as_ref()
                                .and_then(|ps| ps.get(index))
                                .is_some_and(|pg| pg.text.is_none())
                        });
                        let _ = finding.get();
                        if !needs {
                            return;
                        }
                        let r = page_content_ref;
                        spawn(async move {
                            let found = r.text_content().await;
                            extracted_texts.update(|list| {
                                if list.len() <= index {
                                    list.resize(index + 1, SharedString::default());
                                }
                                if list[index].as_str() != found.as_str() {
                                    list[index] = SharedString::from(found);
                                }
                            });
                        });
                    });
                    crate::node::provided(
                        move || {
                            provide_context(PdfFindContext {
                                query,
                                page_index: index,
                                current_match_page,
                            });
                        },
                        move || {
                            view()
                                .element_ref(&page_content_ref)
                                .w_full()
                                .h_full()
                                .child(e)
                        },
                    )
                }
                None => page_text(index),
            }
        });
        let page_match_count = computed(move || {
            if !mode.with(|(content, inline)| content.is_some() && !*inline) || !finding.get() {
                return 0usize;
            }
            matches.with(|m| m.iter().filter(|x| x.0 == index).count())
        });
        view()
            .test_id(&format!("pdf-page:{index}"))
            .role(AccessibilityRole::Region)
            .label(move || (labels().page_name)(index as f64 + 1.0, count()))
            .relative()
            .flex_shrink_0()
            .overflow_hidden()
            .style_with(move |s| {
                let (w, h) = size();
                let k = scale.get();
                let s = s
                    .w(px((w * k) as f32))
                    .h(px((h * k) as f32))
                    .rounded(px(number::radius_xs()))
                    .bg(Hsla::white())
                    .text_color(page_ink(1.0))
                    .shadow(crate::theme::shadow::FLOAT.layers());
                if page_match_count.get() > 0 {
                    let active = current_match_page.get() == Some(index);
                    s.ring(px(if active { 2.0 } else { 1.0 }))
                        .ring_color(page_ink(if active { 0.45 } else { 0.2 }))
                } else {
                    s
                }
            })
            .child(
                view()
                    .origin_top_left()
                    .style_with(move |s| {
                        let (w, h) = size();
                        s.w(px(w as f32)).h(px(h as f32)).scale(scale.get() as f32)
                    })
                    .child(inner),
            )
            .child(when(
                move || page_match_count.get() > 0,
                move || {
                    view()
                        .test_id(&format!("pdf-page-matches:{index}"))
                        .accessible(false)
                        .pointer_events(PointerEvents::None)
                        .absolute()
                        .top_2()
                        .right_2()
                        .rounded_full()
                        .px_2()
                        .py_0p5()
                        .style_with(move |s| {
                            let active = current_match_page.get() == Some(index);
                            s.bg(page_ink(if active { 0.3 } else { 0.14 }))
                                .text_color(page_ink(1.0))
                                .text_size(px(number::text_2xs()))
                                .line_height(LineHeight::Points(px(number::leading_2xs())))
                        })
                        .child(text(move || format!("{}", page_match_count.get())))
                },
            ))
    };

    let rail = move || {
        view()
            .role(AccessibilityRole::Navigation)
            .label(move || labels().pages)
            .test_id("pdf-viewer-rail")
            .w(px(84.0))
            .flex_shrink_0()
            .border_r(px(1.0))
            .style_with(|s| s.border_color(color::border()))
            .child(
                scroll()
                    .flex_1()
                    .child(view().items_center().gap_3().py_3().child(each(
                        move || (0..pages_len.get().unwrap_or(0)).collect::<Vec<_>>(),
                        |i| *i,
                        move |i: ReadSignal<usize>, _| {
                            let index = i.get_untracked();
                            let current = move || page() as usize == index + 1;
                            let thumb = untracked(|| {
                                p.pages.with(|ps| {
                                    ps.as_ref()
                                        .and_then(|ps| ps.get(index))
                                        .map(|x| (x.thumbnail.clone(), x.width, x.height))
                                })
                            });
                            let (thumbnail, w, h) = thumb.unwrap_or((None, 1.0, 1.0));
                            crate::press::press_button()
                                .accessibility_label(move || {
                                    Some((labels().page_name)(index as f64 + 1.0, count()))
                                })
                                .selected(current)
                                .on_press(move || go_to(index as f64 + 1.0))
                                .group()
                                .items_center()
                                .gap_1()
                                .rounded(px(number::radius_sm()))
                                .outline_none()
                                .style_with(move |s| {
                                    let s = s
                                        .text_size(px(number::text_2xs()))
                                        .line_height(LineHeight::Points(px(number::leading_2xs())));
                                    if current() {
                                        s.text_color(color::foreground())
                                    } else {
                                        s.text_color(color::muted_foreground())
                                    }
                                })
                                .child(
                                    view()
                                        .w(px(52.0))
                                        .aspect_ratio((w / h.max(1.0)) as f32)
                                        .overflow_hidden()
                                        .accessible(false)
                                        .style_with(move |s| {
                                            let s = s
                                                .rounded(px(number::radius_xs()))
                                                .bg(Hsla::white())
                                                .ring(px(1.0))
                                                .ring_color(color::border());
                                            if current() {
                                                s.outline(px(2.0))
                                                    .outline_offset(px(2.0))
                                                    .outline_color(color::foreground())
                                            } else {
                                                s
                                            }
                                        })
                                        .group_focus_visible(|s| {
                                            s.ring(px(3.0)).ring_color(color::ring().opacity(0.5))
                                        })
                                        .child(part(index, "thumbnail", &thumbnail)),
                                )
                                .child(text(format!("{}", index + 1)).accessible(false))
                        },
                    ))),
            )
    };

    let pages_view = move || {
        view()
            .flex_row()
            .flex_1()
            .min_h_0()
            .style_with(|s| {
                s.bg(color::muted().opacity(0.5))
                    .dark(|s| s.bg(color::background()))
            })
            // The rail where there is room for it (agentui's `@lg`, 32rem).
            .child(when(
                move || pages_len.get().unwrap_or(0) > 1 && room.get() + 84.0 >= 512.0,
                rail,
            ))
            .child(
                view()
                    .relative()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    // The pages end at its edges (a scroll in a scroll).
                    .overflow_hidden()
                    .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
                    .child(
                        scroll()
                            .test_id("pdf-pages")
                            .element_ref(&scroller)
                            // agentui's `role="document"`: nsh's nearest is a region.
                            .role(AccessibilityRole::Region)
                            .label(move || p.name.get())
                            .focusable(true)
                            .outline_none()
                            .flex_1()
                            .min_h_0()
                            .focus_visible(|s| {
                                s.ring(px(3.0)).ring_color(color::ring().opacity(0.5))
                            })
                            .on_focus(move || on_pages.set(true))
                            .on_blur(move || on_pages.set(false))
                            .on_scroll(move |e: &ScrollEvent| {
                                if going.get() {
                                    return;
                                }
                                // The page across the top third.
                                let middle = e.offset.y.0 + e.size.height.0 / 3.0;
                                let index = tops.with(|t| t.iter().rposition(|&top| top <= middle));
                                if let Some(i) = index
                                    && i as f64 + 1.0 != untracked(page)
                                {
                                    set_page(i as f64 + 1.0);
                                }
                            })
                            .child(
                                // Wider than the view, zoomed in: it scrolls sideways too.
                                scroll().horizontal().child(
                                    view()
                                        .items_center()
                                        .style_with(move |s| {
                                            s.min_w(px(room.get()))
                                                .gap(px(GAP))
                                                .px(px(GAP))
                                                .py(px(GAP + 4.0))
                                        })
                                        .child(each(
                                            move || {
                                                (0..pages_len.get().unwrap_or(0))
                                                    .collect::<Vec<_>>()
                                            },
                                            |i| *i,
                                            move |i: ReadSignal<usize>, _| {
                                                page_view(i.get_untracked())
                                            },
                                        )),
                                ),
                            ),
                    )
                    .child(when(
                        move || finding.get(),
                        move || {
                            viewer_find()
                                .test_id("pdf-find")
                                .value(move || query.get())
                                .on_value_change(move |v: &SharedString| {
                                    query.set(v.clone());
                                    hit.set(0);
                                })
                                .status(text(move || {
                                    let n = matches.with(Vec::len);
                                    if n == 0 {
                                        labels().no_matches
                                    } else {
                                        (labels().matches)(
                                            current.get().map_or(0.0, |c| c as f64 + 1.0),
                                            n as f64,
                                        )
                                    }
                                }))
                                .on_step(move |by: &f64| hit.update(|h| *h += *by as i64))
                                .can_step(move || !matches.with(Vec::is_empty))
                                .has_close(true)
                                .on_close(close_find)
                                .label(move || labels().find)
                                .previous_label(move || labels().previous_match)
                                .next_label(move || labels().next_match)
                                .close_label(move || labels().close_find)
                        },
                    )),
            )
    };

    let native_view = move || {
        dynamic(move || {
            let src = p.src.get().unwrap_or_default();
            let view_of = match inline_document(&src) {
                Some(html) => web_view_html(html, None),
                None => {
                    web_view(move || address(&p.src.get().unwrap_or_default(), page(), scale.get()))
                }
            };
            view_of
                .test_id("pdf-document")
                .label(move || p.name.get())
                .java_script_enabled(false)
                .zoomable(true)
                .on_load(move |_: &WebNavigation| cx.emit(PdfViewerEvent::Load))
                .flex_1()
                .style_with(|s| s.bg(color::muted()))
                .into_element()
        })
    };

    let find_tool = Node::new(move || {
        [when(
            move || has_pages.get(),
            move || {
                viewer_tool()
                    .label(move || labels().find)
                    .pressed(move || Some(finding.get()))
                    .on_press(move || {
                        if finding.get_untracked() {
                            close_find();
                        } else {
                            open_find();
                        }
                    })
                    .child(glyph_stroked(|| IconName::Search01, None, "2").size(px(16.0)))
            },
        )
        .into_element()]
    });
    let controls = Node::new(move || {
        [
            viewer_tool()
                .label(move || labels().previous_page)
                .disabled(move || page() <= 1.0)
                .on_press(move || go_to(untracked(page) - 1.0))
                .child(glyph_stroked(|| IconName::ArrowLeft01, None, "2").size(px(16.0)))
                .into_element(),
            viewer_status_value()
                .test_id("pdf-page-status")
                .accessibility_label(move || (labels().page_name)(page(), count()))
                .min_w_12()
                .child(text(move || (labels().page)(page(), count())))
                .into_element(),
            viewer_tool()
                .label(move || labels().next_page)
                .disabled(move || count().is_some_and(|c| page() >= c))
                .on_press(move || go_to(untracked(page) + 1.0))
                .child(glyph_stroked(|| IconName::ArrowRight01, None, "2").size(px(16.0)))
                .into_element(),
        ]
    });
    // A selection also closes the menu. Its region goes before the core
    // releases the radio items that follow fit and scale. Publish the new
    // value after those views leave, still in the same commit.
    let select_zoom = move |next: Option<f64>| {
        nsh_core::element::after_render(move || {
            // The viewer itself can leave in that commit too.
            zoom.try_set(next);
        });
    };
    let zoom_node = Node::new(move || {
        [viewer_zoom()
            .zoom(move || scale.get())
            .fit(move || zoom.get().is_none())
            .has_fit(move || has_pages.get())
            .on_zoom_change(move |z: &f64| select_zoom(Some(*z)))
            .on_fit(move || select_zoom(None))
            .labels(p.frame_labels)
            .into_element()]
    });
    let pdf_icon = Node::new(move || {
        [glyph_stroked(|| IconName::Pdf01, None, "2")
            .size(px(16.0))
            .accessible(false)
            .into_element()]
    });

    let frame = viewer_frame()
        .flex_1()
        .name(move || p.name.get())
        .path(p.path)
        .download(p.download)
        .has_back(p.has_back)
        .has_forward(p.has_forward)
        .has_download(p.has_download)
        .has_add_to_chat(p.has_add_to_chat)
        .labels(p.frame_labels)
        .menu(p.menu.place(|e| e))
        .actions(p.actions.place(|e| e))
        .start(p.start.place(|e| e))
        .icon(p.icon.place(|e| e))
        .on_back(move || cx.emit(PdfViewerEvent::Back))
        .on_forward(move || cx.emit(PdfViewerEvent::Forward))
        .on_download(move || cx.emit(PdfViewerEvent::Download))
        .on_add_to_chat(move || cx.emit(PdfViewerEvent::AddToChat))
        .on_select_segment(move |i: &f64| cx.emit(PdfViewerEvent::SelectSegment(*i)))
        .facts(move || {
            let mut f = vec![SharedString::from("PDF")];
            if let Some(c) = count().filter(|c| *c > 0.0) {
                f.push((labels().page_count)(c));
            }
            f.extend(p.details.get());
            f
        })
        .slot_nodes(move || {
            Nodes::of([
                ("tools", Some(find_tool.clone())),
                ("controls", Some(controls.clone())),
                ("zoom", Some(zoom_node.clone())),
                (
                    "icon",
                    p.icon.with(Option::is_none).then(|| pdf_icon.clone()),
                ),
            ])
        })
        .app_class(p.class)
        .child(dynamic(move || {
            if !has_pages.get() && p.src.with(Option::is_some) {
                native_view().into_element()
            } else {
                pages_view().into_element()
            }
        }));
    view().element_ref(&root).flex_1().min_h_0().child(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where `query` is in the pages' own texts (none extracted): (page,
    /// start, end), in order.
    fn page_matches(pages: &[PdfPage], query: &str) -> Vec<(usize, usize, usize)> {
        page_matches_with(pages, &[], query)
    }

    #[test]
    fn matches_addresses_and_labels() {
        let pages = vec![
            PdfPage {
                text: Some("The composer queues".into()),
                ..PdfPage::default()
            },
            PdfPage {
                text: Some("composer, composer".into()),
                ..PdfPage::default()
            },
        ];
        assert_eq!(
            page_matches(&pages, "Composer"),
            vec![(0, 4, 12), (1, 0, 8), (1, 10, 18)]
        );
        assert!(page_matches(&pages, "  ").is_empty());
        assert_eq!(
            address("https://example.com/a.pdf", 2.0, 1.25),
            "https://example.com/a.pdf#page=2&zoom=125&toolbar=0&navpanes=0"
        );
        assert!(inline_document("data:application/pdf;base64,JVBERi0=").is_some());
        assert!(inline_document("data:text/html;base64,PGh0bWw+").is_none());
        let l = PdfViewerLabels::default();
        assert_eq!((l.page)(2.0, Some(12.0)), "2 / 12");
        assert_eq!((l.page_name)(2.0, None), "Page 2");
        assert_eq!((l.page_count)(1.0), "1 page");
    }
}

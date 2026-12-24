//! Browser page dispatch: agentui's `src/components/browser.tsx`
//! (`BrowserView`, `ViewerPage`, `TablePage`, `FilesPage`, `CodePage`,
//! `DiffPage`, `WebView`).
// tsx2rs-override: src/components/browser.tsx#BrowserView
// source-sha256: 2a3586ba35c2190eb421a2b7fe49975f684f79a7b4673f811e037154856c3270
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#ViewerPage
// source-sha256: f73728c6a4f9c8247d6a22278389a48d63dabe78019c571cf1703131c9c68807
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#TablePage
// source-sha256: ae8a4f338e58dc984597e9e61bdc4220cad4a4b1e1f45b7fdbe171b5633906dd
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#FilesPage
// source-sha256: 801398403aaba987b1829309aa3970c7645e18a10ee1b31978a81be4b784a576
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#CodePage
// source-sha256: d794c43237dac876907e5bfccfe97cd877081a3906b8963a23609bd4be381cf0
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#DiffPage
// source-sha256: 2167dd1e144f22c30a0073e9cbefbebb4f74f4bbb30ad0718bfad034c2d36e30
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#WebView
// source-sha256: 6e3d338104d16a618d520d4782b12796a75965835785552a14b4c37788d5d52a
// source-rev: 00d0a93

use std::{collections::HashMap, rc::Rc};

use nsh_core::{element::Renderer, prelude::*};

use super::{
    model::{
        BrowserChatPart, BrowserContentKind, BrowserFile, BrowserLabels, BrowserPage, BrowserStart,
        BrowserTab, path_of,
    },
    toolbar::start_page,
};
use crate::scroll::scroll;
use crate::{
    components::{
        browser_remote::{BrowserRemoteInput, BrowserRemoteSurface},
        browser_web::{
            BrowserConsoleMessage, BrowserElement, BrowserPickOptions, BrowserRecent,
            BrowserWebPage, BrowserWebPageEvent, BrowserWebPageMethods, BrowserWebView,
            browser_web_page,
        },
        code_viewer::{CodeViewerVariant, code_viewer},
        diff_block::{
            DiffFile, DiffFileSummary, DiffGutter, DiffNumbers, diff_file_content, diff_file_list,
            diff_file_name, diff_stat, diff_totals, parse_unified_diff,
        },
        files_viewer::files_viewer,
        image_editor::{ImageMark, ImageSize},
        media_viewer::{MediaKind, MediaViewerEvent, media_viewer},
        pdf_viewer::{PdfPart, pdf_viewer},
        table_viewer::{TableCellPicked, TableViewerColumn, parse_csv, table_viewer},
        terminal_viewer::{TerminalSession, terminal_viewer},
        viewer::{
            viewer_action_bar, viewer_back, viewer_forward, viewer_frame, viewer_status_button,
            viewer_tool_group,
        },
    },
    node::{Content, Node, Nodes},
    theme::{color, number},
    ui::{
        icon::{IconName, glyph_stroked},
        text::mono_family,
    },
    viewers::file::{FileList, ViewerFile},
};

/// Extract plain text strings from `Vec<Content>` for viewers taking `Vec<SharedString>`.
fn details_as_strings(details: &[Content]) -> Vec<SharedString> {
    details
        .iter()
        .filter_map(|c| match c {
            Content::Text(t) => Some(t.clone()),
            Content::Node(_) | Content::None => None,
        })
        .collect()
}

/// Extract optional plain text from `Option<Content>`.
fn content_as_string(c: Option<&Content>) -> Option<SharedString> {
    match c? {
        Content::Text(t) => Some(t.clone()),
        Content::Node(_) | Content::None => None,
    }
}

/// Props of [`BrowserPageView`]: renders one [`BrowserPage`] inside a tab.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserPageViewProps {
    /// The tab containing `page`.
    pub tab: Prop<BrowserTab>,
    /// The page to display (often `tab.current()`, or an inactive history entry
    /// kept mounted so native state survives Back/Forward).
    pub page: Prop<BrowserPage>,
    /// Current web view settings for this tab.
    #[prop(default)]
    pub web_view: Prop<BrowserWebView>,
    /// Recent web addresses for not-running / load-failed notices.
    #[prop(default)]
    pub recent: Prop<Vec<BrowserRecent>>,
    /// Start page data (for `Start` pages).
    pub start: Prop<Option<BrowserStart>>,
    /// Labels.
    #[prop(default)]
    pub labels: Prop<BrowserLabels>,
    /// Whether `onAddToChat` is handled.
    #[prop(default)]
    pub has_add_to_chat: Prop<bool>,
    /// Whether `onDownload` is handled.
    #[prop(default)]
    pub has_download: Prop<bool>,
    /// Whether `onOpenFile` is handled.
    #[prop(default)]
    pub has_open_file: Prop<bool>,
    /// Whether `onMarkImage` is handled.
    #[prop(default)]
    pub has_mark_image: Prop<bool>,
    /// Whether `onNewTerminal` is handled.
    #[prop(default)]
    pub has_new_terminal: Prop<bool>,
    /// Whether `onStopTerminal` is handled.
    #[prop(default)]
    pub has_stop_terminal: Prop<bool>,
    /// Whether `onClearTerminal` is handled.
    #[prop(default)]
    pub has_clear_terminal: Prop<bool>,
    /// Whether `onPickElement` is handled.
    #[prop(default)]
    pub has_pick: Prop<bool>,
    /// Whether `inspectElement` is handled by the caller.
    #[prop(default)]
    pub has_inspect: Prop<bool>,
    /// Whether `onTakeOver` is handled.
    #[prop(default)]
    pub has_take_over: Prop<bool>,
    /// Whether `onAskAgent` is handled.
    #[prop(default)]
    pub has_ask_agent: Prop<bool>,
    /// Whether `onRefreshNetwork` is handled.
    #[prop(default)]
    pub has_refresh_network: Prop<bool>,
    /// Whether `copyRemoteSelection` is handled.
    #[prop(default)]
    pub has_copy_remote_selection: Prop<bool>,
    /// Keys kept by the app while a remote page is focused.
    #[prop(default)]
    pub remote_shortcuts: Prop<Vec<SharedString>>,
    /// Renderer for TSX-provided slots (custom elements, pageActions, pageMenu,
    /// notRunningActions, diff actions, icons, PDF page content).
    pub render_part: Prop<Option<Renderer<SharedString>>>,
    /// Renderer for TSX remote page surfaces.
    pub render_remote_surface: Prop<Option<Renderer<BrowserRemoteSurface>>>,
    /// Optional key for TSX `pageActions(page)`.
    pub page_actions_key: Prop<Option<SharedString>>,
    /// Optional key for TSX `pageMenu(page)`.
    pub page_menu_key: Prop<Option<SharedString>>,
    /// Optional key for TSX `notRunningActions(page)`.
    pub not_running_actions_key: Prop<Option<SharedString>>,
    /// Optional key prefix for TSX PDF page parts (`pdf:{prefix}:{index}:{part}`).
    pub pdf_part_prefix: Prop<Option<SharedString>>,
    /// Initial expanded folder paths (for `Files` pages).
    #[prop(default)]
    pub initial_expanded: Prop<Vec<SharedString>>,
    /// Initial selected file path (for `Files` pages).
    pub initial_selected: Prop<Option<SharedString>>,
}

/// Methods exposed on [`BrowserPageView`] to forward imperative calls to its
/// inner [`BrowserWebPage`] (e.g. `reload`, `resolve_inspect`, `write_copy`).
#[derive(Clone)]
pub struct BrowserPageViewMethods {
    web_page_ref: ComponentRef<BrowserWebPage>,
}

#[methods]
impl BrowserPageViewMethods {
    /// Reloads the inner web page if mounted.
    pub fn reload(&self) {
        if let Some(api) = self.web_page_ref.api::<BrowserWebPageMethods>() {
            api.reload();
        }
    }

    /// Resolves a caller element inspection on the inner web page.
    pub fn resolve_inspect(&self, ticket: f64, element: Option<BrowserElement>) {
        if let Some(api) = self.web_page_ref.api::<BrowserWebPageMethods>() {
            api.resolve_inspect(ticket, element);
        }
    }

    /// Writes a remote selection copy back to the inner web page.
    pub fn write_image(&self, copy: f64, uri: SharedString) {
        if let Some(api) = self.web_page_ref.api::<BrowserWebPageMethods>() {
            api.write_image(copy, uri);
        }
    }

    /// Writes a remote selection copy back to the inner web page.
    pub fn write_copy(&self, copy: f64, text: Option<SharedString>, html: Option<SharedString>) {
        if let Some(api) = self.web_page_ref.api::<BrowserWebPageMethods>() {
            api.write_copy(copy, text, html);
        }
    }
}

/// Events of [`BrowserPageView`].
#[allow(
    clippy::large_enum_variant,
    reason = "events cross to JS by value (no Box form)"
)]
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserPageViewEvent {
    /// Back pressed inside a viewer toolbar.
    Back,
    /// Forward pressed inside a viewer toolbar.
    Forward,
    /// Add to chat pressed, optionally with a cell/session/file part.
    AddToChat {
        /// The page.
        page: BrowserPage,
        /// Optional part (cell, session, or file).
        part: Option<BrowserChatPart>,
    },
    /// Download pressed inside a viewer.
    #[args(page)]
    Download(BrowserPage),
    /// A file opened from a `Files` page.
    OpenFile {
        /// The opened file.
        file: BrowserFile,
        /// Whether to open in a new tab.
        new_tab: bool,
    },
    /// Expanded folders changed in a `Files` page.
    #[args(expanded)]
    FilesExpandedChange(Vec<SharedString>),
    /// Selected file changed in a `Files` page.
    #[args(path)]
    FilesSelect(SharedString),
    /// Image marks submitted from a markable image page.
    MarkImage {
        /// The image page.
        page: BrowserPage,
        /// Marks in source coordinates.
        marks: Vec<ImageMark>,
        /// Image dimensions.
        size: ImageSize,
    },
    /// New terminal requested.
    #[args(page)]
    NewTerminal(BrowserPage),
    /// Stop terminal requested.
    StopTerminal {
        /// The terminal page.
        page: BrowserPage,
        /// The session to stop.
        session: TerminalSession,
    },
    /// Clear terminal requested.
    ClearTerminal {
        /// The terminal page.
        page: BrowserPage,
        /// The session to clear.
        session: TerminalSession,
    },
    /// Start page quick action pressed.
    #[args(id)]
    StartAction(SharedString),
    /// Start page suggested/recent link pressed.
    #[args(page)]
    StartOpenLink(BrowserPage),
    /// Web page view changed.
    WebViewChange {
        /// The web page.
        page: BrowserPage,
        /// New view settings.
        view: BrowserWebView,
    },
    /// Element picked on a web page.
    PickElement {
        /// The web page.
        page: BrowserPage,
        /// Picked element.
        element: BrowserElement,
        /// Reader request text.
        request: SharedString,
        /// Options.
        options: BrowserPickOptions,
    },
    /// Caller element inspection request.
    InspectRequest {
        /// The web page.
        page: BrowserPage,
        /// Request ticket.
        ticket: f64,
        /// X in CSS pixels.
        x: f64,
        /// Y in CSS pixels.
        y: f64,
    },
    /// Reader took over from agent.
    #[args(page)]
    TakeOver(BrowserPage),
    /// Reader asked agent about a console error.
    AskAgent {
        /// The web page.
        page: BrowserPage,
        /// Console message.
        message: BrowserConsoleMessage,
    },
    /// Refresh network requests pressed.
    #[args(page)]
    RefreshNetwork(BrowserPage),
    /// Remote input event.
    RemoteInput {
        /// The web page.
        page: BrowserPage,
        /// Remote input payload.
        input: BrowserRemoteInput,
    },
    /// Remote selection copy/cut request.
    CopyRemoteSelection {
        /// The web page.
        page: BrowserPage,
        /// `"copy"` or `"cut"`.
        action: SharedString,
        /// Copy ticket.
        copy: f64,
    },
    /// Recent address clicked from a web page notice.
    #[args(address)]
    OpenAddress(SharedString),
    /// "Open another address" clicked from a web page notice.
    OtherAddress,
    /// "Retry" clicked from a web page load-failed notice.
    Retry,
    /// Web page stage width changed.
    #[args(width)]
    StageWidth(f64),
    /// Native web view finished loading.
    Loaded,
    /// Native web view navigation state changed.
    NavigationChange {
        /// Current URL.
        url: SharedString,
        /// Page title.
        title: SharedString,
        /// Whether native history can go back.
        can_go_back: bool,
        /// Whether native history can go forward.
        can_go_forward: bool,
        /// Whether still loading.
        loading: bool,
    },
}

/// Dispatches a [`BrowserPage`] to its viewer, web page, start page, or custom
/// element (agentui's `BrowserView`, `ViewerPage`, `TablePage`, `FilesPage`,
/// `CodePage`, `DiffPage`, `WebView`).
#[component(methods = BrowserPageViewMethods)]
pub fn BrowserPageView(
    props: BrowserPageViewProps,
    cx: Scope<BrowserPageViewEvent>,
) -> impl IntoElement {
    let p = props;
    let labels = move || p.labels.get();
    let web_page_ref = component_ref::<BrowserWebPage>();
    cx.methods(BrowserPageViewMethods { web_page_ref });

    let kind = computed(move || p.page.with(|pg| pg.content.kind));
    let can_back = move || p.tab.with(BrowserTab::can_go_back);
    let can_forward = move || p.tab.with(BrowserTab::can_go_forward);

    let viewer_bar_labels = move || {
        let l = labels();
        let mut bar = l.viewers.bar;
        bar.back = l.back;
        bar.forward = l.forward;
        bar
    };

    // History-only start slot (suppresses duplicate viewer-path-group title chrome
    // on non-folder viewers, matching agentui's `named: ViewerFrameProps`).
    let history_start = move || {
        view().flex_row().items_center().child(when(
            move || can_back() || can_forward(),
            move || {
                viewer_tool_group()
                    .child(when(can_back, move || {
                        viewer_back()
                            .label(move || labels().back)
                            .on_press(move || cx.emit(BrowserPageViewEvent::Back))
                    }))
                    .child(when(can_forward, move || {
                        viewer_forward()
                            .label(move || labels().forward)
                            .on_press(move || cx.emit(BrowserPageViewEvent::Forward))
                    }))
            },
        ))
    };

    let render_slot =
        move |key: Option<SharedString>, prefix: &'static str| -> Option<AnyElement> {
            let key = key?;
            let renderer = untracked(|| p.render_part.get())?;
            let full = SharedString::from(format!("{prefix}:{key}"));
            Some(renderer.render(full.to_string(), full).into_element())
        };

    view()
        .flex_1()
        .min_h_0()
        .flex_col()
        .child(dynamic(move || match kind.get() {
            BrowserContentKind::Web => {
                let mut wp = browser_web_page()
                    .component_ref(&web_page_ref)
                    .title(move || p.page.with(|pg| pg.title.clone()))
                    .page(move || p.page.with(|pg| Some(pg.id.clone())))
                    .location(move || p.page.with(|pg| pg.location.clone()))
                    .content(move || p.page.with(|pg| pg.content.web.clone().unwrap_or_default()))
                    .view(move || p.web_view.get())
                    .labels(move || labels().web)
                    .has_pick(p.has_pick)
                    .has_inspect(p.has_inspect)
                    .has_take_over(p.has_take_over)
                    .has_ask_agent(p.has_ask_agent)
                    .has_refresh_network(p.has_refresh_network)
                    .has_copy_remote_selection(p.has_copy_remote_selection)
                    .has_open_address(true)
                    .has_other_address(true)
                    .has_retry(true)
                    .recent(p.recent)
                    .remote_shortcuts(p.remote_shortcuts)
                    .on_view_change(move |view: &BrowserWebView| {
                        cx.emit(BrowserPageViewEvent::WebViewChange {
                            page: p.page.get_untracked(),
                            view: view.clone(),
                        })
                    })
                    .on_pick_element(move |e: &BrowserWebPageEvent| {
                        if let BrowserWebPageEvent::PickElement {
                            element,
                            request,
                            options,
                        } = e
                        {
                            cx.emit(BrowserPageViewEvent::PickElement {
                                page: p.page.get_untracked(),
                                element: element.clone(),
                                request: request.clone(),
                                options: *options,
                            });
                        }
                    })
                    .on_inspect_request(move |e: &BrowserWebPageEvent| {
                        if let BrowserWebPageEvent::InspectRequest { ticket, x, y } = e {
                            cx.emit(BrowserPageViewEvent::InspectRequest {
                                page: p.page.get_untracked(),
                                ticket: *ticket,
                                x: *x,
                                y: *y,
                            });
                        }
                    })
                    .on_take_over(move || {
                        cx.emit(BrowserPageViewEvent::TakeOver(p.page.get_untracked()))
                    })
                    .on_ask_agent(move |message: &BrowserConsoleMessage| {
                        cx.emit(BrowserPageViewEvent::AskAgent {
                            page: p.page.get_untracked(),
                            message: message.clone(),
                        })
                    })
                    .on_refresh_network(move || {
                        cx.emit(BrowserPageViewEvent::RefreshNetwork(p.page.get_untracked()))
                    })
                    .on_remote_input(move |input: &BrowserRemoteInput| {
                        cx.emit(BrowserPageViewEvent::RemoteInput {
                            page: p.page.get_untracked(),
                            input: input.clone(),
                        })
                    })
                    .on_copy_remote_selection(move |e: &BrowserWebPageEvent| {
                        if let BrowserWebPageEvent::CopyRemoteSelection { action, copy } = e {
                            cx.emit(BrowserPageViewEvent::CopyRemoteSelection {
                                page: p.page.get_untracked(),
                                action: action.clone(),
                                copy: *copy,
                            });
                        }
                    })
                    .on_open_address(move |addr: &SharedString| {
                        cx.emit(BrowserPageViewEvent::OpenAddress(addr.clone()))
                    })
                    .on_other_address(move || cx.emit(BrowserPageViewEvent::OtherAddress))
                    .on_retry(move || cx.emit(BrowserPageViewEvent::Retry))
                    .on_stage_width(move |w: &f64| cx.emit(BrowserPageViewEvent::StageWidth(*w)))
                    .on_loaded(move || cx.emit(BrowserPageViewEvent::Loaded))
                    .on_navigation_change(move |e: &BrowserWebPageEvent| {
                        if let BrowserWebPageEvent::NavigationChange {
                            url,
                            title,
                            can_go_back,
                            can_go_forward,
                            loading,
                        } = e
                        {
                            cx.emit(BrowserPageViewEvent::NavigationChange {
                                url: url.clone(),
                                title: title.clone(),
                                can_go_back: *can_go_back,
                                can_go_forward: *can_go_forward,
                                loading: *loading,
                            });
                        }
                    });
                if let Some(rrs) = untracked(|| p.render_remote_surface.get()) {
                    wp = wp.render_remote_surface(move |part: &BrowserRemoteSurface| {
                        let part = part.clone();
                        rrs.render(format!("remote:{}", part.key), part)
                    });
                }
                if let Some(nra) =
                    render_slot(untracked(|| p.not_running_actions_key.get()), "not-running")
                {
                    wp = wp.not_running_actions(nra);
                }
                wp.into_element()
            }
            BrowserContentKind::Image => {
                let mut mv = media_viewer()
                    .kind(MediaKind::Image)
                    .name(move || p.page.with(|pg| pg.title.clone()))
                    .path(move || p.page.with(path_of))
                    .src(move || {
                        p.page.with(|pg| {
                            pg.content
                                .image
                                .as_ref()
                                .map(|i| i.src.clone())
                                .unwrap_or_default()
                        })
                    })
                    .alt(move || {
                        p.page.with(|pg| {
                            pg.content
                                .image
                                .as_ref()
                                .map(|i| i.alt.clone())
                                .unwrap_or_default()
                        })
                    })
                    .width(move || {
                        p.page
                            .with(|pg| pg.content.image.as_ref().and_then(|i| i.width))
                    })
                    .height(move || {
                        p.page
                            .with(|pg| pg.content.image.as_ref().and_then(|i| i.height))
                    })
                    .versions(move || {
                        p.page.with(|pg| {
                            pg.content
                                .image
                                .as_ref()
                                .and_then(|i| i.versions.clone())
                                .unwrap_or_default()
                        })
                    })
                    .when(move || {
                        p.page
                            .with(|pg| pg.content.image.as_ref().and_then(|i| i.when.clone()))
                    })
                    .marks(move || {
                        p.page
                            .with(|pg| pg.content.image.as_ref().and_then(|i| i.marks.clone()))
                    })
                    .highlight(move || {
                        p.page
                            .with(|pg| pg.content.image.as_ref().and_then(|i| i.highlight.clone()))
                    })
                    .has_mark(move || {
                        p.has_mark_image.get()
                            && p.page
                                .with(|pg| pg.content.image.as_ref().is_some_and(|i| i.markable))
                    })
                    .download(move || {
                        p.page
                            .with(|pg| pg.content.image.as_ref().and_then(|i| i.download.clone()))
                    })
                    .has_download(move || {
                        p.has_download.get()
                            || p.page.with(|pg| {
                                pg.content
                                    .image
                                    .as_ref()
                                    .is_some_and(|i| i.download.is_some())
                            })
                    })
                    .details(move || {
                        p.page.with(|pg| {
                            pg.content
                                .image
                                .as_ref()
                                .map(|i| details_as_strings(&i.details))
                                .unwrap_or_default()
                        })
                    })
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .start(history_start())
                    .labels(move || labels().viewers.media)
                    .frame_labels(viewer_bar_labels)
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_download(move || {
                        cx.emit(BrowserPageViewEvent::Download(p.page.get_untracked()))
                    })
                    .on_add_to_chat(move || {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: None,
                        })
                    })
                    .on_mark(move |e: &MediaViewerEvent| {
                        if let MediaViewerEvent::Mark {
                            marks, size, reply, ..
                        } = e
                        {
                            cx.emit(BrowserPageViewEvent::MarkImage {
                                page: p.page.get_untracked(),
                                marks: marks.clone(),
                                size: *size,
                            });
                            reply.ok(());
                        }
                    });
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    mv = mv.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    mv = mv.menu(menu);
                }
                mv.into_element()
            }
            BrowserContentKind::Video | BrowserContentKind::Audio => {
                let media_kind = if untracked(|| kind.get()) == BrowserContentKind::Video {
                    MediaKind::Video
                } else {
                    MediaKind::Audio
                };
                let mut mv = media_viewer()
                    .kind(media_kind)
                    .name(move || p.page.with(|pg| pg.title.clone()))
                    .path(move || p.page.with(path_of))
                    .src(move || {
                        p.page.with(|pg| {
                            pg.content
                                .media
                                .as_ref()
                                .map(|m| m.src.clone())
                                .unwrap_or_default()
                        })
                    })
                    .poster(move || {
                        p.page
                            .with(|pg| pg.content.media.as_ref().and_then(|m| m.poster.clone()))
                    })
                    .title(move || {
                        p.page.with(|pg| {
                            pg.content
                                .media
                                .as_ref()
                                .and_then(|m| content_as_string(m.heading.as_ref()))
                        })
                    })
                    .description(move || {
                        p.page.with(|pg| {
                            pg.content
                                .media
                                .as_ref()
                                .and_then(|m| content_as_string(m.description.as_ref()))
                        })
                    })
                    .peaks(move || {
                        p.page.with(|pg| {
                            pg.content
                                .media
                                .as_ref()
                                .and_then(|m| m.peaks.clone())
                                .unwrap_or_default()
                        })
                    })
                    .transcript(move || {
                        p.page.with(|pg| {
                            pg.content
                                .media
                                .as_ref()
                                .and_then(|m| m.transcript.clone())
                                .unwrap_or_default()
                        })
                    })
                    .download(move || {
                        p.page
                            .with(|pg| pg.content.media.as_ref().and_then(|m| m.download.clone()))
                    })
                    .has_download(move || {
                        p.has_download.get()
                            || p.page.with(|pg| {
                                pg.content
                                    .media
                                    .as_ref()
                                    .is_some_and(|m| m.download.is_some())
                            })
                    })
                    .details(move || {
                        p.page.with(|pg| {
                            pg.content
                                .media
                                .as_ref()
                                .map(|m| details_as_strings(&m.details))
                                .unwrap_or_default()
                        })
                    })
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .start(history_start())
                    .labels(move || labels().viewers.media)
                    .frame_labels(viewer_bar_labels)
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_download(move || {
                        cx.emit(BrowserPageViewEvent::Download(p.page.get_untracked()))
                    })
                    .on_add_to_chat(move || {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: None,
                        })
                    });
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    mv = mv.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    mv = mv.menu(menu);
                }
                mv.into_element()
            }
            BrowserContentKind::Pdf => {
                let mut pv = pdf_viewer()
                    .name(move || p.page.with(|pg| pg.title.clone()))
                    .path(move || p.page.with(path_of))
                    .src(move || {
                        p.page
                            .with(|pg| pg.content.pdf.as_ref().and_then(|f| f.src.clone()))
                    })
                    .pages(move || {
                        p.page
                            .with(|pg| pg.content.pdf.as_ref().and_then(|f| f.pages.clone()))
                    })
                    .page_count(move || {
                        p.page
                            .with(|pg| pg.content.pdf.as_ref().and_then(|f| f.page_count))
                    })
                    .download(move || {
                        p.page
                            .with(|pg| pg.content.pdf.as_ref().and_then(|f| f.download.clone()))
                    })
                    .has_download(move || {
                        p.has_download.get()
                            || p.page.with(|pg| {
                                pg.content
                                    .pdf
                                    .as_ref()
                                    .is_some_and(|f| f.download.is_some())
                            })
                    })
                    .details(move || {
                        p.page.with(|pg| {
                            pg.content
                                .pdf
                                .as_ref()
                                .map(|f| details_as_strings(&f.details))
                                .unwrap_or_default()
                        })
                    })
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .start(history_start())
                    .labels(move || labels().viewers.pdf)
                    .frame_labels(viewer_bar_labels)
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_download(move || {
                        cx.emit(BrowserPageViewEvent::Download(p.page.get_untracked()))
                    })
                    .on_add_to_chat(move || {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: None,
                        })
                    });
                if let (Some(prefix), Some(renderer)) = (
                    untracked(|| p.pdf_part_prefix.get()),
                    untracked(|| p.render_part.get()),
                ) {
                    pv = pv.render_part(move |part: &PdfPart| {
                        let key = SharedString::from(format!(
                            "pdf:{}:{}:{}",
                            prefix, part.index as usize, part.part
                        ));
                        renderer.render(key.to_string(), key)
                    });
                }
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    pv = pv.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    pv = pv.menu(menu);
                }
                pv.into_element()
            }
            BrowserContentKind::Table => {
                let parsed = computed(move || {
                    p.page.with(|pg| {
                        let t = pg.content.table.as_ref()?;
                        let csv = t.csv.as_deref()?;
                        let sep = t
                            .separator
                            .as_deref()
                            .and_then(|s| s.chars().next())
                            .unwrap_or(',');
                        Some(parse_csv(csv, sep))
                    })
                });
                let columns = computed(move || {
                    if let Some(cols) = p
                        .page
                        .with(|pg| pg.content.table.as_ref().and_then(|t| t.columns.clone()))
                    {
                        return cols;
                    }
                    parsed.with(|p| {
                        p.as_ref()
                            .and_then(|rows| rows.first())
                            .map(|hdr| {
                                hdr.iter()
                                    .map(|name| TableViewerColumn {
                                        name: SharedString::from(name.clone()),
                                        r#type: None,
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    })
                });
                let rows = computed(move || {
                    if let Some(r) = p
                        .page
                        .with(|pg| pg.content.table.as_ref().and_then(|t| t.rows.clone()))
                    {
                        return r;
                    }
                    parsed.with(|p| {
                        p.as_ref()
                            .map(|all| {
                                all.iter()
                                    .skip(1)
                                    .map(|row| {
                                        row.iter().map(|c| SharedString::from(c.clone())).collect()
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    })
                });
                let mut tv = table_viewer()
                    .name(move || p.page.with(|pg| pg.title.clone()))
                    .path(move || p.page.with(path_of))
                    .columns(move || columns.get())
                    .rows(move || rows.get())
                    .total_rows(move || {
                        p.page
                            .with(|pg| pg.content.table.as_ref().and_then(|t| t.total_rows))
                    })
                    .download(move || {
                        p.page
                            .with(|pg| pg.content.table.as_ref().and_then(|t| t.download.clone()))
                    })
                    .has_download(move || {
                        p.has_download.get()
                            || p.page.with(|pg| {
                                pg.content
                                    .table
                                    .as_ref()
                                    .is_some_and(|t| t.download.is_some())
                            })
                    })
                    .details(move || {
                        p.page.with(|pg| {
                            pg.content
                                .table
                                .as_ref()
                                .map(|t| details_as_strings(&t.details))
                                .unwrap_or_default()
                        })
                    })
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .start(history_start())
                    .labels(move || labels().viewers.table)
                    .frame_labels(viewer_bar_labels)
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_download(move || {
                        cx.emit(BrowserPageViewEvent::Download(p.page.get_untracked()))
                    })
                    .on_add_to_chat(move |cell: &Option<TableCellPicked>| {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: cell.clone().map(|c| BrowserChatPart {
                                cell: Some(c),
                                ..Default::default()
                            }),
                        })
                    });
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    tv = tv.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    tv = tv.menu(menu);
                }
                tv.into_element()
            }
            BrowserContentKind::Terminal => {
                let sessions = computed(move || {
                    p.page.with(|pg| {
                        let term = pg.content.terminal.as_ref();
                        let mut list = vec![TerminalSession {
                            id: pg.id.clone(),
                            title: pg.title.clone(),
                            output: term.map(|t| t.output.clone()).unwrap_or_default(),
                            running: term.and_then(|t| t.live),
                            status: term.and_then(|t| t.status.clone()),
                        }];
                        if let Some(extra) = term.and_then(|t| t.sessions.as_ref()) {
                            list.extend(extra.iter().cloned());
                        }
                        list
                    })
                });
                let mut tv = terminal_viewer()
                    .sessions(move || sessions.get())
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_new(p.has_new_terminal)
                    .has_stop(p.has_stop_terminal)
                    .has_clear(p.has_clear_terminal)
                    .has_send_to_chat(p.has_add_to_chat)
                    .labels(move || {
                        let l = labels();
                        let mut tl = l.viewers.terminal;
                        tl.back = l.back;
                        tl.forward = l.forward;
                        tl.jump_to_end = l.jump_to_end;
                        tl
                    })
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_new(move || {
                        cx.emit(BrowserPageViewEvent::NewTerminal(p.page.get_untracked()))
                    })
                    .on_stop(move |session: &TerminalSession| {
                        cx.emit(BrowserPageViewEvent::StopTerminal {
                            page: p.page.get_untracked(),
                            session: session.clone(),
                        })
                    })
                    .on_clear(move |session: &TerminalSession| {
                        cx.emit(BrowserPageViewEvent::ClearTerminal {
                            page: p.page.get_untracked(),
                            session: session.clone(),
                        })
                    })
                    .on_send_to_chat(move |session: &TerminalSession| {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: Some(BrowserChatPart {
                                session: Some(session.clone()),
                                ..Default::default()
                            }),
                        })
                    });
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    tv = tv.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    tv = tv.menu(menu);
                }
                tv.into_element()
            }
            BrowserContentKind::Code => {
                let mut cv = code_viewer()
                    .variant(CodeViewerVariant::Embedded)
                    .name(move || Some(p.page.with(|pg| pg.title.clone())))
                    .path(move || p.page.with(path_of))
                    .code(move || {
                        p.page.with(|pg| {
                            pg.content
                                .code
                                .as_ref()
                                .map(|c| c.code.clone())
                                .unwrap_or_default()
                        })
                    })
                    .language(move || {
                        p.page
                            .with(|pg| pg.content.code.as_ref().and_then(|c| c.language.clone()))
                    })
                    .line_variants(move || {
                        p.page.with(|pg| {
                            pg.content
                                .code
                                .as_ref()
                                .map(|c| c.line_variants.clone())
                                .unwrap_or_default()
                        })
                    })
                    .default_formatted(move || {
                        p.page.with(|pg| {
                            pg.content
                                .code
                                .as_ref()
                                .and_then(|c| c.default_formatted)
                                .unwrap_or(false)
                        })
                    })
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .start(history_start())
                    .labels(move || {
                        let l = labels();
                        let mut cl = l.viewers.code.viewer;
                        cl.wrap = l.viewers.code.wrap;
                        cl.lines = l.viewers.code.lines;
                        cl
                    })
                    .frame_labels(viewer_bar_labels)
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_add_to_chat(move || {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: None,
                        })
                    });
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    cv = cv.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    cv = cv.menu(menu);
                }
                cv.into_element()
            }
            BrowserContentKind::Diff => {
                let wrap = signal(false);
                let picked = signal(Option::<SharedString>::None);
                let files = computed(move || {
                    p.page.with(|pg| {
                        let Some(d) = pg.content.diff.as_ref() else {
                            return Vec::new();
                        };
                        if let Some(list) = d.diff_files.as_ref() {
                            list.clone()
                        } else if let Some(text) = d.diff_text.as_deref() {
                            parse_unified_diff(text)
                        } else {
                            Vec::new()
                        }
                    })
                });
                let diff_labels = move || {
                    let l = labels();
                    let mut dl = l.viewers.code.diff;
                    dl.changes = l.viewers.code.changes;
                    dl
                };
                let numbers = move || {
                    p.page.with(|pg| {
                        pg.content
                            .diff
                            .as_ref()
                            .and_then(|d| d.numbers)
                            .unwrap_or(DiffNumbers::One)
                    })
                };
                let actions_key = untracked(|| {
                    p.page
                        .with(|pg| pg.content.diff.as_ref().and_then(|d| d.actions_key.clone()))
                });
                let has_footer_actions = actions_key.is_some();
                let show_toolbar = move || {
                    can_back()
                        || can_forward()
                        || p.has_add_to_chat.get()
                        || p.page_actions_key.with(Option::is_some)
                        || p.page_menu_key.with(Option::is_some)
                };

                let diff_icon = Node::new(|| {
                    glyph_stroked(|| IconName::FileDiff, None, "2")
                        .size(px(16.0))
                        .accessible(false)
                });
                let wrap_control = Node::new(move || {
                    viewer_status_button()
                        .pressed(move || Some(wrap.get()))
                        .on_press(move || wrap.update(|w| *w = !*w))
                        .child(text(move || labels().viewers.code.wrap))
                });
                let footer_node = actions_key.as_ref().map(|akey| {
                    let akey = akey.clone();
                    Node::new(move || {
                        let status_el = p.page.with(|pg| {
                            pg.content.diff.as_ref().and_then(|d| {
                                d.status.as_ref().and_then(|c| match c {
                                    Content::Text(t) => Some(text(t.clone()).into_element()),
                                    Content::Node(n) => Some(n.place().into_element()),
                                    Content::None => None,
                                })
                            })
                        });
                        let acts_el = render_slot(Some(akey.clone()), "diff-actions");
                        viewer_action_bar()
                            .when_some(status_el, |bar, s| bar.child(s))
                            .when_some(acts_el, |bar, a| bar.child(a))
                    })
                });

                let mut vf = viewer_frame()
                    .flex_1()
                    .name(move || p.page.with(|pg| pg.title.clone()))
                    .path(move || p.page.with(path_of))
                    .toolbar(show_toolbar)
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .start(history_start())
                    .labels(viewer_bar_labels)
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_add_to_chat(move || {
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: None,
                        })
                    })
                    .facts(move || {
                        if has_footer_actions {
                            return Vec::new();
                        }
                        let l = labels();
                        let list = files.get();
                        let summaries: Vec<DiffFileSummary> = list
                            .iter()
                            .map(|f| DiffFileSummary {
                                name: f.name.clone(),
                                status: f.status,
                                added: Some(f.added),
                                removed: Some(f.removed),
                                id: None,
                            })
                            .collect();
                        let (added, removed) = diff_totals(&summaries);
                        vec![
                            (l.viewers.code.files)(list.len() as f64),
                            (l.viewers.code.changes)(added as f64, removed as f64),
                        ]
                    })
                    .slot_nodes(move || {
                        Nodes::of([
                            ("icon", Some(diff_icon.clone())),
                            (
                                "controls",
                                (!has_footer_actions).then(|| wrap_control.clone()),
                            ),
                            ("footer", footer_node.clone()),
                        ])
                    })
                    .child(
                        scroll().test_id("browser-diff").flex_1().min_h_0().child(
                            view()
                                .flex_col()
                                .child(when(
                                    move || files.with(|f| f.len() > 1),
                                    move || {
                                        let current_name = computed(move || {
                                            let list = files.get();
                                            let chosen = picked.get();
                                            chosen
                                                .and_then(|c| {
                                                    list.iter()
                                                        .find(|f| f.name == c)
                                                        .map(|f| f.name.clone())
                                                })
                                                .or_else(|| list.first().map(|f| f.name.clone()))
                                        });
                                        view()
                                            .border_b(px(1.0))
                                            .px_2()
                                            .py_2()
                                            .style_with(|s| s.border_color(color::border()))
                                            .child(
                                                diff_file_list()
                                                    .files(move || {
                                                        files.with(|list| {
                                                            list.iter()
                                                                .map(|f| DiffFileSummary {
                                                                    name: f.name.clone(),
                                                                    status: f.status,
                                                                    added: Some(f.added),
                                                                    removed: Some(f.removed),
                                                                    id: None,
                                                                })
                                                                .collect::<Vec<_>>()
                                                        })
                                                    })
                                                    .current(move || current_name.get())
                                                    .labels(diff_labels)
                                                    .on_select(move |name: &SharedString| {
                                                        picked.set(Some(name.clone()))
                                                    }),
                                            )
                                    },
                                ))
                                .child(dynamic(move || {
                                    let list = files.get();
                                    let listed = list.len() > 1;
                                    let shown: Vec<DiffFile> = if listed {
                                        let chosen = picked.get();
                                        let found = chosen
                                            .as_deref()
                                            .and_then(|c| {
                                                list.iter().find(|f| f.name.as_ref() == c)
                                            })
                                            .or_else(|| list.first());
                                        found.cloned().into_iter().collect()
                                    } else {
                                        list
                                    };
                                    let dl = diff_labels();
                                    view()
                                        .flex_col()
                                        .children(shown.into_iter().map(move |file| {
                                            let name = diff_file_name(&file, &dl);
                                            let has_hunks = !file.hunks.is_empty();
                                            let file_stat = file.clone();
                                            view()
                                                .role(AccessibilityRole::Region)
                                                .label(name.clone())
                                                .flex_col()
                                                .child(when(
                                                    move || !listed,
                                                    move || {
                                                        let fs = file_stat.clone();
                                                        view()
                                                            .flex_row()
                                                            .items_center()
                                                            .gap_2()
                                                            .border_b(px(1.0))
                                                            .px_3()
                                                            .py_2()
                                                            .style_with(|s| {
                                                                s.border_color(color::border())
                                                                    .bg(color::background())
                                                                    .font_family(mono_family())
                                                                    .text_size(
                                                                        px(number::text_xs()),
                                                                    )
                                                            })
                                                            .child(
                                                                text(name.clone())
                                                                    .flex_shrink(1.0)
                                                                    .min_w_0()
                                                                    .number_of_lines(1)
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(when(
                                                                move || has_hunks,
                                                                move || {
                                                                    diff_stat()
                                                                        .added(fs.added)
                                                                        .removed(fs.removed)
                                                                        .labels(diff_labels)
                                                                },
                                                            ))
                                                    },
                                                ))
                                                .child(
                                                    diff_file_content()
                                                        .file(file)
                                                        .labels(diff_labels)
                                                        .wrap(move || wrap.get())
                                                        .numbers(numbers)
                                                        .gutter(DiffGutter::Wide),
                                                )
                                        }))
                                })),
                        ),
                    );
                if let Some(act) =
                    render_slot(untracked(|| p.page_actions_key.get()), "page-actions")
                {
                    vf = vf.actions(act);
                }
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    vf = vf.menu(menu);
                }
                vf.into_element()
            }
            BrowserContentKind::Files => {
                let selected = signal(untracked(|| p.initial_selected.get()));
                let mapped = computed(move || {
                    let mut by_path: HashMap<SharedString, BrowserFile> = HashMap::new();
                    let tree: Vec<ViewerFile> = p.page.with(|pg| {
                        pg.content
                            .files
                            .as_ref()
                            .map(|f| {
                                f.files
                                    .iter()
                                    .map(|entry| entry.to_viewer_file(&mut by_path))
                                    .collect()
                            })
                            .unwrap_or_default()
                    });
                    (Rc::new(by_path), FileList::from(tree))
                });
                let mut fv = files_viewer()
                    .name(move || p.page.with(|pg| pg.title.clone()))
                    .path(move || p.page.with(path_of))
                    .files(move || Some(mapped.with(|(_, list)| list.clone())))
                    .default_view(move || {
                        p.page.with(|pg| {
                            pg.content
                                .files
                                .as_ref()
                                .and_then(|f| f.view)
                                .unwrap_or_default()
                        })
                    })
                    .selected(move || selected.get())
                    .default_expanded(move || p.initial_expanded.get())
                    .details(move || {
                        p.page.with(|pg| {
                            pg.content
                                .files
                                .as_ref()
                                .map(|f| details_as_strings(&f.details))
                                .unwrap_or_default()
                        })
                    })
                    .has_back(can_back)
                    .has_forward(can_forward)
                    .has_add_to_chat(p.has_add_to_chat)
                    .labels(move || labels().viewers.files)
                    .frame_labels(viewer_bar_labels)
                    .on_select(move |file: &ViewerFile| {
                        selected.set(Some(file.id.clone()));
                        cx.emit(BrowserPageViewEvent::FilesSelect(file.id.clone()));
                    })
                    .on_open(move |file: &ViewerFile| {
                        if !p.has_open_file.get_untracked() {
                            return;
                        }
                        let own = mapped.with(|(map, _)| map.get(&file.id).cloned());
                        if let Some(f) = own
                            && f.children.is_none()
                        {
                            cx.emit(BrowserPageViewEvent::OpenFile {
                                file: f,
                                new_tab: false,
                            });
                        }
                    })
                    .on_open_new_tab(move |file: &ViewerFile| {
                        if !p.has_open_file.get_untracked() {
                            return;
                        }
                        let own = mapped.with(|(map, _)| map.get(&file.id).cloned());
                        if let Some(f) = own
                            && f.children.is_none()
                        {
                            cx.emit(BrowserPageViewEvent::OpenFile {
                                file: f,
                                new_tab: true,
                            });
                        }
                    })
                    .on_expanded_change(move |e: &crate::components::FilesViewerEvent| {
                        if let crate::components::FilesViewerEvent::ExpandedChange {
                            expanded,
                            ..
                        } = e
                        {
                            cx.emit(BrowserPageViewEvent::FilesExpandedChange(expanded.clone()));
                        }
                    })
                    .on_back(move || cx.emit(BrowserPageViewEvent::Back))
                    .on_forward(move || cx.emit(BrowserPageViewEvent::Forward))
                    .on_add_to_chat(move || {
                        let sel = selected.get_untracked();
                        let picked = sel
                            .as_ref()
                            .and_then(|id| mapped.with(|(map, _)| map.get(id).cloned()));
                        cx.emit(BrowserPageViewEvent::AddToChat {
                            page: p.page.get_untracked(),
                            part: picked.map(|f| BrowserChatPart {
                                file: Some(f),
                                ..Default::default()
                            }),
                        });
                    });
                if let Some(menu) = render_slot(untracked(|| p.page_menu_key.get()), "page-menu") {
                    fv = fv.menu(menu);
                }
                fv.into_element()
            }
            BrowserContentKind::Custom => {
                let custom_key = p.page.with(|pg| pg.content.custom_key.clone());
                if let Some(el) = render_slot(custom_key, "custom") {
                    view()
                        .flex_1()
                        .min_h_0()
                        .flex_col()
                        .child(el)
                        .into_element()
                } else {
                    let c = p.page.with(|pg| pg.content.custom.clone());
                    let inner = match c {
                        Some(Content::Text(t)) => text(t).into_element(),
                        Some(Content::Node(n)) => n.place().into_element(),
                        _ => view().into_element(),
                    };
                    view()
                        .flex_1()
                        .min_h_0()
                        .flex_col()
                        .child(inner)
                        .into_element()
                }
            }
            BrowserContentKind::Start => {
                let mut sp = start_page()
                    .start(move || p.start.get().unwrap_or_default())
                    .show_address(false)
                    .labels(p.labels)
                    .on_action(move |id: &SharedString| {
                        cx.emit(BrowserPageViewEvent::StartAction(id.clone()))
                    })
                    .on_open_link(move |pg: &BrowserPage| {
                        cx.emit(BrowserPageViewEvent::StartOpenLink(pg.clone()))
                    });
                if let Some(r) = untracked(|| p.render_part.get()) {
                    sp = sp.render_part(move |k: &SharedString| r.render(k.to_string(), k.clone()));
                }
                sp.into_element()
            }
        }))
}

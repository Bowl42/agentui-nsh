//! Browser: agentui's `src/components/browser.tsx`, written by hand in Rust
//!: tabs, panes (with narrow stacked switching),
//! address bar and start page, tab hover previews and context menus, and page
//! dispatch across web, media, PDF, table, code, diff, terminal, files, custom
//! and start views.
// tsx2rs-override: src/components/browser.tsx#Browser
// source-sha256: 4363a602cb68acdc99b75f169f4c822b9515302d0d0fab6abadccd5ca98b3226
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#BrowserPane
// source-sha256: bac0bf10c89516fc0e6ac08bd90ac4139e903cc863f0828713d60feda1e3d468
// source-rev: 00d0a93

mod gestures;
pub mod model;
pub mod pages;
pub mod tabs;
pub mod toolbar;
pub use model::*;
pub use pages::*;
pub use tabs::*;
pub use toolbar::*;

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use nsh_core::{PointerEvents, element::Renderer, prelude::*};

use crate::{
    components::{
        browser_remote::{BrowserRemoteInput, BrowserRemoteSurface},
        browser_web::{
            BrowserConsoleMessage, BrowserElement as WebElement, BrowserPickOptions, BrowserRecent,
            BrowserWebView,
        },
        image_editor::{ImageMark, ImageSize},
        terminal_viewer::TerminalSession,
    },
    node::Nodes,
    theme::color,
    ui::{
        empty::{
            EmptyMediaVariant, empty, empty_description, empty_header, empty_media, empty_title,
        },
        icon::{IconName, glyph_stroked},
    },
};

/// Props of [`Browser`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserProps {
    /// Unique pairing key for a tab strip mounted outside the Browser.
    pub external_bar_id: Prop<Option<SharedString>>,
    /// Current browser state (`tabs`, `active`, optional `panes`).
    #[prop(default)]
    pub state: Prop<BrowserState>,
    /// Opt-in docking/multi-pane container (`testID="browser-dock"`).
    #[prop(default)]
    pub docking: Prop<bool>,
    /// Hide the built-in tab bar (used by TSX `renderTabBar` hosts).
    #[prop(default)]
    pub hide_tab_bar: Prop<bool>,
    /// Tab strip appearance (`Line` or `Titlebar`).
    #[prop(default)]
    pub tab_appearance: Prop<BrowserTabAppearance>,
    /// Optional start page (enables "+" New tab and replaces empty state).
    pub start: Prop<Option<BrowserStart>>,
    /// Recent addresses shown in web not-running / load-failed notices.
    #[prop(default)]
    pub recent: Prop<Vec<BrowserRecent>>,
    /// Labels.
    #[prop(default)]
    pub labels: Prop<BrowserLabels>,
    /// Whether the caller owns `resolveAddress` (emits `AddressSubmit` instead
    /// of navigating with `resolve_web_address`).
    #[prop(default)]
    pub has_resolve_address: Prop<bool>,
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
    /// Whether caller supplies `pageActions(page)` through `render_part`.
    #[prop(default)]
    pub has_page_actions: Prop<bool>,
    /// Whether caller supplies `pageMenu(page)` through `render_part`.
    #[prop(default)]
    pub has_page_menu: Prop<bool>,
    /// Whether caller supplies `notRunningActions(page)` through `render_part`.
    #[prop(default)]
    pub has_not_running_actions: Prop<bool>,
    /// Whether caller supplies PDF page parts through `render_part`.
    #[prop(default)]
    pub has_pdf_parts: Prop<bool>,
    /// Keys kept by the app while a remote page has focus.
    #[prop(default)]
    pub remote_shortcuts: Prop<Vec<SharedString>>,
    /// Trailing bar actions slot.
    pub actions: Prop<Option<Slot>>,
    /// Rust caller's slot nodes (`"actions"`).
    #[prop(default)]
    pub slot_nodes: Prop<Nodes>,
    /// Renderer for TSX-provided slots.
    pub render_part: Prop<Option<Renderer<SharedString>>>,
    /// Renderer for TSX remote surfaces.
    pub render_remote_surface: Prop<Option<Renderer<BrowserRemoteSurface>>>,
}

/// Imperative methods on [`Browser`] to route async answers back to mounted
/// web pages (`resolve_inspect`, `write_copy`, `reload_tab`).
#[derive(Clone)]
pub struct BrowserMethods {
    page_refs: Rc<RefCell<HashMap<SharedString, ComponentRef<BrowserPageView>>>>,
    tab_refs: Rc<RefCell<HashMap<SharedString, ComponentRef<BrowserPageView>>>>,
}

#[methods]
impl BrowserMethods {
    /// Resolves a caller element inspection on the mounted page `page_id`.
    pub fn resolve_inspect(&self, page_id: SharedString, ticket: f64, element: Option<WebElement>) {
        if let Some(r) = self.page_refs.borrow().get(&page_id)
            && let Some(api) = r.api::<BrowserPageViewMethods>()
        {
            api.resolve_inspect(ticket, element);
        }
    }

    /// Writes a remote selection copy back to the mounted page `page_id`.
    pub fn write_image(&self, page_id: SharedString, copy: f64, uri: SharedString) {
        if let Some(r) = self.page_refs.borrow().get(&page_id)
            && let Some(api) = r.api::<BrowserPageViewMethods>()
        {
            api.write_image(copy, uri);
        }
    }

    /// Writes a remote selection copy back to the mounted page `page_id`.
    pub fn write_copy(
        &self,
        page_id: SharedString,
        copy: f64,
        text: Option<SharedString>,
        html: Option<SharedString>,
    ) {
        if let Some(r) = self.page_refs.borrow().get(&page_id)
            && let Some(api) = r.api::<BrowserPageViewMethods>()
        {
            api.write_copy(copy, text, html);
        }
    }

    /// Reloads the mounted active page of `tab_id`.
    pub fn reload_tab(&self, tab_id: SharedString) {
        if let Some(r) = self.tab_refs.borrow().get(&tab_id)
            && let Some(api) = r.api::<BrowserPageViewMethods>()
        {
            api.reload();
        }
    }
}

/// Events emitted by [`Browser`].
#[allow(
    clippy::large_enum_variant,
    reason = "events cross to JS by value (no Box form)"
)]
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserEvent {
    /// State changed by a user interaction (select, close, move, split, back,
    /// forward, new tab, start link, or default web address submission).
    #[args(state)]
    StateChange(BrowserState),
    /// Address submitted when `has_resolve_address` is `true`.
    AddressSubmit {
        /// Target tab id (`None` from the empty-browser start page).
        tab: Option<SharedString>,
        /// Typed or recent address text.
        address: SharedString,
    },
    /// Reload or Retry requested on a page.
    #[args(page)]
    Reload(BrowserPage),
    /// Web page view changed by the reader.
    WebViewChange {
        /// The web page.
        page: BrowserPage,
        /// New view preferences.
        view: BrowserWebView,
    },
    /// Add to chat pressed on a page or part.
    AddToChat {
        /// The page.
        page: BrowserPage,
        /// Optional part (cell, session, or file).
        part: Option<BrowserChatPart>,
    },
    /// Download pressed on a viewer page.
    #[args(page)]
    Download(BrowserPage),
    /// File opened from a `Files` page.
    OpenFile {
        /// The opened file.
        file: BrowserFile,
        /// Whether to open in a new tab.
        new_tab: bool,
    },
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
        /// Session to stop.
        session: TerminalSession,
    },
    /// Clear terminal requested.
    ClearTerminal {
        /// The terminal page.
        page: BrowserPage,
        /// Session to clear.
        session: TerminalSession,
    },
    /// Start page action card pressed.
    #[args(id)]
    StartAction(SharedString),
    /// Element picked on a web page.
    PickElement {
        /// The web page.
        page: BrowserPage,
        /// Picked element.
        element: WebElement,
        /// Reader request text.
        request: SharedString,
        /// Pick options.
        options: BrowserPickOptions,
    },
    /// Caller element inspection request on a web page.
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
    /// Reader took over from the agent on a web page.
    #[args(page)]
    TakeOver(BrowserPage),
    /// Reader asked agent about a console error.
    AskAgent {
        /// The web page.
        page: BrowserPage,
        /// Console message.
        message: BrowserConsoleMessage,
    },
    /// Refresh network requests pressed on a web page.
    #[args(page)]
    RefreshNetwork(BrowserPage),
    /// Remote input event from a remote web page.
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
    /// Native web view finished loading.
    Loaded,
}

/// agentui's `Browser`: tabbed, optionally split multi-pane workspace hosting
/// web pages, media, PDFs, tables, code, diffs, terminals, folders, custom
/// views, and start pages while keeping hidden tabs and history entries mounted.
#[component(methods = BrowserMethods)]
pub fn Browser(props: BrowserProps, cx: Scope<BrowserEvent>) -> impl IntoElement {
    let p = props;
    let labels = move || p.labels.get();

    let page_refs: Rc<RefCell<HashMap<SharedString, ComponentRef<BrowserPageView>>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let tab_refs: Rc<RefCell<HashMap<SharedString, ComponentRef<BrowserPageView>>>> =
        Rc::new(RefCell::new(HashMap::new()));
    cx.methods(BrowserMethods {
        page_refs: page_refs.clone(),
        tab_refs: tab_refs.clone(),
    });

    // Per-tab web view settings, stage width, and focus-address trigger ticks.
    let web_views = signal(HashMap::<SharedString, BrowserWebView>::new());
    let stage_widths = signal(HashMap::<SharedString, f64>::new());
    let focus_ticks = signal(HashMap::<SharedString, u64>::new());
    let files_expanded = signal(HashMap::<SharedString, Vec<SharedString>>::new());
    let files_selected = signal(HashMap::<SharedString, SharedString>::new());

    // Root width for narrow stacked pane mode (`< panes.len() * 288`).
    let root_width = signal(0.0f32);
    let projected = computed(move || p.state.with(panes_of));
    let pane_list = computed(move || projected.with(|ps| ps.panes.clone()));
    let drag = gestures::Drag::new(p.state, pane_list, cx);
    if let Some(id) = p.external_bar_id.get_untracked() {
        drag.publish(id);
    }
    let widths = gestures::Widths::new(root_width, computed(move || pane_list.with(Vec::len)));
    let is_empty = computed(move || pane_list.with(Vec::is_empty));
    let stacked = computed(move || {
        let count = pane_list.with(Vec::len);
        let w = root_width.get();
        count > 1 && w > 0.0 && w < (count as f32) * PANE_MIN_WIDTH
    });
    let shown_pane_id = computed(move || {
        projected.with(|ps| {
            ps.focused
                .as_ref()
                .filter(|f| ps.panes.iter().any(|pn| &pn.id == *f))
                .cloned()
                .or_else(|| ps.panes.first().map(|pn| pn.id.clone()))
        })
    });
    let is_docked = computed(move || p.docking.get() || pane_list.with(|all| all.len() > 1));

    let emit_state = move |next: BrowserState| {
        cx.emit(BrowserEvent::StateChange(next));
    };

    let submit_address = move |tab: Option<SharedString>, address: SharedString| {
        if p.has_resolve_address.get_untracked() {
            cx.emit(BrowserEvent::AddressSubmit { tab, address });
            return;
        }
        if let Some(page) = resolve_web_address(&address) {
            let current = p.state.get_untracked();
            let next = match tab.as_deref() {
                Some(tid) => navigate_page(&current, page, Some(tid)),
                None => open_page(&current, page),
            };
            emit_state(next);
        }
    };

    let open_start_tab = move || {
        let current = p.state.get_untracked();
        let page = next_start_page(&current, labels().new_tab);
        emit_state(open_page(&current, page));
    };

    let render_empty = move || {
        let has_actions = crate::node::given(p.actions, p.slot_nodes, "actions");
        view()
            .flex_1()
            .min_h_0()
            .flex_col()
            .child(when(
                move || has_actions,
                move || {
                    view()
                        .test_id("browser-bar")
                        .flex_row()
                        .h_12()
                        .flex_shrink_0()
                        .items_center()
                        .justify_end()
                        .gap_1()
                        .ps_2()
                        .pe_3()
                        .child(crate::node::place(p.actions, p.slot_nodes, "actions"))
                },
            ))
            .child(dynamic(move || {
                if let Some(s) = p.start.get() {
                    let mut sp = start_page()
                        .start(s)
                        .show_address(true)
                        .labels(p.labels)
                        .on_submit_address(move |addr: &SharedString| {
                            submit_address(None, addr.clone())
                        })
                        .on_action(move |id: &SharedString| {
                            cx.emit(BrowserEvent::StartAction(id.clone()))
                        })
                        .on_open_link(move |pg: &BrowserPage| {
                            let cur = p.state.get_untracked();
                            emit_state(open_page(&cur, pg.clone()));
                        });
                    if let Some(r) = untracked(|| p.render_part.get()) {
                        sp = sp.render_part(move |k: &SharedString| {
                            r.render(k.to_string(), k.clone())
                        });
                    }
                    sp.into_element()
                } else {
                    empty()
                        .flex_1()
                        .child(
                            empty_header()
                                .child(
                                    empty_media().variant(EmptyMediaVariant::Icon).child(
                                        glyph_stroked(|| IconName::DashboardSquare01, None, "2")
                                            .size(px(20.0))
                                            .accessible(false),
                                    ),
                                )
                                .child(empty_title().child(text(move || labels().nothing_open)))
                                .child(
                                    empty_description()
                                        .child(text(move || labels().nothing_open_hint)),
                                ),
                        )
                        .into_element()
                }
            }))
    };

    let render_panes = {
        let page_refs = page_refs.clone();
        let tab_refs = tab_refs.clone();
        move || {
            let page_refs = page_refs.clone();
            let tab_refs = tab_refs.clone();
            let panes_row = view()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .flex_row()
                .child(each(
                    move || pane_list.get(),
                    |pn| pn.id.clone(),
                    move |pane_sig: ReadSignal<Pane>, pane_idx: ReadSignal<usize>| {
                        let pane_id = untracked(|| pane_sig.with(|pn| pn.id.clone()));
                        let is_hidden_pane = {
                            let pid = pane_id.clone();
                            move || {
                                stacked.get()
                                    && shown_pane_id.with(|s| s.as_ref() != Some(&pid))
                            }
                        };
                        let is_last_visible = {
                            let pid = pane_id.clone();
                            move || {
                                if stacked.get() {
                                    shown_pane_id.with(|s| s.as_ref() == Some(&pid))
                                } else {
                                    pane_idx.get() + 1 == pane_list.with(Vec::len)
                                }
                            }
                        };
                        let pid_focus = pane_id.clone();
                        let page_refs_pane = page_refs.clone();
                        let tab_refs_pane = tab_refs.clone();

                        let area = drag.register(gestures::Region::Pane(pane_id.clone()));
                        view()
                            .relative()
                            .min_w_0()
                            .min_h_0()
                            .flex_col()
                            .style_when(is_hidden_pane, |s| s.hidden())
                            .style_with(move |s| {
                                if stacked.get() || root_width.get() == 0.0 || pane_list.with(Vec::len) == 1 {
                                    s.flex_1()
                                } else {
                                    s.w(px(widths.width(pane_idx.get()))).flex_shrink_0()
                                }
                            })
                            .on_press_down(move |_: &PressEvent| {
                                if stacked.get_untracked()
                                    && shown_pane_id.with_untracked(|s| s.as_ref() != Some(&pid_focus))
                                {
                                    return;
                                }
                                let cur = p.state.get_untracked();
                                let next = focus_pane(&cur, &pid_focus);
                                if next != cur {
                                    emit_state(next);
                                }
                            })
                            // Tab bar (hidden when caller owns it via `hide_tab_bar` in single-pane mode).
                            .child(when(
                                move || !p.hide_tab_bar.get() || pane_list.with(|all| all.len() > 1),
                                move || {
                                    let mut tb = browser_tab_bar()
                                        .pane(move || pane_sig.get())
                                        .panes(move || pane_list.get())
                                        .number(move || pane_idx.get() + 1)
                                        .stacked(move || stacked.get())
                                        .has_new_tab(move || p.start.with(Option::is_some))
                                        .appearance(move || {
                                            if pane_list.with(Vec::len) > 1 {
                                                BrowserTabAppearance::Line
                                            } else {
                                                p.tab_appearance.get()
                                            }
                                        })
                                        .labels(p.labels)
                                        .on_select_tab(move |tid: &SharedString| {
                                            let cur = p.state.get_untracked();
                                            let next = select_tab(&cur, tid);
                                            if next != cur {
                                                emit_state(next);
                                            }
                                        })
                                        .on_close_tab(move |tid: &SharedString| {
                                            let cur = p.state.get_untracked();
                                            let next = close_tab(&cur, tid);
                                            if next != cur {
                                                emit_state(next);
                                            }
                                        })
                                        .on_new_tab(open_start_tab)
                                        .on_focus_pane(move |pid: &SharedString| {
                                            let cur = p.state.get_untracked();
                                            let next = focus_pane(&cur, pid);
                                            if next != cur {
                                                emit_state(next);
                                            }
                                        });
                                    if let Some(r) = untracked(|| p.render_part.get()) {
                                        tb = tb.render_part(move |k: &SharedString| {
                                            r.render(k.to_string(), k.clone())
                                        });
                                    }
                                    if is_last_visible()
                                        && crate::node::given(p.actions, p.slot_nodes, "actions")
                                    {
                                        tb = tb.actions(crate::node::place(
                                            p.actions,
                                            p.slot_nodes,
                                            "actions",
                                        ));
                                    }
                                    tb
                                },
                            ))
                            // Measure the page area directly. A caller's bar may be anywhere.
                            .child(
                                view()
                                    .element_ref(&area)
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .flex_col()
                                    .child(each(
                                        move || pane_sig.with(|pn| pn.tabs.clone()),
                                        |t| t.id.clone(),
                                        move |tab_sig: ReadSignal<BrowserTab>, _| {
                                            let tab_id = untracked(|| tab_sig.with(|t| t.id.clone()));
                                            let pane_tab_test_id = format!("browser-pane:{tab_id}");
                                            let is_active_tab = {
                                                let tid = tab_id.clone();
                                                computed(move || {
                                                    pane_sig.with(|pn| pn.active.as_ref() == Some(&tid))
                                                })
                                            };
                                            let cur_page = computed(move || {
                                                tab_sig.with(|t| t.current().cloned().unwrap_or_default())
                                            });
                                            let show_toolbar = computed(move || {
                                                cur_page.with(|pg| {
                                                    pg.toolbar != Some(false) && !in_viewer(pg)
                                                })
                                            });
                                            let tid_wv = tab_id.clone();
                                            let tab_web_view = move || {
                                                web_views.with(|m| {
                                                    m.get(&tid_wv).cloned().unwrap_or_default()
                                                })
                                            };
                                            let tid_sw = tab_id.clone();
                                            let tab_stage_width = move || {
                                                stage_widths.with(|m| m.get(&tid_sw).copied())
                                            };
                                            let tid_ft = tab_id.clone();
                                            let tab_focus_tick = move || {
                                                focus_ticks.with(|m| m.get(&tid_ft).copied().unwrap_or(0))
                                            };

                                            let tid_tb_back = tab_id.clone();
                                            let tid_tb_fwd = tab_id.clone();
                                            let tid_tb_reload = tab_id.clone();
                                            let tid_tb_submit = tab_id.clone();
                                            let tid_tb_wv = tab_id.clone();
                                            let tab_refs_reload = tab_refs_pane.clone();
                                            let page_refs_tab = page_refs_pane.clone();
                                            let tab_refs_tab = tab_refs_pane.clone();

                                            let tid_pane_press = tab_id.clone();
                                            view()
                                                .test_id(&pane_tab_test_id)
                                                .focusable(false)
                                                .flex_1()
                                                .min_h_0()
                                                .flex_col()
                                                .style_when(move || !is_active_tab.get(), |s| s.hidden())
                                                .on_press(move || {
                                                    let cur = p.state.get_untracked();
                                                    let next = select_tab(&cur, &tid_pane_press);
                                                    if next != cur {
                                                        emit_state(next);
                                                    }
                                                })
                                                // Page toolbar (for web, start, and custom pages without `toolbar: false`).
                                                .child(when(
                                                    move || show_toolbar.get(),
                                                    {
                                                        let tab_web_view = tab_web_view.clone();
                                                        let tab_stage_width = tab_stage_width.clone();
                                                        let tab_focus_tick = tab_focus_tick.clone();
                                                        let tid_tb_back = tid_tb_back.clone();
                                                        let tid_tb_fwd = tid_tb_fwd.clone();
                                                        let tid_tb_reload = tid_tb_reload.clone();
                                                        let tid_tb_submit = tid_tb_submit.clone();
                                                        let tid_tb_wv = tid_tb_wv.clone();
                                                        let tab_refs_reload = tab_refs_reload.clone();
                                                        move || {
                                                            let tid_tb_back = tid_tb_back.clone();
                                                            let tid_tb_fwd = tid_tb_fwd.clone();
                                                            let tid_tb_reload = tid_tb_reload.clone();
                                                            let tid_tb_submit = tid_tb_submit.clone();
                                                            let tid_tb_wv = tid_tb_wv.clone();
                                                            let tab_refs_reload = tab_refs_reload.clone();
                                                            let mut pt = page_toolbar()
                                                                .tab(move || tab_sig.get())
                                                                .web_view(tab_web_view.clone())
                                                                .pickable(move || {
                                                                    p.has_pick.get()
                                                                        && cur_page.with(|pg| {
                                                                            pg.content.web.as_ref().is_some_and(|w| {
                                                                                (w.screenshot.is_none()
                                                                                    && w.remote.is_none())
                                                                                    || p.has_inspect.get()
                                                                            })
                                                                        })
                                                                })
                                                                .stage_width(tab_stage_width.clone())
                                                                .focus_address_tick(tab_focus_tick.clone())
                                                                .labels(p.labels)
                                                                .page_actions_key(move || {
                                                                    p.has_page_actions.get().then(|| {
                                                                        cur_page.with(|pg| pg.id.clone())
                                                                    })
                                                                })
                                                                .on_back(move || {
                                                                    let cur = p.state.get_untracked();
                                                                    emit_state(step_back(
                                                                        &cur,
                                                                        Some(&tid_tb_back),
                                                                    ));
                                                                })
                                                                .on_forward(move || {
                                                                    let cur = p.state.get_untracked();
                                                                    emit_state(step_forward(
                                                                        &cur,
                                                                        Some(&tid_tb_fwd),
                                                                    ));
                                                                })
                                                                .on_reload(move || {
                                                                    if let Some(r) = tab_refs_reload
                                                                        .borrow()
                                                                        .get(&tid_tb_reload)
                                                                        && let Some(api) =
                                                                            r.api::<BrowserPageViewMethods>()
                                                                    {
                                                                        api.reload();
                                                                    }
                                                                    cx.emit(BrowserEvent::Reload(
                                                                        cur_page.get_untracked(),
                                                                    ));
                                                                })
                                                                .on_submit_address(
                                                                    move |addr: &SharedString| {
                                                                        submit_address(
                                                                            Some(tid_tb_submit.clone()),
                                                                            addr.clone(),
                                                                        )
                                                                    },
                                                                )
                                                                .on_web_view_change(
                                                                    move |v: &BrowserWebView| {
                                                                        web_views.update(|m| {
                                                                            m.insert(
                                                                                tid_tb_wv.clone(),
                                                                                v.clone(),
                                                                            );
                                                                        });
                                                                        cx.emit(
                                                                            BrowserEvent::WebViewChange {
                                                                                page: cur_page
                                                                                    .get_untracked(),
                                                                                view: v.clone(),
                                                                            },
                                                                        );
                                                                    },
                                                                );
                                                            if let Some(r) =
                                                                untracked(|| p.render_part.get())
                                                            {
                                                                pt = pt.render_part(
                                                                    move |k: &SharedString| {
                                                                        r.render(
                                                                            k.to_string(),
                                                                            k.clone(),
                                                                        )
                                                                    },
                                                                );
                                                            }
                                                            pt
                                                        }
                                                    },
                                                ))
                                                // History entries kept mounted (`keepMounted`) so Back/Forward retains native state.
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .min_h_0()
                                                        .flex_col()
                                                        .child(each(
                                                            move || {
                                                                tab_sig.with(|t| {
                                                                    t.pages
                                                                        .iter()
                                                                        .enumerate()
                                                                        .map(|(i, pg)| (i, pg.clone()))
                                                                        .collect::<Vec<_>>()
                                                                })
                                                            },
                                                            |(i, pg)| {
                                                                SharedString::from(format!(
                                                                    "{i}:{}",
                                                                    pg.id
                                                                ))
                                                            },
                                                            move |entry: ReadSignal<(usize, BrowserPage)>, _| {
                                                                let (entry_idx, init_pg) =
                                                                    untracked(|| entry.get());
                                                                let page_id = init_pg.id.clone();
                                                                let history_key = SharedString::from(
                                                                    format!(
                                                                        "{}:{entry_idx}:{}",
                                                                        tab_id, page_id
                                                                    ),
                                                                );
                                                                let pv_ref = component_ref::<
                                                                    BrowserPageView,
                                                                >();
                                                                page_refs_tab.borrow_mut().insert(
                                                                    page_id.clone(),
                                                                    pv_ref,
                                                                );
                                                                let is_current_entry = move || {
                                                                    tab_sig.with(|t| {
                                                                        t.index == entry_idx
                                                                    })
                                                                };
                                                                {
                                                                    let tab_refs_sync =
                                                                        tab_refs_tab.clone();
                                                                    let tid_sync = tab_id.clone();
                                                                    let pv_sync = pv_ref;
                                                                    effect(move || {
                                                                        if is_current_entry() {
                                                                            tab_refs_sync
                                                                                .borrow_mut()
                                                                                .insert(
                                                                                    tid_sync.clone(),
                                                                                    pv_sync,
                                                                                );
                                                                        }
                                                                    });
                                                                }
                                                                {
                                                                    let page_refs_drop =
                                                                        page_refs_tab.clone();
                                                                    let pid_drop = page_id.clone();
                                                                    cleanup(move || {
                                                                        page_refs_drop
                                                                            .borrow_mut()
                                                                            .remove(&pid_drop);
                                                                    });
                                                                }

                                                                let tid_back = tab_id.clone();
                                                                let tid_fwd = tab_id.clone();
                                                                let tid_open_link = tab_id.clone();
                                                                let tid_wv_change = tab_id.clone();
                                                                let tid_wv_read = tab_id.clone();
                                                                let tid_open_addr = tab_id.clone();
                                                                let tid_other_addr = tab_id.clone();
                                                                let tid_retry = tab_id.clone();
                                                                let tid_stage_w = tab_id.clone();
                                                                let hk_exp_r = history_key.clone();
                                                                let hk_exp_w = history_key.clone();
                                                                let hk_sel_r = history_key.clone();
                                                                let hk_sel_w = history_key.clone();
                                                                let tab_refs_retry =
                                                                    tab_refs_tab.clone();

                                                                let mut pv = browser_page_view()
                                                                    .component_ref(&pv_ref)
                                                                    .tab(move || tab_sig.get())
                                                                    .page(move || {
                                                                        entry.with(|(_, pg)| {
                                                                            pg.clone()
                                                                        })
                                                                    })
                                                                    .web_view(move || {
                                                                        web_views.with(|m| {
                                                                            m.get(&tid_wv_read)
                                                                                .cloned()
                                                                                .unwrap_or_default()
                                                                        })
                                                                    })
                                                                    .recent(p.recent)
                                                                    .start(p.start)
                                                                    .labels(p.labels)
                                                                    .has_add_to_chat(p.has_add_to_chat)
                                                                    .has_download(p.has_download)
                                                                    .has_open_file(p.has_open_file)
                                                                    .has_mark_image(p.has_mark_image)
                                                                    .has_new_terminal(p.has_new_terminal)
                                                                    .has_stop_terminal(p.has_stop_terminal)
                                                                    .has_clear_terminal(p.has_clear_terminal)
                                                                    .has_pick(p.has_pick)
                                                                    .has_inspect(p.has_inspect)
                                                                    .has_take_over(p.has_take_over)
                                                                    .has_ask_agent(p.has_ask_agent)
                                                                    .has_refresh_network(
                                                                        p.has_refresh_network,
                                                                    )
                                                                    .has_copy_remote_selection(
                                                                        p.has_copy_remote_selection,
                                                                    )
                                                                    .remote_shortcuts(
                                                                        p.remote_shortcuts,
                                                                    )
                                                                    .page_actions_key(move || {
                                                                        p.has_page_actions
                                                                            .get()
                                                                            .then(|| {
                                                                                entry.with(|(_, pg)| {
                                                                                    pg.id.clone()
                                                                                })
                                                                            })
                                                                    })
                                                                    .page_menu_key(move || {
                                                                        p.has_page_menu
                                                                            .get()
                                                                            .then(|| {
                                                                                entry.with(|(_, pg)| {
                                                                                    pg.id.clone()
                                                                                })
                                                                            })
                                                                    })
                                                                    .not_running_actions_key(
                                                                        move || {
                                                                            p.has_not_running_actions
                                                                                .get()
                                                                                .then(|| {
                                                                                    entry.with(
                                                                                        |(_, pg)| {
                                                                                            pg.id
                                                                                                .clone()
                                                                                        },
                                                                                    )
                                                                                })
                                                                        },
                                                                    )
                                                                    .pdf_part_prefix(move || {
                                                                        p.has_pdf_parts
                                                                            .get()
                                                                            .then(|| {
                                                                                entry.with(|(_, pg)| {
                                                                                    pg.id.clone()
                                                                                })
                                                                            })
                                                                    })
                                                                    .initial_expanded(move || {
                                                                        files_expanded.with(|m| {
                                                                            m.get(&hk_exp_r)
                                                                                .cloned()
                                                                                .unwrap_or_default()
                                                                        })
                                                                    })
                                                                    .initial_selected(move || {
                                                                        files_selected.with(|m| {
                                                                            m.get(&hk_sel_r)
                                                                                .cloned()
                                                                        })
                                                                    })
                                                                    .on_back(move || {
                                                                        let cur =
                                                                            p.state.get_untracked();
                                                                        emit_state(step_back(
                                                                            &cur,
                                                                            Some(&tid_back),
                                                                        ));
                                                                    })
                                                                    .on_forward(move || {
                                                                        let cur =
                                                                            p.state.get_untracked();
                                                                        emit_state(step_forward(
                                                                            &cur,
                                                                            Some(&tid_fwd),
                                                                        ));
                                                                    })
                                                                    .on_add_to_chat(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::AddToChat { page, part } = e {
                                                                                cx.emit(BrowserEvent::AddToChat {
                                                                                    page: page.clone(),
                                                                                    part: part.clone(),
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_download(
                                                                        move |pg: &BrowserPage| {
                                                                            cx.emit(
                                                                                BrowserEvent::Download(
                                                                                    pg.clone(),
                                                                                ),
                                                                            )
                                                                        },
                                                                    )
                                                                    .on_open_file(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::OpenFile { file, new_tab } = e {
                                                                                cx.emit(BrowserEvent::OpenFile {
                                                                                    file: file.clone(),
                                                                                    new_tab: *new_tab,
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_files_expanded_change(
                                                                        move |list: &Vec<SharedString>| {
                                                                            files_expanded.update(|m| {
                                                                                m.insert(
                                                                                    hk_exp_w.clone(),
                                                                                    list.clone(),
                                                                                );
                                                                            });
                                                                        },
                                                                    )
                                                                    .on_files_select(
                                                                        move |path: &SharedString| {
                                                                            files_selected.update(|m| {
                                                                                m.insert(
                                                                                    hk_sel_w.clone(),
                                                                                    path.clone(),
                                                                                );
                                                                            });
                                                                        },
                                                                    )
                                                                    .on_mark_image(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::MarkImage { page, marks, size } = e {
                                                                                cx.emit(BrowserEvent::MarkImage {
                                                                                    page: page.clone(),
                                                                                    marks: marks.clone(),
                                                                                    size: *size,
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_new_terminal(
                                                                        move |pg: &BrowserPage| {
                                                                            cx.emit(
                                                                                BrowserEvent::NewTerminal(
                                                                                    pg.clone(),
                                                                                ),
                                                                            )
                                                                        },
                                                                    )
                                                                    .on_stop_terminal(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::StopTerminal { page, session } = e {
                                                                                cx.emit(BrowserEvent::StopTerminal {
                                                                                    page: page.clone(),
                                                                                    session: session.clone(),
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_clear_terminal(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::ClearTerminal { page, session } = e {
                                                                                cx.emit(BrowserEvent::ClearTerminal {
                                                                                    page: page.clone(),
                                                                                    session: session.clone(),
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_start_action(
                                                                        move |id: &SharedString| {
                                                                            cx.emit(
                                                                                BrowserEvent::StartAction(
                                                                                    id.clone(),
                                                                                ),
                                                                            )
                                                                        },
                                                                    )
                                                                    .on_start_open_link(
                                                                        move |pg: &BrowserPage| {
                                                                            let cur = p.state.get_untracked();
                                                                            emit_state(navigate_page(
                                                                                &cur,
                                                                                pg.clone(),
                                                                                Some(&tid_open_link),
                                                                            ));
                                                                        },
                                                                    )
                                                                    .on_web_view_change(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::WebViewChange { page, view } = e {
                                                                                web_views.update(|m| {
                                                                                    m.insert(
                                                                                        tid_wv_change.clone(),
                                                                                        view.clone(),
                                                                                    );
                                                                                });
                                                                                cx.emit(BrowserEvent::WebViewChange {
                                                                                    page: page.clone(),
                                                                                    view: view.clone(),
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_pick_element(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::PickElement { page, element, request, options } = e {
                                                                                cx.emit(BrowserEvent::PickElement {
                                                                                    page: page.clone(),
                                                                                    element: element.clone(),
                                                                                    request: request.clone(),
                                                                                    options: *options,
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_inspect_request(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::InspectRequest { page, ticket, x, y } = e {
                                                                                cx.emit(BrowserEvent::InspectRequest {
                                                                                    page: page.clone(),
                                                                                    ticket: *ticket,
                                                                                    x: *x,
                                                                                    y: *y,
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_take_over(
                                                                        move |pg: &BrowserPage| {
                                                                            cx.emit(
                                                                                BrowserEvent::TakeOver(
                                                                                    pg.clone(),
                                                                                ),
                                                                            )
                                                                        },
                                                                    )
                                                                    .on_ask_agent(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::AskAgent { page, message } = e {
                                                                                cx.emit(BrowserEvent::AskAgent {
                                                                                    page: page.clone(),
                                                                                    message: message.clone(),
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_refresh_network(
                                                                        move |pg: &BrowserPage| {
                                                                            cx.emit(
                                                                                BrowserEvent::RefreshNetwork(
                                                                                    pg.clone(),
                                                                                ),
                                                                            )
                                                                        },
                                                                    )
                                                                    .on_remote_input(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::RemoteInput { page, input } = e {
                                                                                cx.emit(BrowserEvent::RemoteInput {
                                                                                    page: page.clone(),
                                                                                    input: input.clone(),
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_copy_remote_selection(
                                                                        move |e: &BrowserPageViewEvent| {
                                                                            if let BrowserPageViewEvent::CopyRemoteSelection { page, action, copy } = e {
                                                                                cx.emit(BrowserEvent::CopyRemoteSelection {
                                                                                    page: page.clone(),
                                                                                    action: action.clone(),
                                                                                    copy: *copy,
                                                                                });
                                                                            }
                                                                        },
                                                                    )
                                                                    .on_open_address(
                                                                        move |addr: &SharedString| {
                                                                            submit_address(
                                                                                Some(tid_open_addr.clone()),
                                                                                addr.clone(),
                                                                            )
                                                                        },
                                                                    )
                                                                    .on_other_address(move || {
                                                                        focus_ticks.update(|m| {
                                                                            let c = m
                                                                                .entry(
                                                                                    tid_other_addr
                                                                                        .clone(),
                                                                                )
                                                                                .or_insert(0);
                                                                            *c += 1;
                                                                        });
                                                                    })
                                                                    .on_retry(move || {
                                                                        if let Some(r) = tab_refs_retry
                                                                            .borrow()
                                                                            .get(&tid_retry)
                                                                            && let Some(api) =
                                                                                r.api::<BrowserPageViewMethods>()
                                                                        {
                                                                            api.reload();
                                                                        }
                                                                        cx.emit(BrowserEvent::Reload(
                                                                            entry.with(|(_, pg)| {
                                                                                pg.clone()
                                                                            }),
                                                                        ));
                                                                    })
                                                                    .on_stage_width(move |w: &f64| {
                                                                        stage_widths.update(|m| {
                                                                            m.insert(
                                                                                tid_stage_w.clone(),
                                                                                *w,
                                                                            );
                                                                        });
                                                                    })
                                                                    .on_loaded(move || {
                                                                        cx.emit(BrowserEvent::Loaded)
                                                                    });
                                                                if let Some(r) =
                                                                    untracked(|| p.render_part.get())
                                                                {
                                                                    pv = pv.render_part(
                                                                        move |k: &SharedString| {
                                                                            r.render(
                                                                                k.to_string(),
                                                                                k.clone(),
                                                                            )
                                                                        },
                                                                    );
                                                                }
                                                                if let Some(rrs) = untracked(|| {
                                                                    p.render_remote_surface.get()
                                                                }) {
                                                                    pv = pv.render_remote_surface(
                                                                        move |s: &BrowserRemoteSurface| {
                                                                            let s = s.clone();
                                                                            rrs.render(
                                                                                format!(
                                                                                    "remote:{}",
                                                                                    s.key
                                                                                ),
                                                                                s,
                                                                            )
                                                                        },
                                                                    );
                                                                }

                                                                view()
                                                                    .flex_1()
                                                                    .min_h_0()
                                                                    .flex_col()
                                                                    .style_when(
                                                                        move || !is_current_entry(),
                                                                        |s| s.hidden(),
                                                                    )
                                                                    .child(pv)
                                                            },
                                                        )),
                                                )
                                        },
                                    ))
                                    .child(drag.overlay(pane_id, false)),
                            )
                            .child(when(
                                move || pane_idx.get() > 0 && !stacked.get(),
                                move || widths.handle(pane_idx, move || labels().resize_panes),
                            ))
                    },
                ));

            view()
                .relative()
                .flex_1()
                .min_h_0()
                .flex_col()
                .child(panes_row)
                .child(when(
                    move || is_docked.get(),
                    || {
                        view()
                            .test_id("browser-dock")
                            .pointer_events(PointerEvents::None)
                            .accessible(false)
                            .absolute()
                            .inset_0()
                    },
                ))
        }
    };

    let root = view()
        .flex_1()
        .min_h_0()
        .flex_col()
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 0.0 && (root_width.get_untracked() - b.size.width.0).abs() > 0.5 {
                root_width.set(b.size.width.0);
            }
        })
        .child(dynamic(move || {
            if is_empty.get() {
                render_empty().into_element()
            } else {
                render_panes().into_element()
            }
        }));
    if untracked(|| p.hide_tab_bar.get()) {
        root
    } else {
        root.test_id("browser")
    }
}

//! Browser toolbars, address bar, and start page: agentui's
//! `src/components/browser.tsx` (`BrowserToolbar`, `BrowserToolbarButton`,
//! `AddressText`, `PageToolbar`, `StartPage`).
// tsx2rs-override: src/components/browser.tsx#BrowserToolbar
// source-sha256: c9c04ee2823d05ba5f43e9810680420579b3006f86f4a46aeab4b7164abe539d
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#AddressText
// source-sha256: 247074ec313e8c2a064cbf80b0f0b98b153f94979986d091e8e2fbaccd3ad9cf
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#PageToolbar
// source-sha256: b008f241dc7a59ad3e8964ff6f843efa519defc0f1ace643a4816e203233ccb7
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#StartPage
// source-sha256: 9b7925427889524dfa683791ade2ee39a84b6c12c7b731c3755c3ab78a709ae7
// source-rev: 00d0a93

use nsh_core::{
    Cursor, LineHeight, PointerEvents,
    element::{Idiom, Renderer},
    prelude::*,
};

use super::model::{
    BrowserContentKind, BrowserLabels, BrowserPage, BrowserStart, BrowserStartAction,
    BrowserStartLink, BrowserTab, default_page_icon, split_address_display,
};
use crate::scroll::scroll;
use crate::{
    components::{
        browser_web::{BrowserWebView, browser_address_status, browser_web_tools},
        viewer::{viewer_tool, viewer_tool_group},
    },
    node::{Content, Nodes},
    platform::idiom,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant},
        icon::{IconName, glyph_stroked},
        input_group::{input_group, input_group_addon},
        kbd::kbd,
    },
};

/// The props of [`BrowserToolbarButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserToolbarButtonProps {
    /// Button variant (default `Ghost`).
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// Button size (default `IconSm`).
    #[prop(default = ButtonSize::IconSm)]
    pub size: Prop<ButtonSize>,
    /// Accessible name and tooltip label.
    pub label: Prop<SharedString>,
    /// Optional icon glyph (when provided instead of child elements).
    pub icon: Prop<Option<IconName>>,
    /// Pressed toggle state (`aria-pressed`).
    pub pressed: Prop<Option<bool>>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Current item marker (`aria-current`).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Expanded disclosure state (`aria-expanded`).
    pub expanded: Prop<Option<bool>>,
    /// Busy state (`aria-busy`).
    #[prop(default)]
    pub busy: Prop<bool>,
    /// Extra press hit slop on each side in points.
    #[prop(default)]
    pub hit_slop: Prop<f32>,
    /// Optional child content (used when `icon` is absent).
    pub children: Prop<Children>,
}

/// The events of [`BrowserToolbarButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserToolbarButtonEvent {
    /// It was pressed (`onPress`/`onClick`).
    Press,
}

/// A button of a browser toolbar (agentui's `BrowserToolbarButton = ViewerTool`).
#[component]
pub fn BrowserToolbarButton(
    props: BrowserToolbarButtonProps,
    cx: Scope<BrowserToolbarButtonEvent>,
) -> impl IntoElement {
    viewer_tool()
        .variant(props.variant)
        .size(props.size)
        .label(props.label)
        .pressed(props.pressed)
        .disabled(props.disabled)
        .current(props.current)
        .expanded(props.expanded)
        .busy(props.busy)
        .hit_slop(props.hit_slop)
        .on_press(move || cx.emit(BrowserToolbarButtonEvent::Press))
        .child(
            when(
                move || props.icon.with(Option::is_some),
                move || {
                    glyph_stroked(
                        move || props.icon.get().unwrap_or(IconName::ArrowLeft01),
                        None,
                        "2",
                    )
                    .size(px(16.0))
                    .accessible(false)
                },
            )
            .otherwise(move || view().child(props.children)),
        )
}

/// The props of [`BrowserToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserToolbarProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// A toolbar under the tabs (agentui's `BrowserToolbar`): a [`ViewerToolbar`]
/// with a bottom hairline border and `toolbar` role.
#[component]
pub fn BrowserToolbar(props: BrowserToolbarProps) -> impl IntoElement {
    crate::slot::provide("viewer-toolbar");
    view()
        .test_id("browser-toolbar")
        .role(AccessibilityRole::Toolbar)
        .flex_row()
        .h_11()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_3()
        .border_b(px(1.0))
        .style_with(|s| {
            s.border_color(color::border())
                .text_color(color::foreground())
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// Renders a page's icon (custom TSX slot via `render_part`, Rust `Content`, or
/// default icon for its content kind).
pub(crate) fn render_page_icon(
    page: &BrowserPage,
    size: f32,
    render_part: Option<Renderer<SharedString>>,
) -> AnyElement {
    if let (Some(key), Some(renderer)) = (page.icon_key.as_ref(), render_part) {
        let full = SharedString::from(format!("icon:{key}"));
        return view()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .child(renderer.render(full.to_string(), full))
            .into_element();
    }
    if let Some(content) = page.icon.as_ref() {
        match content {
            Content::Text(t) => return text(t.clone()).into_element(),
            Content::Node(n) => return n.place().into_element(),
            Content::None => {}
        }
    }
    let name = default_page_icon(page.content.kind);
    glyph_stroked(move || name, None, "2")
        .size(px(size))
        .accessible(false)
        .into_element()
}

/// Compact address display overlay (agentui's `AddressText`): strips the
/// scheme, renders host muted and path in foreground, hidden while focused or
/// empty.
pub(crate) fn address_text_view(
    address: impl Fn() -> SharedString + Copy + 'static,
    visible: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    when(visible, move || {
        let addr = address();
        let parts = split_address_display(&addr).map(|(h, p)| (h.to_string(), p.to_string()));
        view()
            .test_id("browser-address-display")
            .pointer_events(PointerEvents::None)
            .accessible(false)
            .absolute()
            .inset_0()
            .flex_row()
            .items_center()
            .min_w_0()
            .overflow_hidden()
            .px_2()
            .child(match parts {
                Some((host, path)) => view()
                    .flex_row()
                    .min_w_0()
                    .overflow_hidden()
                    .child(text(host).number_of_lines(1).style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .text_color(color::muted_foreground())
                    }))
                    .child(when(
                        {
                            let has_path = !path.is_empty();
                            move || has_path
                        },
                        {
                            let path = path.clone();
                            move || {
                                text(path.clone())
                                    .flex_shrink(1.0)
                                    .min_w_0()
                                    .number_of_lines(1)
                                    .style_with(|s| {
                                        s.text_size(px(number::text_xs()))
                                            .text_color(color::foreground())
                                    })
                            }
                        },
                    ))
                    .into_element(),
                None => text(addr)
                    .flex_shrink(1.0)
                    .min_w_0()
                    .number_of_lines(1)
                    .style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .text_color(color::foreground())
                    })
                    .into_element(),
            })
    })
}

/// Props for [`PageToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageToolbarProps {
    /// The active tab.
    pub tab: Prop<BrowserTab>,
    /// Current web view preferences for this tab (used when `page.content.kind == Web`).
    #[prop(default)]
    pub web_view: Prop<BrowserWebView>,
    /// Whether element picking is available for this web page.
    #[prop(default)]
    pub pickable: Prop<bool>,
    /// Current stage width of the web page (for the Viewport menu's fill width).
    pub stage_width: Prop<Option<f64>>,
    /// Counter bumped by `BrowserWebPageEvent::OtherAddress` to focus the address field.
    #[prop(default)]
    pub focus_address_tick: Prop<u64>,
    /// Labels.
    #[prop(default)]
    pub labels: Prop<BrowserLabels>,
    /// Optional page-level actions placed after the web tools island.
    pub page_actions: Prop<Option<Slot>>,
    /// Rust caller's slot nodes (`"page_actions"`).
    #[prop(default)]
    pub slot_nodes: Prop<Nodes>,
    /// Renderer for TSX-provided slots (icons, page actions).
    pub render_part: Prop<Option<Renderer<SharedString>>>,
    /// Optional key for TSX `pageActions(page)` rendered via `render_part`.
    pub page_actions_key: Prop<Option<SharedString>>,
}

/// Events of [`PageToolbar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PageToolbarEvent {
    /// Back button pressed.
    Back,
    /// Forward button pressed.
    Forward,
    /// Reload button pressed.
    Reload,
    /// User submitted a typed address.
    #[args(address)]
    SubmitAddress(SharedString),
    /// Web tools changed the view.
    #[args(view)]
    WebViewChange(BrowserWebView),
}

/// Toolbar over a non-viewer page (web, start, custom): Back/Forward/Reload
/// island, editable or read-only address pill with compact display overlay,
/// `BrowserWebTools` island on web pages, and caller `page_actions`.
#[component]
pub fn PageToolbar(props: PageToolbarProps, cx: Scope<PageToolbarEvent>) -> impl IntoElement {
    let p = props;
    let labels = move || p.labels.get();
    let page = computed(move || p.tab.with(|t| t.current().cloned().unwrap_or_default()));
    let is_web = computed(move || page.with(|pg| pg.content.kind == BrowserContentKind::Web));
    let is_start = computed(move || page.with(|pg| pg.content.kind == BrowserContentKind::Start));
    let editable = computed(move || is_web.get() || is_start.get());
    let location = computed(move || {
        page.with(|pg| {
            if pg.content.kind == BrowserContentKind::Start {
                SharedString::default()
            } else if let Some(loc) = pg.location.as_ref() {
                loc.clone()
            } else if let Some(web) = pg.content.web.as_ref() {
                web.url.clone()
            } else {
                pg.title.clone()
            }
        })
    });

    let draft = signal(untracked(|| location.get()));
    let focused = signal(false);
    let keyboard_ring = signal(false);
    let pointer_down = signal(false);
    let opened = signal(false);
    let last_page_key = signal(untracked(|| {
        p.tab
            .with(|t| (t.id.clone(), t.index, t.current().map(|pg| pg.id.clone())))
    }));
    let last_location = signal(untracked(|| location.get()));
    let address_ref = element_ref();

    // Keep draft synced when navigating to a different page or when the page's
    // location updates externally (e.g. WebView redirect or resolver).
    effect(move || {
        let key = p
            .tab
            .with(|t| (t.id.clone(), t.index, t.current().map(|pg| pg.id.clone())));
        let loc = location.get();
        if last_page_key.get_untracked() != key || last_location.get_untracked() != loc {
            last_page_key.set(key);
            last_location.set(loc.clone());
            draft.set(loc);
        }
    });

    // Focus the address field automatically when a fresh start tab mounts on
    // desktop (not touch), suppressing the keyboard focus ring on initial mount.
    let did_autofocus = signal(false);
    let autofocus_ref = address_ref;
    effect(move || {
        let start_now = is_start.get();
        let is_touch = matches!(idiom(), Idiom::Phone | Idiom::Pad);
        if start_now && !is_touch && !did_autofocus.get_untracked() {
            did_autofocus.set(true);
            opened.set(false);
            let r = autofocus_ref;
            set_timeout(std::time::Duration::ZERO, move || {
                r.focus();
                opened.set(true);
            });
        } else if !start_now {
            did_autofocus.set(false);
            opened.set(true);
        } else {
            opened.set(true);
        }
    });

    // Focus the address field when `BrowserWebPageEvent::OtherAddress` triggers.
    let last_focus_tick = signal(untracked(|| p.focus_address_tick.get()));
    let focus_tick_ref = address_ref;
    effect(move || {
        let tick = p.focus_address_tick.get();
        if tick != last_focus_tick.get_untracked() {
            last_focus_tick.set(tick);
            focus_tick_ref.focus();
            focus_tick_ref.select_all();
        }
    });

    let shown_address = move || {
        if editable.get() {
            draft.get()
        } else {
            location.get()
        }
    };
    let show_overlay = move || !focused.get() && !shown_address().is_empty();

    browser_toolbar()
        .test_id("browser-web-toolbar")
        // History island: Back, Forward, and (on web pages) Reload.
        .child(
            viewer_tool_group()
                .child(
                    browser_toolbar_button()
                        .label(move || labels().back)
                        .disabled(move || !p.tab.with(BrowserTab::can_go_back))
                        .on_press(move || cx.emit(PageToolbarEvent::Back))
                        .child(
                            glyph_stroked(|| IconName::ArrowLeft01, None, "2")
                                .size(px(16.0))
                                .accessible(false),
                        ),
                )
                .child(
                    browser_toolbar_button()
                        .label(move || labels().forward)
                        .disabled(move || !p.tab.with(BrowserTab::can_go_forward))
                        .on_press(move || cx.emit(PageToolbarEvent::Forward))
                        .child(
                            glyph_stroked(|| IconName::ArrowRight01, None, "2")
                                .size(px(16.0))
                                .accessible(false),
                        ),
                )
                .child(when(
                    move || is_web.get(),
                    move || {
                        browser_toolbar_button()
                            .label(move || labels().reload)
                            .on_press(move || cx.emit(PageToolbarEvent::Reload))
                            .child(
                                glyph_stroked(|| IconName::Refresh, None, "2")
                                    .size(px(16.0))
                                    .accessible(false),
                            )
                    },
                )),
        )
        // Address pill.
        .child(
            view()
                .flex_1()
                .min_w_0()
                .px_1()
                .on_press_down(move |_: &PressEvent| pointer_down.set(true))
                .child(
                    input_group()
                        .h_9()
                        .flex_1()
                        .min_w_0()
                        .rounded_full()
                        .px_1()
                        .shadow_none()
                        .style_with(move |s| {
                            let s = s
                                .border_color(AdaptiveColor::TRANSPARENT)
                                .bg(color::muted())
                                .dark(|d| d.bg(color::muted()));
                            if keyboard_ring.get() {
                                s.outline(px(1.0)).outline_color(color::ring())
                            } else {
                                s.outline_none()
                            }
                        })
                        .child(dynamic(move || {
                            if is_web.get() {
                                let running =
                                    page.with(|pg| pg.content.web.as_ref().and_then(|w| w.running));
                                browser_address_status()
                                    .running(running)
                                    .labels(move || labels().web)
                                    .into_element()
                            } else if is_start.get() {
                                input_group_addon()
                                    .child(
                                        glyph_stroked(|| IconName::Search01, None, "2")
                                            .size(px(16.0))
                                            .accessible(false),
                                    )
                                    .into_element()
                            } else {
                                let pg = untracked(|| page.get());
                                let rp = untracked(|| p.render_part.get());
                                input_group_addon()
                                    .child(render_page_icon(&pg, 16.0, rp))
                                    .into_element()
                            }
                        }))
                        .child(
                            view()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .justify_center()
                                .child(
                                    nsh_core::element::input()
                                        .element_ref(&address_ref)
                                        .test_id("browser-address")
                                        .label(move || labels().address)
                                        .placeholder(move || {
                                            labels().address_placeholder.to_string()
                                        })
                                        .readonly(move || !editable.get())
                                        .select_text_on_focus(true)
                                        .value(move || shown_address().to_string())
                                        .on_change(move |v: &str| {
                                            if editable.get_untracked() {
                                                draft.set(SharedString::from(v.to_string()));
                                            }
                                        })
                                        .on_submit(move |v: &str| {
                                            if editable.get_untracked() {
                                                cx.emit(PageToolbarEvent::SubmitAddress(
                                                    SharedString::from(v.to_string()),
                                                ));
                                                // Restore the displayed location if the caller rejects the
                                                // address; an accepted navigation updates `draft` via effect.
                                                draft.set(location.get_untracked());
                                            }
                                        })
                                        .on_focus(move || {
                                            focused.set(true);
                                            keyboard_ring.set(
                                                opened.get_untracked()
                                                    && !pointer_down.get_untracked(),
                                            );
                                        })
                                        .on_blur(move || {
                                            focused.set(false);
                                            pointer_down.set(false);
                                            keyboard_ring.set(false);
                                        })
                                        .w_full()
                                        .h_full()
                                        .px_2()
                                        .bg(AdaptiveColor::TRANSPARENT)
                                        .outline_none()
                                        .style_with(move |s| {
                                            let s = s.text_size(px(number::text_xs()));
                                            if show_overlay() {
                                                s.text_color(AdaptiveColor::TRANSPARENT)
                                            } else {
                                                s.text_color(color::foreground())
                                            }
                                        }),
                                )
                                .child(address_text_view(shown_address, show_overlay)),
                        ),
                ),
        )
        // Web page tools island (on web pages only).
        .child(when(
            move || is_web.get(),
            move || {
                viewer_tool_group().child(
                    browser_web_tools()
                        .content(move || page.with(|pg| pg.content.web.clone().unwrap_or_default()))
                        .view(move || p.web_view.get())
                        .pickable(move || p.pickable.get())
                        .stage_width(move || p.stage_width.get().unwrap_or(0.0))
                        .labels(move || labels().web)
                        .on_view_change(move |v: &BrowserWebView| {
                            cx.emit(PageToolbarEvent::WebViewChange(v.clone()))
                        }),
                )
            },
        ))
        // Caller pageActions slot.
        .child(dynamic(move || {
            if let (Some(key), Some(renderer)) = (p.page_actions_key.get(), p.render_part.get()) {
                let full = SharedString::from(format!("page-actions:{key}"));
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .child(renderer.render(full.to_string(), full))
                    .into_element()
            } else if crate::node::given(p.page_actions, p.slot_nodes, "page_actions") {
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .child(crate::node::place(
                        p.page_actions,
                        p.slot_nodes,
                        "page_actions",
                    ))
                    .into_element()
            } else {
                view().hidden().into_element()
            }
        }))
}

/// Props for [`StartPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StartPageProps {
    /// Start page data (actions, suggested tiles, recent rows).
    #[prop(default)]
    pub start: Prop<BrowserStart>,
    /// Whether to show its own address bar (true when no tabs are open).
    #[prop(default)]
    pub show_address: Prop<bool>,
    /// Labels.
    #[prop(default)]
    pub labels: Prop<BrowserLabels>,
    /// Optional renderer for TSX-provided icons/parts.
    pub render_part: Prop<Option<Renderer<SharedString>>>,
}

/// Events of [`StartPage`].
#[derive(Debug, Clone, PartialEq, Event)]
// An event's payload is its listener's argument: boxing one changes the public event API.
#[allow(clippy::large_enum_variant)]
pub enum StartPageEvent {
    /// Address submitted from the empty-browser start page address bar.
    #[args(address)]
    SubmitAddress(SharedString),
    /// A quick action card was pressed (its `id`).
    #[args(id)]
    Action(SharedString),
    /// A suggested or recent link was pressed (its [`BrowserPage`]).
    #[args(page)]
    OpenLink(BrowserPage),
}

/// A new tab's start page, or the empty browser's home page (agentui's
/// `StartPage`): optional address bar, quick action cards, suggested tiles, and
/// recent page rows inside a 784pt max-width centered column.
#[component]
pub fn StartPage(props: StartPageProps, cx: Scope<StartPageEvent>) -> impl IntoElement {
    let p = props;
    let labels = move || p.labels.get();
    let address = signal(SharedString::default());
    let container_width = signal(800.0f32);

    let render_content_text = |c: &Content| -> AnyElement {
        match c {
            Content::Text(t) => text(t.clone()).into_element(),
            Content::Node(n) => n.place().into_element(),
            Content::None => view().hidden().into_element(),
        }
    };

    scroll()
        .flex_1()
        .min_h_0()
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 0.0 {
                container_width.set(b.size.width.0);
            }
        })
        .child(
            view()
                .test_id("browser-start")
                .mx(Length::Auto)
                .w_full()
                .max_w(px(784.0))
                .flex_col()
                .gap_8()
                .px_4()
                .py_12()
                // Own address bar when no tab bar/toolbar is present.
                .child(when(
                    move || p.show_address.get(),
                    move || {
                        input_group()
                            .h_10()
                            .rounded_full()
                            .ps_2()
                            .shadow_none()
                            .style_with(|s| {
                                s.border_color(AdaptiveColor::TRANSPARENT)
                                    .bg(color::muted())
                                    .dark(|d| d.bg(color::muted()))
                            })
                            .child(
                                input_group_addon().child(
                                    glyph_stroked(|| IconName::Search01, None, "2")
                                        .size(px(16.0))
                                        .accessible(false),
                                ),
                            )
                            .child(
                                nsh_core::element::input()
                                    .test_id("browser-address")
                                    .label(move || labels().address)
                                    .placeholder(move || labels().address_placeholder.to_string())
                                    .value(move || address.get().to_string())
                                    .on_change(move |v: &str| {
                                        address.set(SharedString::from(v.to_string()))
                                    })
                                    .on_submit(move |v: &str| {
                                        cx.emit(StartPageEvent::SubmitAddress(SharedString::from(
                                            v.to_string(),
                                        )))
                                    })
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .px_2()
                                    .bg(AdaptiveColor::TRANSPARENT)
                                    .outline_none()
                                    .style_with(|s| {
                                        s.text_size(px(number::text_sm()))
                                            .text_color(color::foreground())
                                    }),
                            )
                    },
                ))
                // Quick action cards.
                .child(when(
                    move || p.start.with(|s| !s.actions.is_empty()),
                    move || {
                        view()
                            .test_id("browser-start-actions")
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(each(
                                move || p.start.with(|s| s.actions.clone()),
                                |a| a.id.clone(),
                                move |action: ReadSignal<BrowserStartAction>, _| {
                                    let a = untracked(|| action.get());
                                    let id = a.id.clone();
                                    let label = a.label.clone();
                                    let shortcut = a.shortcut.clone();
                                    let rp = untracked(|| p.render_part.get());
                                    let icon_el =
                                        if let (Some(key), Some(r)) = (a.icon_key.as_ref(), rp) {
                                            let full =
                                                SharedString::from(format!("start-action:{key}"));
                                            Some(
                                                view()
                                                    .flex_shrink_0()
                                                    .style_with(|s| {
                                                        s.text_color(color::muted_foreground())
                                                    })
                                                    .child(r.render(full.to_string(), full))
                                                    .into_element(),
                                            )
                                        } else {
                                            a.icon.as_ref().map(|c| {
                                                view()
                                                    .flex_shrink_0()
                                                    .style_with(|s| {
                                                        s.text_color(color::muted_foreground())
                                                    })
                                                    .child(render_content_text(c))
                                                    .into_element()
                                            })
                                        };
                                    nsh_base::button()
                                        .accessibility_label(label.clone())
                                        .on_press(move || {
                                            cx.emit(StartPageEvent::Action(id.clone()))
                                        })
                                        .flex_row()
                                        .h_11()
                                        .items_center()
                                        .gap_3()
                                        .px_4()
                                        .cursor(Cursor::Pointer)
                                        .style_with(move |s| {
                                            let s = s
                                                .rounded(px(number::radius_xl()))
                                                .bg(color::muted().opacity(0.5))
                                                .text_color(color::foreground())
                                                .text_size(px(number::text_sm()));
                                            if container_width.get() >= 448.0 {
                                                s.w(relative(0.48)).flex_grow(1.0)
                                            } else {
                                                s.w_full()
                                            }
                                        })
                                        .hover(|s| s.style_with(|s| s.bg(color::muted())))
                                        .when_some(icon_el, |el, ic| el.child(ic))
                                        .child(text(label).flex_1().min_w_0().number_of_lines(1))
                                        .when_some(shortcut, |el, sc| {
                                            el.child(
                                                view().accessible(false).child(
                                                    kbd()
                                                        .style_with(|s| {
                                                            s.bg(color::background().opacity(0.6))
                                                        })
                                                        .child(text(sc)),
                                                ),
                                            )
                                        })
                                },
                            ))
                    },
                ))
                // Suggested tiles.
                .child(when(
                    move || p.start.with(|s| !s.suggested.is_empty()),
                    move || {
                        view()
                            .role(AccessibilityRole::Region)
                            .label(move || labels().suggested)
                            .flex_col()
                            .gap_3()
                            .child(
                                text(move || labels().suggested)
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(|s| {
                                        s.text_size(px(number::text_sm()))
                                            .text_color(color::foreground())
                                    }),
                            )
                            .child(view().flex_row().flex_wrap().gap_1().child(each(
                                move || p.start.with(|s| s.suggested.clone()),
                                |link| link.page.id.clone(),
                                move |link: ReadSignal<BrowserStartLink>, _| {
                                    let pg = untracked(|| link.with(|l| l.page.clone()));
                                    let title = pg.title.clone();
                                    let rp = untracked(|| p.render_part.get());
                                    let icon_el = render_page_icon(&pg, 20.0, rp);
                                    let pg_click = pg.clone();
                                    nsh_base::button()
                                        .accessibility_label(title.clone())
                                        .on_press(move || {
                                            cx.emit(StartPageEvent::OpenLink(pg_click.clone()))
                                        })
                                        .flex_col()
                                        .items_center()
                                        .gap_2()
                                        .px_2()
                                        .py_3()
                                        .cursor(Cursor::Pointer)
                                        .style_with(move |s| {
                                            let cols = if container_width.get() >= 512.0 {
                                                0.24
                                            } else {
                                                0.32
                                            };
                                            s.w(relative(cols))
                                                .rounded(px(number::radius_xl()))
                                                .text_color(color::foreground())
                                                .text_size(px(number::text_sm()))
                                        })
                                        .hover(|s| s.style_with(|s| s.bg(color::muted())))
                                        .child(
                                            view()
                                                .size_10()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .style_with(|s| {
                                                    s.bg(color::muted())
                                                        .text_color(color::muted_foreground())
                                                })
                                                .child(icon_el),
                                        )
                                        .child(
                                            text(title).w_full().text_center().number_of_lines(1),
                                        )
                                },
                            )))
                    },
                ))
                // Recent rows.
                .child(when(
                    move || p.start.with(|s| !s.recent.is_empty()),
                    move || {
                        view()
                            .role(AccessibilityRole::Region)
                            .label(move || labels().recent_pages)
                            .flex_col()
                            .gap_2()
                            .child(
                                text(move || labels().recent_pages)
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(|s| {
                                        s.text_size(px(number::text_sm()))
                                            .text_color(color::foreground())
                                    }),
                            )
                            .child(view().flex_col().child(each(
                                move || p.start.with(|s| s.recent.clone()),
                                |link| link.page.id.clone(),
                                move |link: ReadSignal<BrowserStartLink>, idx| {
                                    let l = untracked(|| link.get());
                                    let title = l.page.title.clone();
                                    let rp = untracked(|| p.render_part.get());
                                    let icon_el = render_page_icon(&l.page, 20.0, rp);
                                    let pg_click = l.page.clone();
                                    let desc = l.description.clone();
                                    let time = l.time.clone();
                                    view()
                                        .flex_col()
                                        .child(when(
                                            move || idx.get() > 0,
                                            move || {
                                                view()
                                                    .mx_3()
                                                    .h(px(1.0))
                                                    .style_with(|s| s.bg(color::border()))
                                            },
                                        ))
                                        .child(
                                            nsh_base::button()
                                                .accessibility_label(title.clone())
                                                .on_press(move || {
                                                    cx.emit(StartPageEvent::OpenLink(
                                                        pg_click.clone(),
                                                    ))
                                                })
                                                .flex_row()
                                                .w_full()
                                                .items_center()
                                                .gap_3()
                                                .px_3()
                                                .py_2()
                                                .cursor(Cursor::Pointer)
                                                .style_with(|s| {
                                                    s.rounded(px(number::radius_xl()))
                                                        .text_color(color::foreground())
                                                })
                                                .hover(|s| s.style_with(|s| s.bg(color::muted())))
                                                .child(
                                                    view()
                                                        .size_9()
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .justify_center()
                                                        .style_with(|s| {
                                                            s.rounded(px(number::radius_lg()))
                                                                .bg(color::muted())
                                                                .text_color(
                                                                    color::muted_foreground(),
                                                                )
                                                        })
                                                        .child(icon_el),
                                                )
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex_col()
                                                        .child(
                                                            text(title)
                                                                .number_of_lines(1)
                                                                .style_with(|s| {
                                                                    s.text_size(px(
                                                                        number::text_sm(),
                                                                    ))
                                                                    .line_height(
                                                                        LineHeight::Points(px(
                                                                            number::leading_sm(),
                                                                        )),
                                                                    )
                                                                }),
                                                        )
                                                        .when_some(desc, |el, d| {
                                                            el.child(
                                                                view()
                                                                    .min_w_0()
                                                                    .style_with(|s| {
                                                                        s.text_size(px(
                                                                            number::text_xs(),
                                                                        ))
                                                                        .text_color(
                                                                            color::muted_foreground(
                                                                            ),
                                                                        )
                                                                    })
                                                                    .child(render_content_text(&d)),
                                                            )
                                                        }),
                                                )
                                                .when_some(time, |el, t| {
                                                    el.child(
                                                        view()
                                                            .flex_shrink_0()
                                                            .style_with(|s| {
                                                                s.text_size(px(number::text_xs()))
                                                                    .text_color(
                                                                        color::muted_foreground(),
                                                                    )
                                                            })
                                                            .child(render_content_text(&t)),
                                                    )
                                                }),
                                        )
                                },
                            )))
                    },
                )),
        )
}

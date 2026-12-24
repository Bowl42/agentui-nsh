//! browser-web: agentui's `src/components/browser-web.tsx`, written by hand
//!:
//! a web page's content and view, its console messages and requests,
//! `BrowserAddressStatus`, `BrowserWebTools`, and `BrowserWebPage` (the stage
//! and devices, picking and its request card, the console drawer with
//! requests, the agent's cursor and take-over, and the notices).
// tsx2rs-override: src/components/browser-web.tsx#BrowserAddressStatus
// source-sha256: 2d2c71c79498751984fcf9f47193a75c5bfe137bbf1cf5bc95e1b0188e048825
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser-web.tsx#BrowserWebTools
// source-sha256: 234fdedf1e0bb8e223a0db3c4e34153287229349d12d3775b4e5225d0c06e2c4
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser-web.tsx#BrowserWebPage
// source-sha256: 672d8789bb95bf3a97190db3448dea44897acafd711d4f605d11c63f03a7fd57
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    Cursor, LineHeight, LiveRegion,
    element::{EvaluateOptions, ImageSrc, WebNavigation},
    keymap::When,
    prelude::*,
};

use super::{
    browser_remote::{
        BrowserRemote, BrowserRemoteBox, BrowserRemoteInput, BrowserRemoteLabels,
        BrowserRemotePageEvent, BrowserRemoteSurface, browser_remote_page,
    },
    viewer::{ViewerFilterSize, viewer_filter, viewer_tool},
};
use crate::scroll::scroll;
use crate::{
    func::Func,
    node::Nodes,
    theme::{color, number, shadow},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        dropdown_menu::{
            DropdownMenuAlign, dropdown_menu, dropdown_menu_group, dropdown_menu_item,
            dropdown_menu_label, dropdown_menu_radio_group, dropdown_menu_radio_item,
            dropdown_menu_separator, dropdown_menu_shortcut,
        },
        empty::{
            EmptyMediaVariant, empty, empty_content, empty_description, empty_header, empty_media,
            empty_title,
        },
        icon::{IconName, glyph_stroked},
        input_group::input_group_addon,
        kbd::kbd,
        spinner::spinner,
        switch::{SwitchSize, switch},
        tabs::{tabs, tabs_list, tabs_trigger},
        text::mono_family,
        tooltip::tooltip,
    },
};

/// A box on a web page, in its CSS pixels (agentui's `BrowserBox`).
pub type BrowserBox = BrowserRemoteBox;

/// A picked element (agentui's `BrowserElement`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserElement {
    /// A CSS selector for it.
    pub selector: SharedString,
    /// Its tag.
    pub tag: Option<SharedString>,
    /// Its box.
    #[prop(rename = "box")]
    pub r#box: BrowserBox,
    /// Its text.
    pub text: Option<SharedString>,
}

/// How an element is sent (agentui's `BrowserPickOptions`).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct BrowserPickOptions {
    /// With a picture of it.
    pub screenshot: bool,
}

/// The agent's cursor (agentui's `BrowserAgent["cursor"]`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserAgentCursor {
    /// From the left, in the page's pixels.
    pub x: f64,
    /// From the top.
    pub y: f64,
    /// Its words.
    pub label: Option<SharedString>,
}

/// What the agent does on the page (agentui's `BrowserAgent`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserAgent {
    /// Its action's words: "Clicking Sign in".
    pub action: Option<SharedString>,
    /// Its cursor.
    pub cursor: Option<BrowserAgentCursor>,
    /// The box it acts on.
    pub target: Option<BrowserBox>,
}

/// A console message's level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BrowserConsoleLevel {
    /// `error`.
    Error,
    /// `warning`.
    Warning,
    /// `info`.
    Info,
    /// `log`.
    #[default]
    Log,
}

/// A console message (agentui's `BrowserConsoleMessage`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserConsoleMessage {
    /// Its key.
    pub id: SharedString,
    /// Its level.
    pub level: BrowserConsoleLevel,
    /// What it says.
    pub text: SharedString,
    /// Where it came from: "app.js:12".
    pub source: Option<SharedString>,
    /// How many times it came.
    pub count: Option<f64>,
}

/// A request the page made (agentui's `BrowserNetworkRequest`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserNetworkRequest {
    /// Its key.
    pub id: SharedString,
    /// Its method.
    pub method: SharedString,
    /// Its address.
    pub url: SharedString,
    /// Its status; none while it waits.
    pub status: Option<f64>,
    /// How long it took, in milliseconds.
    pub time: Option<f64>,
    /// Its size in bytes.
    pub size: Option<f64>,
}

/// A web page (agentui's `BrowserWebContent`; its `type` is "web").
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserWebContent {
    /// Its address.
    pub url: SharedString,
    /// Inline HTML shown in the native web view without a network request
    /// (port-only: nsh's `WebView` `html` source).
    pub html: Option<SharedString>,
    /// Its frame's `sandbox`.
    pub sandbox: Option<SharedString>,
    /// Its frame's `allow`.
    pub allow: Option<SharedString>,
    /// A picture of it in place of the frame.
    pub screenshot: Option<SharedString>,
    /// A remote browser's page in place of the frame.
    pub remote: Option<BrowserRemote>,
    /// Whether something serves its address (a local server's).
    pub running: Option<bool>,
    /// Why it did not load (`true`: no reason given).
    pub error: Option<SharedString>,
    /// Whether it failed to load with no reason (agentui's `error: true`).
    #[prop(default)]
    pub failed: bool,
    /// What the agent does on it.
    pub agent: Option<BrowserAgent>,
    /// Its console.
    pub console: Option<Vec<BrowserConsoleMessage>>,
    /// Its requests.
    pub network: Option<Vec<BrowserNetworkRequest>>,
}

impl BrowserWebContent {
    /// It did not load (agentui's `error !== undefined`).
    pub fn errored(&self) -> bool {
        self.failed || self.error.is_some()
    }

    /// Its console's errors.
    pub fn errors(&self) -> usize {
        self.console.as_ref().map_or(0, |c| {
            c.iter()
                .filter(|m| m.level == BrowserConsoleLevel::Error)
                .count()
        })
    }
}

/// A viewport's size (agentui's `BrowserDevice`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BrowserDevice {
    /// The panel's.
    #[default]
    Fill,
    /// 1280 × 800.
    Laptop,
    /// 820 × 1180.
    Tablet,
    /// 390 × 844.
    Phone,
}

impl BrowserDevice {
    /// All, in the menu's order.
    pub const ALL: [BrowserDevice; 4] = [Self::Fill, Self::Laptop, Self::Tablet, Self::Phone];

    /// Its size in CSS pixels (agentui's `deviceSizes`); none to fill.
    pub fn size(self) -> Option<(f64, f64)> {
        match self {
            Self::Fill => None,
            Self::Laptop => Some((1280.0, 800.0)),
            Self::Tablet => Some((820.0, 1180.0)),
            Self::Phone => Some((390.0, 844.0)),
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Fill => IconName::ArrowExpand01,
            Self::Laptop => IconName::Laptop,
            Self::Tablet => IconName::Tablet01,
            Self::Phone => IconName::SmartPhone01,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::Laptop => "laptop",
            Self::Tablet => "tablet",
            Self::Phone => "phone",
        }
    }
}

/// The console drawer's tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BrowserDrawer {
    /// The console.
    #[default]
    Console,
    /// The requests.
    Network,
}

/// How the page is viewed (agentui's `BrowserWebView`; `defaultWebView`
/// by default).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserWebView {
    /// The viewport's size.
    #[prop(default)]
    pub device: BrowserDevice,
    /// Turned on its side.
    #[prop(default)]
    pub rotated: bool,
    /// In the dark color scheme.
    #[prop(default)]
    pub dark: bool,
    /// Pointing at an element.
    #[prop(default)]
    pub picking: bool,
    /// The console drawer open.
    #[prop(default)]
    pub console: bool,
    /// The drawer's tab.
    pub drawer: Option<BrowserDrawer>,
}

/// A recent address (agentui's `BrowserRecent`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRecent {
    /// Its address.
    pub address: SharedString,
    /// What it is, or when: "Storybook", "2h".
    pub meta: Option<SharedString>,
}

/// The devices' names (agentui's `labels.devices`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct BrowserDeviceLabels {
    /// "Fill the panel".
    #[prop(default = BrowserDeviceLabels::default().fill)]
    pub fill: SharedString,
    /// "Laptop".
    #[prop(default = BrowserDeviceLabels::default().laptop)]
    pub laptop: SharedString,
    /// "Tablet".
    #[prop(default = BrowserDeviceLabels::default().tablet)]
    pub tablet: SharedString,
    /// "Phone".
    #[prop(default = BrowserDeviceLabels::default().phone)]
    pub phone: SharedString,
}

impl Default for BrowserDeviceLabels {
    fn default() -> Self {
        Self {
            fill: "Fill the panel".into(),
            laptop: "Laptop".into(),
            tablet: "Tablet".into(),
            phone: "Phone".into(),
        }
    }
}

impl BrowserDeviceLabels {
    fn of(&self, device: BrowserDevice) -> SharedString {
        match device {
            BrowserDevice::Fill => self.fill.clone(),
            BrowserDevice::Laptop => self.laptop.clone(),
            BrowserDevice::Tablet => self.tablet.clone(),
            BrowserDevice::Phone => self.phone.clone(),
        }
    }
}

/// The requests' columns' names (agentui's `labels.requestColumns`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct BrowserRequestColumns {
    /// "Method".
    #[prop(default = "Method".into())]
    pub method: SharedString,
    /// "URL".
    #[prop(default = "URL".into())]
    pub url: SharedString,
    /// "Status".
    #[prop(default = "Status".into())]
    pub status: SharedString,
    /// "Time".
    #[prop(default = "Time".into())]
    pub time: SharedString,
    /// "Size".
    #[prop(default = "Size".into())]
    pub size: SharedString,
}

impl Default for BrowserRequestColumns {
    fn default() -> Self {
        Self {
            method: "Method".into(),
            url: "URL".into(),
            status: "Status".into(),
            time: "Time".into(),
            size: "Size".into(),
        }
    }
}

/// A number's words: "Console, 2 errors", "1.2 KB", "120 ms".
pub type SayNumber = dyn Fn(f64) -> SharedString;
/// A host's words: "Could not load localhost:5173".
pub type SayHost = dyn Fn(&str) -> SharedString;

macro_rules! web_labels {
    ($($(#[$doc:meta])* $name:ident: $ty:ty = $value:expr,)*) => {
        /// agentui's `BrowserWebLabels`. From TSX the function labels keep
        /// agentui's defaults, or are given as text by a face.
        #[derive(Debug, Clone, PartialEq, JsObject)]
        pub struct BrowserWebLabels {
            $($(#[$doc])* #[prop(default = $value)] pub $name: $ty,)*
        }

        impl Default for BrowserWebLabels {
            fn default() -> Self {
                Self { $($name: $value,)* }
            }
        }
    };
}

web_labels! {
    /// Its `openExternal`.
    open_external: SharedString = "Open in a new window".into(),
    /// Its `pickElement`: the tool that picks an element.
    pick_element: SharedString = "Point at an element".into(),
    /// Its `viewport`: the viewport's menu.
    viewport: SharedString = "Viewport".into(),
    /// Its `devices`.
    devices: BrowserDeviceLabels = BrowserDeviceLabels::default(),
    /// Its `rotate`.
    rotate: SharedString = "Rotate".into(),
    /// Its `darkScheme`.
    dark_scheme: SharedString = "Dark color scheme".into(),
    /// Its `console`: the console's button with its errors.
    console: Func<SayNumber> = Func(Rc::new(|errors: f64| {
        if errors == 0.0 {
            "Console".into()
        } else {
            format!("Console, {errors} {}", if errors == 1.0 { "error" } else { "errors" }).into()
        }
    })),
    /// Its `closeConsole`.
    close_console: SharedString = "Close console".into(),
    /// Its `network`.
    network: SharedString = "Network".into(),
    /// Its `requestColumns`.
    request_columns: BrowserRequestColumns = BrowserRequestColumns::default(),
    /// Its `pending`.
    pending: SharedString = "Pending".into(),
    /// Its `failed`.
    failed: SharedString = "Failed".into(),
    /// Its `noRequests`.
    no_requests: SharedString = "No requests".into(),
    /// Its `refreshNetwork`.
    refresh_network: SharedString = "Refresh requests".into(),
    /// Its `bytes`: "1.2 KB".
    bytes: Func<SayNumber> = Func(Rc::new(|size: f64| {
        if size < 1024.0 {
            format!("{size} B").into()
        } else if size < 1024.0 * 1024.0 {
            format!("{:.1} KB", size / 1024.0).into()
        } else {
            format!("{:.1} MB", size / 1024.0 / 1024.0).into()
        }
    })),
    /// Its `duration`: "120 ms".
    duration: Func<SayNumber> = Func(Rc::new(|ms: f64| {
        if ms < 1000.0 {
            format!("{} ms", ms.round()).into()
        } else {
            format!("{:.2} s", ms / 1000.0).into()
        }
    })),
    /// Its `filter`.
    filter: SharedString = "Filter".into(),
    /// Its `clearFilter`.
    clear_filter: SharedString = "Clear filter".into(),
    /// Its `noMessages`.
    no_messages: SharedString = "No messages".into(),
    /// Its `askAgent`.
    ask_agent: SharedString = "Ask agent".into(),
    /// Its `more`.
    more: SharedString = "More".into(),
    /// Its `running`: the address bar's dot.
    running: SharedString = "Running".into(),
    /// Its `notRunning`.
    not_running: SharedString = "Not running".into(),
    /// Its `agentUsing`.
    agent_using: SharedString = "Agent is using the browser".into(),
    /// Its `takeOver`.
    take_over: SharedString = "Take over".into(),
    /// Its `request`.
    request: SharedString = "Request".into(),
    /// Its `addToChat`.
    add_to_chat: SharedString = "Add to chat".into(),
    /// Its `withScreenshot`.
    with_screenshot: SharedString = "With a screenshot".into(),
    /// Its `cancel`.
    cancel: SharedString = "Cancel".into(),
    /// Its `nothingRunning`: "Nothing is running on localhost:5173".
    nothing_running: Func<SayHost> =
        Func(Rc::new(|host: &str| format!("Nothing is running on {host}").into())),
    /// Its `nothingRunningHint`.
    nothing_running_hint: SharedString =
        "Start the server, or ask the agent to. The page opens here when it is up.".into(),
    /// Its `openAnotherAddress`.
    open_another_address: SharedString = "Open another address".into(),
    /// Its `recent`.
    recent: SharedString = "Recent".into(),
    /// Its `loadFailed`: "Could not load localhost:5173".
    load_failed: Func<SayHost> =
        Func(Rc::new(|host: &str| format!("Could not load {host}").into())),
    /// Its `loadFailedHint`.
    load_failed_hint: SharedString =
        "Check the address and that the server answers, then try again.".into(),
    /// Its `retry`.
    retry: SharedString = "Retry".into(),
    /// Its `remote`: a remote page's words.
    remote: BrowserRemoteLabels = BrowserRemoteLabels::default(),
}

/// agentui's `hostOf`: an address's host, else the address.
pub fn host_of(url: &str) -> SharedString {
    let rest = url.split_once("://").map(|(_, r)| r);
    match rest {
        Some(r) => {
            let host = r.split(['/', '?', '#']).next().unwrap_or("");
            let host = host.rsplit('@').next().unwrap_or(host);
            if host.is_empty() {
                url.to_string().into()
            } else {
                host.to_string().into()
            }
        }
        None => url.to_string().into(),
    }
}

fn icon(name: IconName) -> nsh_core::element::Image {
    glyph_stroked(move || name, None, "2").size(px(16.0))
}

/// The props of [`BrowserAddressStatus`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserAddressStatusProps {
    /// Whether something serves the address; none: the page's icon.
    pub running: Prop<Option<bool>>,
    /// The page's icon.
    pub icon: Prop<Option<Slot>>,
    /// A Rust caller's icon, as a node (`"icon"`).
    #[prop(default)]
    pub slot_nodes: Prop<Nodes>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<BrowserWebLabels>,
}

/// agentui's `BrowserAddressStatus`: the address bar's start, a dot while
/// something serves the address, a ring while nothing does; else the
/// page's icon.
#[component]
pub fn BrowserAddressStatus(props: BrowserAddressStatusProps) -> impl IntoElement {
    input_group_addon().child(
        when(
            move || props.running.get().is_some(),
            move || {
                view()
                    .test_id("browser-address-status")
                    .role(AccessibilityRole::Image)
                    .label(move || {
                        let l = props.labels.get();
                        if props.running.get() == Some(true) {
                            l.running
                        } else {
                            l.not_running
                        }
                    })
                    .mx_1()
                    .size(px(6.0))
                    .rounded_full()
                    .style_with(move |s| {
                        // A mark: a status dot.
                        let s = s
                            .ring(px(number::line_mark()))
                            .ring_color(color::muted_foreground());
                        if props.running.get() == Some(true) {
                            s.bg(color::muted_foreground())
                                .ring(px(3.0))
                                .ring_color(color::muted_foreground().opacity(0.2))
                        } else {
                            s
                        }
                    })
            },
        )
        .otherwise(move || {
            view()
                .flex_row()
                .child(crate::node::place(props.icon, props.slot_nodes, "icon"))
        }),
    )
}

/// The props of [`BrowserWebTools`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserWebToolsProps {
    /// agentui's `content`: the page.
    #[prop(default)]
    pub content: Prop<BrowserWebContent>,
    /// agentui's `view`.
    #[prop(default)]
    pub view: Prop<BrowserWebView>,
    /// agentui's `pickable`: elements can be picked, the app takes them.
    #[prop(default)]
    pub pickable: Prop<bool>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<BrowserWebLabels>,
    /// `labels.console(errors)` as text (port-only: from TSX).
    pub console_label: Prop<Option<SharedString>>,
    /// The stage's width, the "Fill the panel" size (port-only: agentui
    /// measures the browser's stage; 560 till then, as agentui's).
    #[prop(default = 560.0)]
    pub stage_width: Prop<f64>,
    /// More of the app's, in the more menu: `DropdownMenuItem`s.
    pub children: Prop<Children>,
}

/// The events of a [`BrowserWebTools`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserWebToolsEvent {
    /// The view changed (agentui's `onViewChange`): the whole new view, the
    /// change merged.
    #[args(view)]
    ViewChange(BrowserWebView),
}

/// agentui's `BrowserWebTools`: a web page's tools in its toolbar,
/// pointing at an element, the viewport's size, the console, and more.
#[component]
pub fn BrowserWebTools(
    props: BrowserWebToolsProps,
    cx: Scope<BrowserWebToolsEvent>,
) -> impl IntoElement {
    let change = move |f: &dyn Fn(&mut BrowserWebView)| {
        let mut v = props.view.get_untracked();
        f(&mut v);
        cx.emit(BrowserWebToolsEvent::ViewChange(v));
    };
    let labels = move || props.labels.get();
    let errors = move || props.content.with(BrowserWebContent::errors);
    // Nothing to point at where nothing runs, or it did not load.
    let stopped = move || {
        props
            .content
            .with(|c| c.running == Some(false) || c.errored())
    };
    let device = move || props.view.with(|v| v.device);
    let rotate = move || {
        if device() != BrowserDevice::Fill {
            change(&|v| v.rotated = !v.rotated)
        }
    };
    let in_viewer_tool_group = crate::slot::inside("viewer-tool-group");
    let in_viewer_lead = crate::slot::inside("viewer-lead");
    let in_viewer_titlebar_group = crate::slot::inside("viewer-titlebar-group");
    let menu_trigger = move |label_fn: Rc<dyn Fn() -> SharedString>, icon_el: AnyElement| {
        let quiet = signal(false);
        let label_tip = label_fn.clone();
        button()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .accessibility_label(move || Some(label_fn()))
            .on_mouse_enter(move |_: &MouseEvent| quiet.set(false))
            .style_with(move |s| {
                let s = s
                    .relative()
                    .rounded_full()
                    .text_color(color::muted_foreground())
                    .expanded(|s| s.text_color(color::foreground()))
                    .aria_pressed(|s| s.bg(color::muted()).text_color(color::foreground()));
                let s = if in_viewer_tool_group {
                    s.expanded(|s| s.bg(color::muted()))
                        .aria_pressed(|s| s.bg(color::muted()))
                        .size_7()
                } else {
                    s
                };
                let s = if in_viewer_lead { s.size_7() } else { s };
                if in_viewer_titlebar_group {
                    s.size_8()
                } else {
                    s
                }
            })
            .tooltip(
                tooltip()
                    .disabled(move || quiet.get())
                    .child(text(move || label_tip())),
            )
            .child(icon_el)
    };
    let viewport_open = signal(false);
    view()
        .flex_row()
        .items_center()
        .gap_0p5()
        .child(when(
            move || props.pickable.get(),
            move || {
                let is_picking = move || props.view.with(|v| v.picking);
                button()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .accessibility_label(move || Some(labels().pick_element))
                    .pressed(move || Some(is_picking()))
                    .disabled(stopped)
                    .on_press(move || {
                        change(&|v| {
                            v.picking = !v.picking;
                            v.console = false;
                        })
                    })
                    .style_with(move |s| {
                        let s = s
                            .relative()
                            .rounded_full()
                            .text_color(color::muted_foreground())
                            .expanded(|s| s.text_color(color::foreground()))
                            .aria_pressed(|s| s.bg(color::muted()).text_color(color::foreground()));
                        let s = if in_viewer_tool_group {
                            s.expanded(|s| s.bg(color::muted()))
                                .aria_pressed(|s| s.bg(color::muted()))
                                .size_7()
                        } else {
                            s
                        };
                        let s = if in_viewer_lead { s.size_7() } else { s };
                        if in_viewer_titlebar_group {
                            s.size_8()
                        } else {
                            s
                        }
                    })
                    // Disable the tooltip while picking so its hint overlay does not
                    // stay open over the pick layer and intercept Escape before the
                    // picker's own Escape handler runs.
                    .tooltip(
                        tooltip()
                            .disabled(is_picking)
                            .child(text(move || labels().pick_element)),
                    )
                    .child(icon(IconName::CursorMagicSelection02))
            },
        ))
        .child(
            dropdown_menu()
                .align(DropdownMenuAlign::End)
                .side_offset(4.0)
                .class(Some(SharedString::from("w-60")))
                .on_open_change(move |open: &bool| viewport_open.set(*open))
                .trigger(menu_trigger(
                    Rc::new(move || labels().viewport),
                    dynamic(move || {
                        icon(match device() {
                            BrowserDevice::Fill => IconName::Laptop,
                            d => d.icon(),
                        })
                        .into_element()
                    })
                    .into_element(),
                ))
                .child(
                    view()
                        .child(when(
                            move || viewport_open.get(),
                            move || {
                                untracked(|| {
                                    on_key_with(
                                        "r",
                                        KeyOptions {
                                            when: When::Always,
                                            over_focused: true.into(),
                                            ..KeyOptions::default()
                                        },
                                        move |_| rotate(),
                                    )
                                });
                                view().hidden()
                            },
                        ))
                        .child(
                            dropdown_menu_group()
                                .child(dropdown_menu_label().child(text(move || labels().viewport)))
                                .child(
                                    dropdown_menu_radio_group()
                                        .value(move || Some(SharedString::from(device().name())))
                                        .on_value_change(move |d: &SharedString| {
                                            let next = BrowserDevice::ALL
                                                .into_iter()
                                                .find(|x| x.name() == d.as_ref())
                                                .unwrap_or_default();
                                            change(&|v| v.device = next)
                                        })
                                        .children(BrowserDevice::ALL.map(|d| {
                                            dropdown_menu_radio_item()
                                                .value(d.name())
                                                .accessibility_label(move || {
                                                    Some(labels().devices.of(d))
                                                })
                                                .close_on_click(true)
                                                .child(icon(d.icon()))
                                                .child(text(move || labels().devices.of(d)))
                                                .child(
                                                    dropdown_menu_shortcut().tabular_nums().child(
                                                        text(move || match d.size() {
                                                            Some((w, h)) => SharedString::from(
                                                                format!("{w} × {h}"),
                                                            ),
                                                            None => SharedString::from(
                                                                props
                                                                    .stage_width
                                                                    .get()
                                                                    .round()
                                                                    .to_string(),
                                                            ),
                                                        }),
                                                    ),
                                                )
                                                .into_element()
                                        })),
                                ),
                        )
                        .child(dropdown_menu_separator())
                        .child(
                            dropdown_menu_item()
                                .accessibility_label(move || Some(labels().rotate))
                                .disabled(move || device() == BrowserDevice::Fill)
                                .on_press(rotate)
                                .child(icon(IconName::Refresh))
                                .child(text(move || labels().rotate))
                                .child(dropdown_menu_shortcut().child(kbd().child(text("R")))),
                        )
                        .child(dropdown_menu_separator())
                        .child(
                            dropdown_menu_item()
                                .close_on_click(false)
                                .on_press(move || change(&|v| v.dark = !v.dark))
                                .child(icon(IconName::Moon02))
                                .child(text(move || labels().dark_scheme))
                                .child(
                                    switch()
                                        .size(SwitchSize::Sm)
                                        .accessibility_label(move || Some(labels().dark_scheme))
                                        .checked(move || Some(props.view.with(|v| v.dark)))
                                        .ms(Length::Auto)
                                        .on_checked_change(move |dark: &bool| {
                                            let dark = *dark;
                                            change(&move |v| v.dark = dark)
                                        }),
                                ),
                        ),
                ),
        )
        .child(
            viewer_tool()
                .label(move || {
                    props
                        .console_label
                        .get()
                        .unwrap_or_else(|| (labels().console)(errors() as f64))
                })
                .disabled(move || {
                    props
                        .content
                        .with(|c| c.console.is_none() && c.network.is_none())
                })
                .pressed(move || Some(props.view.with(|v| v.console)))
                .on_press(move || {
                    change(&|v| {
                        v.console = !v.console;
                        v.picking = false;
                    })
                })
                .child(icon(IconName::Bug01))
                .child(when(
                    move || errors() > 0,
                    move || {
                        // A mark: a count on the icon.
                        view()
                            .test_id("browser-console-count")
                            .accessible(false)
                            .absolute()
                            .right(px(-2.0))
                            .top(px(-2.0))
                            .h(px(14.0))
                            .min_w(px(14.0))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .px_1()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular_nums()
                            .style_with(|s| {
                                s.bg(color::foreground())
                                    .text_color(color::background())
                                    .text_size(px(number::text_2xs()))
                                    .line_height(LineHeight::Multiple(1.0))
                            })
                            .child(text(move || errors().to_string()))
                    },
                )),
        )
        .child(
            dropdown_menu()
                .align(DropdownMenuAlign::End)
                .side_offset(4.0)
                .class(Some(SharedString::from("w-auto min-w-40")))
                .trigger(menu_trigger(
                    Rc::new(move || labels().more),
                    icon(IconName::MoreHorizontal).into_element(),
                ))
                .child(
                    dropdown_menu_item()
                        .on_press(move || {
                            let url = props.content.with(|c| c.url.to_string());
                            drop(open_url(url));
                        })
                        .child(icon(IconName::LinkSquare02))
                        .child(text(move || labels().open_external)),
                )
                .child(props.children),
        )
}

/// Ink used on the page itself regardless of app theme (agentui's
/// `neutral-900` and `white`).
const PAGE_INK: AdaptiveColor = AdaptiveColor::rgb(0x171717, 0x171717);
const PAGE_WHITE: AdaptiveColor = AdaptiveColor::rgb(0xffffff, 0xffffff);

/// agentui's `AgentCursor` pointer SVG.
const AGENT_CURSOR_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18"><path d="M2 1.5 L2 14.5 L5.6 11.2 L8.1 16.4 L10.4 15.3 L7.9 10.2 L12.8 10.2 Z" fill="currentColor" stroke="white" stroke-width="1.3" stroke-linejoin="round"/></svg>"#;

/// A console message's kind at its start, e.g. `"TypeError:"`, or none
/// (agentui's `kindOf`).
pub fn kind_of(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("Uncaught ").unwrap_or(text);
    let colon = rest.find(':')?;
    let word = &rest[..colon];
    if !word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    if word.ends_with("Error") || word.ends_with("Warning") || word.ends_with("Exception") {
        let offset = text.len() - rest.len();
        Some(&text[..offset + colon + 1])
    } else {
        None
    }
}

/// Whether a network request failed: no response (0), or an error status
/// (400+; agentui's `requestFailed`).
pub fn request_failed(request: &BrowserNetworkRequest) -> bool {
    request.status.is_some_and(|s| s == 0.0 || s >= 400.0)
}

/// The dimensions and scale of a device preset inside `room`
/// (agentui's `BrowserStage`).
pub fn device_layout(
    device: BrowserDevice,
    rotated: bool,
    room: (f32, f32),
) -> Option<(f64, f64, f64)> {
    let (dw, dh) = device.size()?;
    let (w, h) = if rotated { (dh, dw) } else { (dw, dh) };
    let scale = if room.0 > 0.0 && room.1 > 0.0 {
        (((f64::from(room.0) - 64.0) / w).min((f64::from(room.1) - 112.0) / h)).clamp(0.1, 1.0)
    } else {
        1.0
    };
    Some((w, h, scale))
}

/// Parses the JSON result of native `WebView::evaluate` hit testing into a
/// [`BrowserElement`].
fn parse_evaluated_element(value: &nsh_core::JsonValue) -> Option<BrowserElement> {
    let obj = value.as_object()?;
    let selector = obj.get("selector")?.as_str()?;
    let box_obj = obj.get("box")?.as_object()?;
    let x = box_obj.get("x")?.as_f64()?;
    let y = box_obj.get("y")?.as_f64()?;
    let width = box_obj.get("width")?.as_f64()?;
    let height = box_obj.get("height")?.as_f64()?;
    if ![x, y, width, height].iter().all(|n| n.is_finite()) {
        return None;
    }
    let tag = obj
        .get("tag")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string().into());
    let text = obj
        .get("text")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string().into());
    Some(BrowserElement {
        selector: selector.to_string().into(),
        tag,
        r#box: BrowserBox {
            x,
            y,
            width,
            height,
        },
        text,
    })
}

/// JS run in the native web view to apply `color-scheme` (dark or light).
fn scheme_script(dark: bool) -> String {
    let scheme = if dark { "dark" } else { "light" };
    format!(
        r#"(() => {{ const root = document.documentElement; root.style.colorScheme = "{scheme}"; if (getComputedStyle(root).backgroundColor === "rgba(0, 0, 0, 0)") root.style.backgroundColor = "Canvas"; }})()"#
    )
}

/// JS run in the native web view to inspect the element at `(x, y)` CSS pixels.
fn inspect_script(x: f64, y: f64) -> String {
    format!(
        r#"(() => {{ const element = document.elementFromPoint({x}, {y}); if (!element || element === document.documentElement || element === document.body) return null; const box = element.getBoundingClientRect(); const tag = element.tagName.toLowerCase(); const classes = Array.from(element.classList).slice(0, 2).map((n) => '.' + CSS.escape(n)).join(''); const selector = element.id ? tag + '#' + CSS.escape(element.id) : tag + classes; return {{ selector, tag, text: element.textContent ? element.textContent.trim().slice(0, 200) || undefined : undefined, box: {{ x: box.left, y: box.top, width: box.width, height: box.height }} }}; }})()"#
    )
}

/// What kind of content `BrowserWebPage` mounts inside its stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StageKind {
    Remote,
    Screenshot,
    Html,
    Url,
}

/// The props of [`BrowserWebPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserWebPageProps {
    /// agentui's `title`: the page's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// agentui's `page`: its page's id (a remote page's automation id).
    pub page: Prop<Option<SharedString>>,
    /// agentui's `location`: where it is as its address bar says, for its host
    /// in notices (defaults to `content.url`).
    pub location: Prop<Option<SharedString>>,
    /// agentui's `content`: the web page.
    #[prop(default)]
    pub content: Prop<BrowserWebContent>,
    /// agentui's `view`: device, rotation, dark scheme, picking, console.
    #[prop(default)]
    pub view: Prop<BrowserWebView>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<BrowserWebLabels>,
    /// Whether `onPickElement` is given.
    #[prop(default)]
    pub has_pick: Prop<bool>,
    /// Whether the caller inspects elements via `InspectRequest` /
    /// `resolve_inspect` instead of the native web view's `evaluate`.
    #[prop(default)]
    pub has_inspect: Prop<bool>,
    /// Whether `onTakeOver` is given.
    #[prop(default)]
    pub has_take_over: Prop<bool>,
    /// Whether `onAskAgent` is given.
    #[prop(default)]
    pub has_ask_agent: Prop<bool>,
    /// Whether `onRefreshNetwork` is given.
    #[prop(default)]
    pub has_refresh_network: Prop<bool>,
    /// Whether `copyRemoteSelection` is given.
    #[prop(default)]
    pub has_copy_remote_selection: Prop<bool>,
    /// Whether `onOpenAddress` is given.
    #[prop(default)]
    pub has_open_address: Prop<bool>,
    /// Whether `onOtherAddress` is given.
    #[prop(default)]
    pub has_other_address: Prop<bool>,
    /// Whether `onRetry` is given.
    #[prop(default)]
    pub has_retry: Prop<bool>,
    /// agentui's `recent`: recent addresses shown in notices.
    #[prop(default)]
    pub recent: Prop<Vec<BrowserRecent>>,
    /// agentui's `notRunningActions`: buttons shown when nothing runs.
    pub not_running_actions: Prop<Option<Slot>>,
    /// Rust caller's slot nodes (`"not_running_actions"`).
    #[prop(default)]
    pub slot_nodes: Prop<Nodes>,
    /// Keys that belong to the app, not the remote page (forwarded to
    /// `BrowserRemotePage`).
    #[prop(default)]
    pub remote_shortcuts: Prop<Vec<SharedString>>,
    /// Renders a TSX app's remote surface JSX.
    pub render_remote_surface: Prop<Option<Renderer<BrowserRemoteSurface>>>,
    /// `labels.nothingRunning(host)` as text (port-only: from TSX).
    pub nothing_running_label: Prop<Option<SharedString>>,
    /// `labels.loadFailed(host)` as text (port-only: from TSX).
    pub load_failed_label: Prop<Option<SharedString>>,
    /// `labels.remote.pageSays(host)` as text (port-only: from TSX).
    pub remote_page_says: Prop<Option<SharedString>>,
    /// `labels.console(0)` as text (port-only: from TSX).
    pub console_title: Prop<Option<SharedString>>,
    /// Extra classes on the root.
    pub class: Prop<Option<SharedString>>,
}

/// The events of a [`BrowserWebPage`].
#[allow(
    clippy::large_enum_variant,
    reason = "an event crosses to JS by value (no Box form)"
)]
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserWebPageEvent {
    /// The view changed (agentui's `onViewChange`): the whole new view.
    #[args(view)]
    ViewChange(BrowserWebView),
    /// The reader picked an element and submitted a request.
    PickElement {
        /// The element picked.
        element: BrowserElement,
        /// What the reader asked.
        request: SharedString,
        /// Whether to include a screenshot.
        options: BrowserPickOptions,
    },
    /// Asks a caller with `has_inspect` for the element at `(x, y)` CSS pixels;
    /// answered by [`BrowserWebPageMethods::resolve_inspect`].
    InspectRequest {
        /// Request ticket to echo back.
        ticket: f64,
        /// X in CSS pixels of the page.
        x: f64,
        /// Y in CSS pixels of the page.
        y: f64,
    },
    /// The reader clicked Take over while the agent drove the page.
    TakeOver,
    /// The reader clicked Ask agent on a console error.
    #[args(message)]
    AskAgent(BrowserConsoleMessage),
    /// The reader clicked Refresh requests in the Network tab.
    RefreshNetwork,
    /// Input on a remote page (agentui's `onRemoteInput`).
    #[args(input)]
    RemoteInput(BrowserRemoteInput),
    /// Copy or cut on a remote page; answered by
    /// [`BrowserWebPageMethods::write_copy`].
    CopyRemoteSelection {
        /// `"copy"` or `"cut"`.
        action: SharedString,
        /// Copy ticket to echo back.
        copy: f64,
    },
    /// A recent address was chosen in a notice.
    #[args(address)]
    OpenAddress(SharedString),
    /// "Open another address" was pressed in a notice.
    OtherAddress,
    /// "Retry" was pressed on a failed page.
    Retry,
    /// The native web view finished loading.
    Loaded,
    /// The native web view reported navigation state.
    NavigationChange {
        /// Current URL.
        url: SharedString,
        /// Current title.
        title: SharedString,
        /// Whether history can go back.
        can_go_back: bool,
        /// Whether history can go forward.
        can_go_forward: bool,
        /// Whether still loading.
        loading: bool,
    },
    /// Reports the stage's laid-out width (for `BrowserWebTools::stage_width`).
    #[args(width)]
    StageWidth(f64),
}

/// A [`BrowserWebPage`]'s imperative methods.
pub struct BrowserWebPageMethods {
    web_ref: ElementRef,
    loading: Signal<bool>,
    native_error: Signal<Option<SharedString>>,
    copies: Signal<u64>,
    asked: Signal<u64>,
    picking: Memo<bool>,
    hovered: Signal<Option<BrowserElement>>,
    picked: Signal<Option<BrowserElement>>,
    pending_choose: Signal<Option<u64>>,
    request_ref: ElementRef,
}

#[methods]
impl BrowserWebPageMethods {
    /// Reloads the native web view and clears any native load error.
    pub fn reload(&self) {
        self.native_error.set(None);
        self.loading.set(true);
        self.web_ref.reload();
    }

    /// Goes back in the native web view's history.
    pub fn go_back(&self) {
        self.web_ref.go_back();
    }

    /// Goes forward in the native web view's history.
    pub fn go_forward(&self) {
        self.web_ref.go_forward();
    }

    /// Stops loading in the native web view.
    pub fn stop_loading(&self) {
        self.web_ref.stop_loading();
        self.loading.set(false);
    }

    /// Answers a [`BrowserWebPageEvent::CopyRemoteSelection`] event.
    pub fn write_image(&self, copy: f64, uri: SharedString) {
        if super::browser_remote::accepts_image_reply(self.copies.get_untracked(), copy, &uri) {
            set_clipboard_image(uri.to_string());
        }
    }

    /// Answers a [`BrowserWebPageEvent::CopyRemoteSelection`] event.
    pub fn write_copy(&self, copy: f64, text: Option<SharedString>, html: Option<SharedString>) {
        let Some(text) = text.filter(|t| !t.is_empty()) else {
            return;
        };
        if copy as u64 != self.copies.get_untracked() {
            return;
        }
        drop(set_clipboard(text.to_string()));
        if let Some(html) = html.filter(|h| !h.is_empty()) {
            let mut item = ClipboardItem::default();
            item.text = text.to_string();
            item.html = Some(html.to_string());
            drop(set_clipboard_item(item));
        }
    }

    /// Answers a [`BrowserWebPageEvent::InspectRequest`] event.
    pub fn resolve_inspect(&self, ticket: f64, element: Option<BrowserElement>) {
        let ticket = ticket as u64;
        if ticket != self.asked.get_untracked() || !self.picking.get_untracked() {
            return;
        }
        if self.picked.get_untracked().is_some() {
            return;
        }
        self.hovered.set(element.clone());
        if self.pending_choose.get_untracked() == Some(ticket) {
            self.pending_choose.set(None);
            if let Some(el) = element {
                self.picked.set(Some(el));
                let r = self.request_ref;
                set_timeout(std::time::Duration::from_millis(0), move || r.focus());
            }
        }
    }
}

fn format_count(n: f64) -> SharedString {
    if n.fract() == 0.0 {
        format!("{}", n as i64).into()
    } else {
        format!("{n}").into()
    }
}

/// agentui's `BrowserWebPage`: a web page in the browser — its native web view,
/// screenshot or remote page in the panel or a scaled device bezel, the agent's
/// bar/outline/cursor and take-over, element picking and its request card, the
/// console/network drawer, and the not-running / load-failed notices.
#[component(methods = BrowserWebPageMethods)]
pub fn BrowserWebPage(
    props: BrowserWebPageProps,
    cx: Scope<BrowserWebPageEvent>,
) -> impl IntoElement {
    let p = props;
    let labels = move || p.labels.get();
    let web_ref = element_ref();
    let request_ref = element_ref();

    let initial_loading = untracked(|| {
        p.content
            .with(|c| c.screenshot.is_none() && c.remote.is_none() && c.html.is_none())
    });
    let loading = signal(initial_loading);
    let native_error = signal(Option::<SharedString>::None);
    let room = signal((0.0f32, 0.0f32));
    let copies = signal(0u64);

    // Pick state.
    let hovered = signal(Option::<BrowserElement>::None);
    let picked = signal(Option::<BrowserElement>::None);
    let request_text = signal(SharedString::default());
    let with_screenshot = signal(false);
    let asked = signal(0u64);
    let pending_choose = signal(Option::<u64>::None);

    let picking_active = computed(move || p.view.with(|v| v.picking) && p.has_pick.get());

    cx.methods(BrowserWebPageMethods {
        web_ref,
        loading,
        native_error,
        copies,
        asked,
        picking: picking_active,
        hovered,
        picked,
        pending_choose,
        request_ref,
    });

    let change_view = move |f: &dyn Fn(&mut BrowserWebView)| {
        let mut v = p.view.get_untracked();
        f(&mut v);
        cx.emit(BrowserWebPageEvent::ViewChange(v));
    };

    let host = move || {
        let loc = p.location.get();
        let addr = match loc {
            Some(ref s) if !s.is_empty() => s.clone(),
            _ => p.content.with(|c| c.url.clone()),
        };
        host_of(&addr)
    };

    let stage_kind = computed(move || {
        p.content.with(|c| {
            if c.remote.is_some() {
                StageKind::Remote
            } else if c.screenshot.is_some() {
                StageKind::Screenshot
            } else if c.html.is_some() {
                StageKind::Html
            } else {
                StageKind::Url
            }
        })
    });

    // Reset loading & native error when the document source changes.
    let prev_source = signal(untracked(|| {
        p.content.with(|c| (c.url.clone(), c.html.clone()))
    }));
    effect(move || {
        let cur = p.content.with(|c| (c.url.clone(), c.html.clone()));
        let kind = stage_kind.get();
        if prev_source.get_untracked() != cur {
            prev_source.set(cur);
            native_error.set(None);
            loading.set(matches!(kind, StageKind::Html | StageKind::Url));
        }
    });

    // Apply dark/light color-scheme to the native web view whenever `view.dark` changes.
    let apply_scheme = move || {
        let is_dark = p.view.with(|v| v.dark);
        web_ref.inject_java_script(scheme_script(is_dark));
    };
    {
        let apply = apply_scheme;
        effect(move || {
            let _ = p.view.with(|v| v.dark);
            untracked(apply);
        });
    }

    // Blur the native web view while the agent drives it or while picking.
    {
        effect(move || {
            let blocked = p.content.with(|c| c.agent.is_some()) || p.view.with(|v| v.picking);
            if blocked {
                web_ref.blur();
            }
        });
    }

    // Clear pick state when picking turns off.
    effect(move || {
        if !picking_active.get() {
            asked.update(|n| *n += 1);
            pending_choose.set(None);
            hovered.set(None);
            picked.set(None);
            request_text.set(SharedString::default());
            with_screenshot.set(false);
        }
    });

    // Focus the pick request input when an element is picked.
    {
        effect(move || {
            if picked.with(Option::is_some) {
                let r = request_ref;
                set_timeout(std::time::Duration::from_millis(0), move || r.focus());
            }
        });
    }

    let reload_now = move || {
        native_error.set(None);
        loading.set(true);
        web_ref.reload();
        cx.emit(BrowserWebPageEvent::Retry);
    };

    let inspect_at = move |x: f64, y: f64, choose: bool| {
        if picked.get_untracked().is_some() {
            return;
        }
        asked.update(|n| *n += 1);
        let ticket = asked.get_untracked();
        if p.has_inspect.get_untracked() {
            pending_choose.set(choose.then_some(ticket));
            cx.emit(BrowserWebPageEvent::InspectRequest {
                ticket: ticket as f64,
                x,
                y,
            });
        } else {
            spawn(async move {
                let result = web_ref
                    .evaluate(inspect_script(x, y), EvaluateOptions::default())
                    .await;
                if ticket != asked.get_untracked() || !picking_active.get_untracked() {
                    return;
                }
                let element = result
                    .ok()
                    .and_then(|eval| parse_evaluated_element(&eval.value));
                hovered.set(element.clone());
                if choose && let Some(el) = element {
                    picked.set(Some(el));
                    request_ref.focus();
                }
            });
        }
    };

    let submit_pick = move || {
        let Some(el) = picked.get_untracked() else {
            return;
        };
        let req = SharedString::from(request_text.get_untracked().trim().to_string());
        let opts = BrowserPickOptions {
            screenshot: with_screenshot.get_untracked(),
        };
        cx.emit(BrowserWebPageEvent::PickElement {
            element: el,
            request: req,
            options: opts,
        });
        request_ref.blur();
        change_view(&|v| v.picking = false);
    };

    let notice_view = move |is_not_running: bool| {
        let title_text = move || {
            let h = host();
            let l = labels();
            if is_not_running {
                p.nothing_running_label
                    .get()
                    .unwrap_or_else(|| (l.nothing_running)(&h))
            } else {
                p.load_failed_label
                    .get()
                    .unwrap_or_else(|| (l.load_failed)(&h))
            }
        };
        let desc_text = move || {
            let l = labels();
            if is_not_running {
                l.nothing_running_hint
            } else {
                p.content
                    .with(|c| c.error.clone())
                    .or_else(|| native_error.get())
                    .unwrap_or(l.load_failed_hint)
            }
        };
        empty()
            .test_id(if is_not_running {
                "browser-not-running"
            } else {
                "browser-load-failed"
            })
            .h_full()
            .justify_start()
            .child(
                empty_header()
                    .child(empty_media().variant(EmptyMediaVariant::Icon).child(icon(
                        if is_not_running {
                            IconName::WebDesign01
                        } else {
                            IconName::Alert02
                        },
                    )))
                    .child(empty_title().child(text(title_text)))
                    .child(empty_description().child(text(desc_text))),
            )
            .child(
                empty_content()
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .child(when(
                                move || is_not_running,
                                move || {
                                    crate::node::place(
                                        p.not_running_actions,
                                        p.slot_nodes,
                                        "not_running_actions",
                                    )
                                },
                            ))
                            .child(when(
                                move || !is_not_running && p.has_retry.get(),
                                move || {
                                    button()
                                        .on_press(reload_now)
                                        .child(icon(IconName::Refresh))
                                        .child(text(move || labels().retry))
                                },
                            ))
                            .child(when(
                                move || p.has_other_address.get(),
                                move || {
                                    button()
                                        .variant(ButtonVariant::Outline)
                                        .on_press(move || {
                                            cx.emit(BrowserWebPageEvent::OtherAddress)
                                        })
                                        .child(text(move || labels().open_another_address))
                                },
                            )),
                    )
                    .child(when(
                        move || p.has_open_address.get() && p.recent.with(|r| !r.is_empty()),
                        move || {
                            view()
                                .role(AccessibilityRole::Region)
                                .label(move || labels().recent)
                                .mt_4()
                                .w_full()
                                .flex_col()
                                .gap_1()
                                .child(
                                    text(move || labels().recent)
                                        .px_2()
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(|s| {
                                            s.text_size(px(number::text_xs()))
                                                .line_height(LineHeight::Points(px(
                                                    number::leading_xs(),
                                                )))
                                                .text_color(color::muted_foreground())
                                        }),
                                )
                                .child(view().flex_col().child(each(
                                    move || p.recent.get(),
                                    |item| item.address.clone(),
                                    move |item: ReadSignal<BrowserRecent>, _| {
                                        let addr = untracked(|| item.with(|i| i.address.clone()));
                                        let meta = untracked(|| item.with(|i| i.meta.clone()));
                                        let name = match &meta {
                                            Some(m) => SharedString::from(format!("{addr} · {m}")),
                                            None => addr.clone(),
                                        };
                                        let addr_press = addr.clone();
                                        button()
                                            .variant(ButtonVariant::Ghost)
                                            .accessibility_label(name)
                                            .w_full()
                                            .justify_start()
                                            .font_weight(FontWeight::NORMAL)
                                            .on_press(move || {
                                                cx.emit(BrowserWebPageEvent::OpenAddress(
                                                    addr_press.clone(),
                                                ))
                                            })
                                            .child(
                                                glyph_stroked(|| IconName::Globe02, None, "2")
                                                    .size(px(16.0))
                                                    .style_with(|s| {
                                                        s.text_color(color::muted_foreground())
                                                    }),
                                            )
                                            .child(
                                                text(addr.clone())
                                                    .flex_shrink(1.0)
                                                    .min_w_0()
                                                    .number_of_lines(1),
                                            )
                                            .child(when(
                                                {
                                                    let has_meta = meta.is_some();
                                                    move || has_meta
                                                },
                                                {
                                                    let m = meta.clone().unwrap_or_default();
                                                    move || {
                                                        text(m.clone()).ms(Length::Auto).style_with(
                                                            |s| {
                                                                s.text_size(px(number::text_xs()))
                                                                    .text_color(
                                                                        color::muted_foreground(),
                                                                    )
                                                            },
                                                        )
                                                    }
                                                },
                                            ))
                                    },
                                )))
                        },
                    )),
            )
    };

    let notice_mode = computed(move || {
        if p.content.with(|c| c.running == Some(false)) {
            Some(true)
        } else if p.content.with(BrowserWebContent::errored) || native_error.with(Option::is_some) {
            Some(false)
        } else {
            None
        }
    });

    // Console drawer (when `view.console` and either console or network data exists).
    let console_drawer = move || {
        // Its filter is the drawer's, as agentui's BrowserConsole state:
        // cleared when the drawer closes (the tab shown is the view's).
        let filter = signal(SharedString::default());
        let has_messages = move || p.content.with(|c| c.console.is_some());
        let has_network = move || p.content.with(|c| c.network.is_some());
        let both = computed(move || has_messages() && has_network());
        let active_tab = computed(move || {
            if !has_messages() {
                BrowserDrawer::Network
            } else if !has_network() {
                BrowserDrawer::Console
            } else {
                p.view.with(|v| v.drawer.unwrap_or(BrowserDrawer::Console))
            }
        });
        let console_name = move || {
            p.console_title
                .get()
                .unwrap_or_else(|| (labels().console)(0.0))
        };
        let filtered_messages = computed(move || {
            let q = filter.get().trim().to_lowercase();
            p.content.with(|c| {
                c.console
                    .as_ref()
                    .map(|list| {
                        list.iter()
                            .filter(|m| {
                                q.is_empty()
                                    || format!("{} {}", m.text, m.source.as_deref().unwrap_or(""))
                                        .to_lowercase()
                                        .contains(&q)
                            })
                            .cloned()
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            })
        });
        let filtered_requests = computed(move || {
            let q = filter.get().trim().to_lowercase();
            p.content.with(|c| {
                c.network
                    .as_ref()
                    .map(|list| {
                        list.iter()
                            .filter(|r| {
                                if q.is_empty() {
                                    return true;
                                }
                                let status_str = r.status.map(format_count).unwrap_or_default();
                                format!("{} {} {}", r.method, r.url, status_str)
                                    .to_lowercase()
                                    .contains(&q)
                            })
                            .cloned()
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            })
        });

        let filter_box = move || {
            viewer_filter()
                .test_id("browser-filter")
                .label(move || labels().filter)
                .clear_label(move || labels().clear_filter)
                .value(move || filter.get())
                .on_value_change(move |v: &SharedString| filter.set(v.clone()))
                .size(ViewerFilterSize::Sm)
                .ms(Length::Auto)
                .w_32()
                .flex_shrink(1.0)
        };
        let refresh_btn = move || {
            when(
                move || active_tab.get() == BrowserDrawer::Network && p.has_refresh_network.get(),
                move || {
                    viewer_tool()
                        .label(move || labels().refresh_network)
                        .on_press(move || cx.emit(BrowserWebPageEvent::RefreshNetwork))
                        .child(icon(IconName::Refresh))
                },
            )
        };
        let close_btn = move || {
            viewer_tool()
                .label(move || labels().close_console)
                .on_press(move || change_view(&|v| v.console = false))
                .child(icon(IconName::Cancel01))
        };

        let console_list_view = move || {
            scroll()
                .flex_1()
                .min_h_0()
                .role(AccessibilityRole::TabPanel)
                .label(console_name)
                .child(
                    view()
                        .role(AccessibilityRole::List)
                        .label(console_name)
                        .child(when(
                            move || filtered_messages.with(Vec::is_empty),
                            move || {
                                text(move || labels().no_messages)
                                    .px_3()
                                    .py_2()
                                    .style_with(|s| {
                                        s.text_size(px(number::text_xs()))
                                            .text_color(color::muted_foreground())
                                    })
                            },
                        ))
                        .child(each(
                            move || filtered_messages.get(),
                            |m| m.id.clone(),
                            move |msg: ReadSignal<BrowserConsoleMessage>, _| {
                                let m_init = untracked(|| msg.get());
                                let row_id = format!("console:{}", m_init.id);
                                let count_id = format!("console-count:{}", m_init.id);
                                let level = m_init.level;
                                let is_error = level == BrowserConsoleLevel::Error;
                                let is_warn = level == BrowserConsoleLevel::Warning;
                                let level_name = match level {
                                    BrowserConsoleLevel::Error => "error",
                                    BrowserConsoleLevel::Warning => "warning",
                                    BrowserConsoleLevel::Info => "info",
                                    BrowserConsoleLevel::Log => "log",
                                };
                                let icon_name = if is_error || is_warn {
                                    IconName::Alert02
                                } else {
                                    IconName::InformationCircle
                                };
                                view()
                                    .test_id(&row_id)
                                    .role(AccessibilityRole::Group)
                                    .flex_row()
                                    .h_7()
                                    .items_center()
                                    .gap_2()
                                    .border_b(px(1.0))
                                    .ps_3()
                                    .pe_2()
                                    .style_with(move |s| {
                                        let s = s
                                            .font_family(mono_family())
                                            .border_color(color::border())
                                            .text_size(px(number::text_xs()))
                                            .line_height(LineHeight::Points(px(20.0)));
                                        if is_error {
                                            s.bg(color::muted()).text_color(color::foreground())
                                        } else if is_warn {
                                            s.text_color(color::foreground())
                                        } else {
                                            s.text_color(color::muted_foreground())
                                        }
                                    })
                                    .child(
                                        glyph_stroked(move || icon_name, None, "2")
                                            .size(px(14.0))
                                            .flex_shrink_0()
                                            .label(level_name),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_w_0()
                                            .tooltip(
                                                tooltip().child(text(move || {
                                                    msg.with(|m| m.text.clone())
                                                })),
                                            )
                                            .child({
                                                let body =
                                                    untracked(|| msg.with(|m| m.text.clone()));
                                                let prefix = kind_of(&body).map(str::to_string);
                                                match prefix {
                                                    Some(head) => {
                                                        let tail = SharedString::from(
                                                            body[head.len()..].to_string(),
                                                        );
                                                        text("")
                                                            .number_of_lines(1)
                                                            .child(
                                                                text(head).font_weight(
                                                                    FontWeight::SEMIBOLD,
                                                                ),
                                                            )
                                                            .child(text(tail))
                                                    }
                                                    None => text(body).number_of_lines(1),
                                                }
                                            }),
                                    )
                                    .child(when(
                                        move || msg.with(|m| m.count.is_some_and(|c| c > 1.0)),
                                        move || {
                                            let count_str = move || {
                                                msg.with(|m| {
                                                    m.count.map(format_count).unwrap_or_default()
                                                })
                                            };
                                            view()
                                                .test_id(&count_id)
                                                .label(count_str)
                                                .h_4()
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .px_1()
                                                .style_with(|s| {
                                                    s.bg(color::foreground().opacity(0.1))
                                                        .text_size(px(number::text_2xs()))
                                                        .text_color(color::muted_foreground())
                                                })
                                                .child(
                                                    text(count_str)
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .tabular_nums(),
                                                )
                                        },
                                    ))
                                    .child(when(
                                        move || msg.with(|m| m.source.is_some()),
                                        move || {
                                            text(move || {
                                                msg.with(|m| m.source.clone().unwrap_or_default())
                                            })
                                            .flex_shrink_0()
                                            .style_with(|s| s.text_color(color::muted_foreground()))
                                        },
                                    ))
                                    .child(when(
                                        move || is_error && p.has_ask_agent.get(),
                                        move || {
                                            button()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Xs)
                                                .on_press(move || {
                                                    cx.emit(BrowserWebPageEvent::AskAgent(
                                                        msg.get_untracked(),
                                                    ))
                                                })
                                                .child(text(move || labels().ask_agent))
                                        },
                                    ))
                            },
                        )),
                )
        };

        let network_list_view = move || {
            scroll()
                .flex_1()
                .min_h_0()
                .role(AccessibilityRole::TabPanel)
                .label(move || labels().network)
                .child(
                    view()
                        .role(AccessibilityRole::Table)
                        .label(move || labels().network)
                        .w_full()
                        .child(
                            view()
                                .role(AccessibilityRole::Row)
                                .flex_row()
                                .h_7()
                                .items_center()
                                .border_b(px(1.0))
                                .style_with(|s| {
                                    s.bg(color::background())
                                        .border_color(color::border())
                                        .text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(20.0)))
                                        .text_color(color::muted_foreground())
                                })
                                .child(
                                    text(move || labels().request_columns.method)
                                        .role(AccessibilityRole::ColumnHeader)
                                        .w_16()
                                        .ps_3()
                                        .pe_2(),
                                )
                                .child(
                                    text(move || labels().request_columns.url)
                                        .role(AccessibilityRole::ColumnHeader)
                                        .flex_1()
                                        .min_w_0()
                                        .px_2(),
                                )
                                .child(
                                    text(move || labels().request_columns.status)
                                        .role(AccessibilityRole::ColumnHeader)
                                        .w(px(72.0))
                                        .px_2()
                                        .text_right(),
                                )
                                .child(
                                    text(move || labels().request_columns.time)
                                        .role(AccessibilityRole::ColumnHeader)
                                        .w_16()
                                        .px_2()
                                        .text_right(),
                                )
                                .child(
                                    text(move || labels().request_columns.size)
                                        .role(AccessibilityRole::ColumnHeader)
                                        .w(px(72.0))
                                        .ps_2()
                                        .pe_3()
                                        .text_right(),
                                ),
                        )
                        .child(when(
                            move || filtered_requests.with(Vec::is_empty),
                            move || {
                                text(move || labels().no_requests)
                                    .px_3()
                                    .py_1()
                                    .style_with(|s| {
                                        s.text_size(px(number::text_xs()))
                                            .text_color(color::muted_foreground())
                                    })
                            },
                        ))
                        .child(each(
                            move || filtered_requests.get(),
                            |r| r.id.clone(),
                            move |req: ReadSignal<BrowserNetworkRequest>, _| {
                                let r_init = untracked(|| req.get());
                                let row_id = format!("request:{}", r_init.id);
                                let failed = move || req.with(request_failed);
                                view()
                                    .test_id(&row_id)
                                    .role(AccessibilityRole::Row)
                                    .flex_row()
                                    .min_h(px(28.0))
                                    .items_center()
                                    .border_b(px(1.0))
                                    .style_with(move |s| {
                                        let s = s
                                            .font_family(mono_family())
                                            .border_color(color::border())
                                            .text_size(px(number::text_xs()))
                                            .line_height(LineHeight::Points(px(20.0)));
                                        if failed() {
                                            s.bg(color::muted()).text_color(color::foreground())
                                        } else {
                                            s.text_color(color::muted_foreground())
                                        }
                                    })
                                    .child(
                                        text(move || req.with(|r| r.method.clone()))
                                            .w_16()
                                            .ps_3()
                                            .pe_2()
                                            .py_1()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_w_0()
                                            .px_2()
                                            .py_1()
                                            .tooltip(
                                                tooltip().child(text(move || {
                                                    req.with(|r| r.url.clone())
                                                })),
                                            )
                                            .child(
                                                text(move || req.with(|r| r.url.clone()))
                                                    .number_of_lines(1),
                                            ),
                                    )
                                    .child(
                                        text(move || {
                                            let l = labels();
                                            req.with(|r| match r.status {
                                                None => l.pending,
                                                Some(0.0) => l.failed,
                                                Some(s) => format_count(s),
                                            })
                                        })
                                        .w(px(72.0))
                                        .px_2()
                                        .py_1()
                                        .text_right()
                                        .tabular_nums(),
                                    )
                                    .child(
                                        text(move || {
                                            let l = labels();
                                            req.with(|r| {
                                                r.time.map(|t| (l.duration)(t)).unwrap_or_default()
                                            })
                                        })
                                        .w_16()
                                        .px_2()
                                        .py_1()
                                        .text_right()
                                        .tabular_nums(),
                                    )
                                    .child(
                                        text(move || {
                                            let l = labels();
                                            req.with(|r| {
                                                r.size.map(|s| (l.bytes)(s)).unwrap_or_default()
                                            })
                                        })
                                        .w(px(72.0))
                                        .ps_2()
                                        .pe_3()
                                        .py_1()
                                        .text_right()
                                        .tabular_nums(),
                                    )
                            },
                        )),
                )
        };

        view()
            .test_id("browser-console")
            .role(AccessibilityRole::Region)
            .label(move || {
                if has_messages() {
                    console_name()
                } else {
                    labels().network
                }
            })
            .h_64()
            .min_h_0()
            .flex_shrink_0()
            .flex_col()
            .border_t(px(1.0))
            .style_with(|s| s.border_color(color::border()).bg(color::background()))
            .child(
                view()
                    .flex_row()
                    .h_9()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .border_b(px(1.0))
                    .style_with(|s| s.border_color(color::border()))
                    .ps_3()
                    .pe_1()
                    .child(
                        when(
                            move || both.get(),
                            move || {
                                tabs()
                                    .value(move || {
                                        Some(SharedString::from(match active_tab.get() {
                                            BrowserDrawer::Console => "console",
                                            BrowserDrawer::Network => "network",
                                        }))
                                    })
                                    .on_value_change(move |v: &SharedString| {
                                        let next = if v.as_ref() == "network" {
                                            BrowserDrawer::Network
                                        } else {
                                            BrowserDrawer::Console
                                        };
                                        change_view(&move |view| view.drawer = Some(next));
                                    })
                                    .child(
                                        tabs_list()
                                            .h_7()
                                            .flex_shrink_0()
                                            .gap_0p5()
                                            .bg(AdaptiveColor::TRANSPARENT)
                                            .p_0()
                                            .child(
                                                tabs_trigger()
                                                    .value("console")
                                                    .accessibility_label(console_name)
                                                    .h_7()
                                                    .px_2()
                                                    .child(text(move || {
                                                        let n = p
                                                            .content
                                                            .with(BrowserWebContent::errors);
                                                        if n > 0 {
                                                            SharedString::from(format!(
                                                                "{} {n}",
                                                                console_name()
                                                            ))
                                                        } else {
                                                            console_name()
                                                        }
                                                    })),
                                            )
                                            .child(
                                                tabs_trigger()
                                                    .value("network")
                                                    .accessibility_label(move || labels().network)
                                                    .h_7()
                                                    .px_2()
                                                    .child(text(move || {
                                                        let n = p.content.with(|c| {
                                                            c.network.as_ref().map_or(0, Vec::len)
                                                        });
                                                        SharedString::from(format!(
                                                            "{} {n}",
                                                            labels().network
                                                        ))
                                                    })),
                                            ),
                                    )
                            },
                        )
                        .otherwise(move || {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(
                                    text(move || {
                                        if has_messages() {
                                            console_name()
                                        } else {
                                            labels().network
                                        }
                                    })
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(|s| s.text_size(px(number::text_xs()))),
                                )
                                .child(when(
                                    move || {
                                        if has_messages() {
                                            p.content.with(BrowserWebContent::errors) > 0
                                        } else {
                                            has_network()
                                        }
                                    },
                                    move || {
                                        text(move || {
                                            if has_messages() {
                                                p.content
                                                    .with(BrowserWebContent::errors)
                                                    .to_string()
                                            } else {
                                                p.content
                                                    .with(|c| {
                                                        c.network.as_ref().map_or(0, Vec::len)
                                                    })
                                                    .to_string()
                                            }
                                        })
                                        .tabular_nums()
                                        .style_with(|s| {
                                            s.text_size(px(number::text_xs()))
                                                .text_color(color::muted_foreground())
                                        })
                                    },
                                ))
                        }),
                    )
                    .child(filter_box())
                    .child(refresh_btn())
                    .child(close_btn()),
            )
            .child(
                when(
                    move || active_tab.get() == BrowserDrawer::Console,
                    console_list_view,
                )
                .otherwise(network_list_view),
            )
    };

    // Main page tree (kept mounted unless a notice replaces it).
    let page_body = move || {
        let device_box = computed(move || {
            let v = p.view.get();
            device_layout(v.device, v.rotated, room.get())
        });

        view()
                .test_id("browser-web")
                .relative()
                .flex_col()
                .flex_1()
                .min_h_0()
                .app_class(p.class)
                // Agent bar at the top when the agent drives the page.
                .child(when(
                    move || p.content.with(|c| c.agent.is_some()),
                    move || {
                        view()
                            .test_id("browser-agent-bar")
                            .accessibility_live_region(|| LiveRegion::Polite)
                            .flex_row()
                            .h_9()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .ps_3()
                            .pe_1()
                            .style_with(|s| {
                                s.bg(color::foreground())
                                    .text_color(color::background())
                                    .text_size(px(number::text_xs()))
                            })
                            .child(
                                glyph_stroked(|| IconName::Robot01, None, "2")
                                    .size(px(14.0))
                                    .flex_shrink_0()
                                    .accessible(false)
                                    .style_with(|s| s.text_color(color::background())),
                            )
                            .child(
                                text("")
                                    .flex_1()
                                    .min_w_0()
                                    .number_of_lines(1)
                                    .child(
                                        text(move || labels().agent_using)
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(|s| s.text_color(color::background())),
                                    )
                                    .child(text(move || {
                                        p.content.with(|c| {
                                            c.agent
                                                .as_ref()
                                                .and_then(|a| a.action.as_ref())
                                                .map(|act| SharedString::from(format!(" · {act}")))
                                                .unwrap_or_default()
                                        })
                                    })
                                    .style_with(|s| {
                                        s.text_color(color::background().opacity(0.7))
                                    })),
                            )
                            .child(when(
                                move || p.has_take_over.get(),
                                move || {
                                    button()
                                        .variant(ButtonVariant::Default)
                                        .size(ButtonSize::Xs)
                                        .ms(Length::Auto)
                                        .font_weight(FontWeight::NORMAL)
                                        .style_with(|s| {
                                            s.bg(color::background().opacity(0.15))
                                                .text_color(color::background())
                                        })
                                        .hover(|s| s.bg(color::background().opacity(0.2)))
                                        .on_press(move || cx.emit(BrowserWebPageEvent::TakeOver))
                                        .child(text(move || labels().take_over))
                                },
                            ))
                    },
                ))
                // Stage (fill or scaled device bezel — keeps the inner WebView mounted across preset/rotation changes).
                .child(
                    view()
                        .test_id("browser-web-stage")
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .on_layout(move |b: &Bounds<Points>| {
                            let next = (b.size.width.0, b.size.height.0);
                            let prev = room.get_untracked();
                            if prev != next {
                                room.set(next);
                                if prev.0 != next.0 && next.0 > 0.0 {
                                    cx.emit(BrowserWebPageEvent::StageWidth(f64::from(next.0)));
                                }
                            }
                        })
                        .style_with(move |s| {
                            if device_box.get().is_some() {
                                s.flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_3()
                                    .bg(color::muted().opacity(0.5))
                            } else {
                                s
                            }
                        })
                        .child(
                            // Device bezel (or full stage when `Fill`).
                            view()
                                .test_id("browser-device")
                                .relative()
                                .style_with(move |s| {
                                    if let Some((w, h, scale)) = device_box.get() {
                                        let r = number::radius_2xl() + number::radius_md();
                                        s.flex_shrink_0()
                                            .w(px((w * scale) as f32))
                                            .h(px((h * scale) as f32))
                                            .rounded(px(r))
                                            .bg(color::background())
                                            .p(px(1.0))
                                            .border_1()
                                            .border_color(color::border())
                                            .ring(px(8.0))
                                            .ring_color(color::background())
                                    } else {
                                        s.flex_1().min_h_0().w_full().h_full()
                                    }
                                })
                                .child(
                                    // Inner clip container.
                                    view()
                                        .overflow_hidden()
                                        .style_with(move |s| {
                                            if device_box.get().is_some() {
                                                let r = number::radius_2xl() + number::radius_md();
                                                s.absolute().inset_0().rounded(px(r))
                                            } else {
                                                s.relative().flex_1().min_h_0().w_full().h_full()
                                            }
                                        })
                                        .child(
                                            // Page box at CSS pixels, scaled from top-left when in device mode.
                                            view()
                                                .style_with(move |s| {
                                                    if let Some((w, h, scale)) = device_box.get() {
                                                        s.absolute()
                                                            .top_0()
                                                            .left_0()
                                                            .origin_top_left()
                                                            .w(px(w as f32))
                                                            .h(px(h as f32))
                                                            .scale(scale as f32)
                                                    } else {
                                                        s.relative()
                                                            .flex_1()
                                                            .min_h_0()
                                                            .w_full()
                                                            .h_full()
                                                    }
                                                })
                                                // Page content: remote, screenshot, or native WebView.
                                                .child(dynamic(move || {
                                                    match stage_kind.get() {
                                                        StageKind::Remote => browser_remote_page()
                                                            .title(move || p.title.get())
                                                            .host(host)
                                                            .page(move || p.page.get())
                                                            .remote(move || {
                                                                p.content.with(|c| {
                                                                    c.remote
                                                                        .clone()
                                                                        .unwrap_or_default()
                                                                })
                                                            })
                                                            .inert(move || {
                                                                p.content.with(|c| {
                                                                    c.agent.is_some()
                                                                }) || p.view.with(|v| v.picking)
                                                            })
                                                            .has_copy_selection(move || {
                                                                p.has_copy_remote_selection.get()
                                                            })
                                                            .shortcuts(move || {
                                                                p.remote_shortcuts.get()
                                                            })
                                                            .labels(move || labels().remote)
                                                            .page_says(move || {
                                                                p.remote_page_says.get()
                                                            })
                                                            .render_surface(move |part: &BrowserRemoteSurface| {
                                                                let part = part.clone();
                                                                view().flex_1().min_h_0().child(
                                                                    untracked(|| p.render_remote_surface.get())
                                                                        .map(|r| {
                                                                            r.render(
                                                                                format!("surface:{}", part.key),
                                                                                part,
                                                                            )
                                                                        }),
                                                                )
                                                            })
                                                            .on_input(
                                                                move |input: &BrowserRemoteInput| {
                                                                    cx.emit(
                                                                        BrowserWebPageEvent::RemoteInput(
                                                                            input.clone(),
                                                                        ),
                                                                    )
                                                                },
                                                            )
                                                            .on_copy_selection(
                                                                move |event: &BrowserRemotePageEvent| {
                                                                    if let BrowserRemotePageEvent::CopySelection { action, .. } = event {
                                                                        copies.update(|c| *c += 1);
                                                                        let id = copies.get_untracked();
                                                                        cx.emit(
                                                                            BrowserWebPageEvent::CopyRemoteSelection {
                                                                                action: action.clone(),
                                                                                copy: id as f64,
                                                                            },
                                                                        );
                                                                    }
                                                                },
                                                            )
                                                            .into_element(),
                                                        StageKind::Screenshot => image(move || {
                                                            ImageSrc::from(
                                                                p.content
                                                                    .with(|c| {
                                                                        c.screenshot
                                                                            .clone()
                                                                            .unwrap_or_default()
                                                                    })
                                                                    .to_string(),
                                                            )
                                                        })
                                                        .label(move || p.title.get())
                                                        .w_full()
                                                        .flex_1()
                                                        .into_element(),
                                                        StageKind::Html | StageKind::Url => {
                                                            let kind =
                                                                untracked(|| stage_kind.get());
                                                            let wv = if kind == StageKind::Html {
                                                                web_view_html(
                                                                    move || {
                                                                        p.content
                                                                            .with(|c| {
                                                                                c.html
                                                                                    .clone()
                                                                                    .unwrap_or_default()
                                                                                    .to_string()
                                                                            })
                                                                    },
                                                                    None,
                                                                )
                                                            } else {
                                                                web_view(move || {
                                                                    p.content.with(|c| {
                                                                        c.url.to_string()
                                                                    })
                                                                })
                                                            };
                                                            wv.element_ref(&web_ref)
                                                                .test_id("browser-native-page")
                                                                .label(move || p.title.get())
                                                                .focusable(move || {
                                                                    p.content.with(|c| {
                                                                        c.agent.is_none()
                                                                    })
                                                                })
                                                                .accessible(move || {
                                                                    p.content.with(|c| {
                                                                        c.agent.is_none()
                                                                    })
                                                                })
                                                                .zoomable(true)
                                                                .flex_1()
                                                                .min_h_0()
                                                                .bg(PAGE_WHITE)
                                                                .on_load_start(
                                                                    move |_: &WebNavigation| {
                                                                        loading.set(true);
                                                                    },
                                                                )
                                                                .on_load(move |nav: &WebNavigation| {
                                                                    loading.set(false);
                                                                    apply_scheme();
                                                                    cx.emit(
                                                                        BrowserWebPageEvent::NavigationChange {
                                                                            url: nav.url.clone().into(),
                                                                            title: nav.title.clone().into(),
                                                                            can_go_back: nav.can_go_back,
                                                                            can_go_forward: nav.can_go_forward,
                                                                            loading: nav.loading,
                                                                        },
                                                                    );
                                                                    cx.emit(BrowserWebPageEvent::Loaded);
                                                                })
                                                                .on_navigation_state_change(
                                                                    move |nav: &WebNavigation| {
                                                                        cx.emit(
                                                                            BrowserWebPageEvent::NavigationChange {
                                                                                url: nav.url.clone().into(),
                                                                                title: nav.title.clone().into(),
                                                                                can_go_back: nav.can_go_back,
                                                                                can_go_forward: nav.can_go_forward,
                                                                                loading: nav.loading,
                                                                            },
                                                                        );
                                                                    },
                                                                )
                                                                .on_error(move |msg: &str| {
                                                                    loading.set(false);
                                                                    native_error.set(Some(
                                                                        msg.to_string().into(),
                                                                    ));
                                                                })
                                                                .into_element()
                                                        }
                                                    }
                                                }))
                                                // Loading spinner overlay while the native web view loads.
                                                .child(when(
                                                    move || {
                                                        loading.get()
                                                            && matches!(
                                                                stage_kind.get(),
                                                                StageKind::Html | StageKind::Url
                                                            )
                                                    },
                                                    move || {
                                                        view()
                                                            .absolute()
                                                            .inset_0()
                                                            .items_center()
                                                            .justify_center()
                                                            .style_with(|s| {
                                                                s.bg(color::background())
                                                            })
                                                            .child(spinner().style_with(|s| {
                                                                s.text_color(
                                                                    color::muted_foreground(),
                                                                )
                                                            }))
                                                    },
                                                ))
                                                // Agent layer: blocks input, draws target outline and agent cursor.
                                                .child(when(
                                                    move || p.content.with(|c| c.agent.is_some()),
                                                    move || {
                                                        view()
                                                            .test_id("browser-agent-layer")
                                                            .absolute()
                                                            .inset_0()
                                                            .cursor(Cursor::NotAllowed)
                                                            .on_press(move || {})
                                                            .child(when(
                                                                move || {
                                                                    p.content.with(|c| {
                                                                        c.agent
                                                                            .as_ref()
                                                                            .and_then(|a| a.target)
                                                                            .is_some()
                                                                    })
                                                                },
                                                                move || {
                                                                    view()
                                                                        .test_id(
                                                                            "browser-agent-target",
                                                                        )
                                                                        .pointer_events(
                                                                            PointerEvents::None,
                                                                        )
                                                                        .absolute()
                                                                        .style_with(move |s| {
                                                                            let b = p
                                                                                .content
                                                                                .with(|c| {
                                                                                    c.agent
                                                                                        .as_ref()
                                                                                        .and_then(
                                                                                            |a| {
                                                                                                a.target
                                                                                            },
                                                                                        )
                                                                                        .unwrap_or_default()
                                                                                });
                                                                            s.left(px(
                                                                                (b.x - 4.0) as f32,
                                                                            ))
                                                                            .top(px(
                                                                                (b.y - 4.0) as f32,
                                                                            ))
                                                                            .w(px(
                                                                                (b.width + 8.0)
                                                                                    as f32,
                                                                            ))
                                                                            .h(px(
                                                                                (b.height + 8.0)
                                                                                    as f32,
                                                                            ))
                                                                            .rounded(px(
                                                                                number::radius_md(),
                                                                            ))
                                                                            .ring(px(
                                                                                number::line_mark(),
                                                                            ))
                                                                            .ring_color(PAGE_INK)
                                                                            .outline(px(2.0))
                                                                            .outline_offset(px(2.0))
                                                                            .outline_color(
                                                                                PAGE_WHITE
                                                                                    .opacity(0.8),
                                                                            )
                                                                        })
                                                                },
                                                            ))
                                                            .child(when(
                                                                move || {
                                                                    p.content.with(|c| {
                                                                        c.agent
                                                                            .as_ref()
                                                                            .and_then(|a| {
                                                                                a.cursor.as_ref()
                                                                            })
                                                                            .is_some()
                                                                    })
                                                                },
                                                                move || {
                                                                    view()
                                                                        .test_id(
                                                                            "browser-agent-cursor",
                                                                        )
                                                                        .pointer_events(
                                                                            PointerEvents::None,
                                                                        )
                                                                        .absolute()
                                                                        .z_index(10)
                                                                        .style_with(move |s| {
                                                                            let cur = p
                                                                                .content
                                                                                .with(|c| {
                                                                                    c.agent
                                                                                        .as_ref()
                                                                                        .and_then(
                                                                                            |a| {
                                                                                                a.cursor
                                                                                                    .clone()
                                                                                            },
                                                                                        )
                                                                                        .unwrap_or_default()
                                                                                });
                                                                            s.left(px(
                                                                                cur.x as f32,
                                                                            ))
                                                                            .top(px(cur.y as f32))
                                                                            .text_color(PAGE_INK)
                                                                        })
                                                                        .child(
                                                                            svg(
                                                                                ImageSrc::svg_markup(
                                                                                    AGENT_CURSOR_SVG,
                                                                                ),
                                                                            )
                                                                            .size(px(18.0))
                                                                            .accessible(false)
                                                                            .text_color(PAGE_INK),
                                                                        )
                                                                        .child(when(
                                                                            move || {
                                                                                p.content.with(
                                                                                    |c| {
                                                                                        c.agent
                                                                                            .as_ref()
                                                                                            .and_then(|a| a.cursor.as_ref())
                                                                                            .and_then(|cur| cur.label.as_ref())
                                                                                            .is_some()
                                                                                    },
                                                                                )
                                                                            },
                                                                            move || {
                                                                                view()
                                                                                    .pointer_events(
                                                                                        PointerEvents::None,
                                                                                    )
                                                                                    .absolute()
                                                                                    .left(px(16.0))
                                                                                    .top(px(16.0))
                                                                                    .h_6()
                                                                                    .items_center()
                                                                                    .justify_center()
                                                                                    .px_2()
                                                                                    .style_with(
                                                                                        |s| {
                                                                                            s.rounded(px(number::radius_md()))
                                                                                                .bg(PAGE_INK)
                                                                                                .ring(px(1.0))
                                                                                                .ring_color(PAGE_WHITE.opacity(0.7))
                                                                                                .text_color(PAGE_WHITE)
                                                                                                .text_size(px(number::text_xs()))
                                                                                        },
                                                                                    )
                                                                                    .child(
                                                                                        text(move || {
                                                                                            p.content.with(|c| {
                                                                                                c.agent
                                                                                                    .as_ref()
                                                                                                    .and_then(|a| a.cursor.as_ref())
                                                                                                    .and_then(|cur| cur.label.clone())
                                                                                                    .unwrap_or_default()
                                                                                            })
                                                                                        })
                                                                                        .font_weight(FontWeight::MEDIUM),
                                                                                    )
                                                                            },
                                                                        ))
                                                                },
                                                            ))
                                                    },
                                                ))
                                                // Pick layer: hovers, outlines, names, and asks what to do.
                                                .child(when(move || picking_active.get(), move || {
                                                        let inspect_move = inspect_at;
                                                        let inspect_click = inspect_at;
                                                        let shown = computed(move || {
                                                            picked.get().or_else(|| hovered.get())
                                                        });
                                                        // Escape leaves the picked card first, then leaves picking.
                                                        untracked(|| {
                                                            on_key_with(
                                                                "escape",
                                                                KeyOptions {
                                                                    when: When::Always,
                                                                    over_focused: true.into(),
                                                                    ..KeyOptions::default()
                                                                },
                                                                move |_| {
                                                                    if picked
                                                                        .get_untracked()
                                                                        .is_some()
                                                                    {
                                                                        picked.set(None);
                                                                    } else {
                                                                        change_view(&|v| {
                                                                            v.picking = false
                                                                        });
                                                                    }
                                                                },
                                                            );
                                                        });
                                                        view()
                                                            .test_id("browser-pick-layer")
                                                            .absolute()
                                                            .inset_0()
                                                            .cursor(Cursor::Crosshair)
                                                            .on_mouse_move(move |e: &MouseEvent| {
                                                                if picked.get_untracked().is_none()
                                                                {
                                                                    inspect_move(
                                                                        f64::from(e.position.x.0),
                                                                        f64::from(e.position.y.0),
                                                                        false,
                                                                    );
                                                                }
                                                            })
                                                            .on_mouse_leave(move |_: &MouseEvent| {
                                                                if picked.get_untracked().is_none()
                                                                {
                                                                    asked.update(|n| *n += 1);
                                                                    hovered.set(None);
                                                                }
                                                            })
                                                            .on_press(move |e: &PressEvent| {
                                                                if picked.get_untracked().is_some()
                                                                {
                                                                    return;
                                                                }
                                                                if let Some(el) =
                                                                    hovered.get_untracked()
                                                                {
                                                                    picked.set(Some(el));
                                                                } else {
                                                                    inspect_click(
                                                                        f64::from(e.position.x.0),
                                                                        f64::from(e.position.y.0),
                                                                        true,
                                                                    );
                                                                }
                                                            })
                                                            .child(when(
                                                                move || shown.with(Option::is_some),
                                                                move || {
                                                                    let chip_name = move || {
                                                                        let el = shown
                                                                            .get()
                                                                            .unwrap_or_default();
                                                                        SharedString::from(format!(
                                                                            "{} · {} × {}",
                                                                            el.selector,
                                                                            el.r#box.width.round(),
                                                                            el.r#box.height.round(),
                                                                        ))
                                                                    };
                                                                    view()
                                                                        .pointer_events(
                                                                            PointerEvents::None,
                                                                        )
                                                                        .absolute()
                                                                        .inset_0()
                                                                        .child(
                                                                            view()
                                                                                .test_id("browser-pick-outline")
                                                                                .pointer_events(PointerEvents::None)
                                                                                .absolute()
                                                                                .border_dashed()
                                                                                .style_with(move |s| {
                                                                                    let b = shown.with(|el| el.as_ref().map(|x| x.r#box).unwrap_or_default());
                                                                                    s.left(px((b.x - 4.0) as f32))
                                                                                        .top(px((b.y - 4.0) as f32))
                                                                                        .w(px((b.width + 8.0) as f32))
                                                                                        .h(px((b.height + 8.0) as f32))
                                                                                        .rounded(px(number::radius_md()))
                                                                                        .border(px(number::line_mark()))
                                                                                        .border_color(color::foreground().opacity(0.7))
                                                                                        .bg(color::foreground().opacity(0.05))
                                                                                        .outline(px(1.0))
                                                                                        .outline_color(color::background().opacity(0.8))
                                                                                }),
                                                                        )
                                                                        .child(
                                                                            view()
                                                                                .test_id("browser-pick-chip")
                                                                                .label(chip_name)
                                                                                .pointer_events(PointerEvents::None)
                                                                                .absolute()
                                                                                .flex_row()
                                                                                .h_6()
                                                                                .items_center()
                                                                                .gap_1()
                                                                                .px_2()
                                                                                .style_with(move |s| {
                                                                                    let b = shown.with(|el| el.as_ref().map(|x| x.r#box).unwrap_or_default());
                                                                                    s.left(px((b.x - 4.0) as f32))
                                                                                        .top(px((b.y + b.height + 12.0) as f32))
                                                                                        .rounded(px(number::radius_md()))
                                                                                        .bg(PAGE_INK)
                                                                                        .ring(px(1.0))
                                                                                        .ring_color(PAGE_WHITE.opacity(0.7))
                                                                                        .text_color(PAGE_WHITE)
                                                                                        .text_size(px(number::text_xs()))
                                                                                })
                                                                                .child(when(
                                                                                    move || shown.with(|el| el.as_ref().and_then(|x| x.tag.as_ref()).is_some()),
                                                                                    move || {
                                                                                        text(move || {
                                                                                            shown.with(|el| el.as_ref().and_then(|x| x.tag.clone()).unwrap_or_default())
                                                                                        })
                                                                                        .font_weight(FontWeight::MEDIUM)
                                                                                    },
                                                                                ))
                                                                                .child(
                                                                                    text(move || {
                                                                                        shown.with(|el| {
                                                                                            let Some(x) = el.as_ref() else {
                                                                                                return SharedString::default();
                                                                                            };
                                                                                            let tag_len = x.tag.as_ref().map_or(0, |t| t.len());
                                                                                            let rest = x.selector.get(tag_len..).unwrap_or("");
                                                                                            if rest.is_empty() {
                                                                                                x.selector.clone()
                                                                                            } else {
                                                                                                SharedString::from(rest.to_string())
                                                                                            }
                                                                                        })
                                                                                    })
                                                                                    .style_with(|s| {
                                                                                        s.font_family(mono_family())
                                                                                            .text_color(PAGE_WHITE.opacity(0.7))
                                                                                    }),
                                                                                )
                                                                                .child(
                                                                                    text(move || {
                                                                                        shown.with(|el| {
                                                                                            let b = el.as_ref().map(|x| x.r#box).unwrap_or_default();
                                                                                            SharedString::from(format!("{} × {}", b.width.round(), b.height.round()))
                                                                                        })
                                                                                    })
                                                                                    .tabular_nums(),
                                                                                ),
                                                                        )
                                                                },
                                                            ))
                                                            .child(when(
                                                                move || picked.with(Option::is_some),
                                                                move || {
                                                                        view()
                                                                            .test_id("browser-pick-card")
                                                                            .role(AccessibilityRole::Group)
                                                                            .label(move || {
                                                                                picked.with(|el| {
                                                                                    el.as_ref()
                                                                                        .map(|x| x.selector.clone())
                                                                                        .unwrap_or_default()
                                                                                })
                                                                            })
                                                                            .absolute()
                                                                            .z_index(20)
                                                                            .w(px(304.0))
                                                                            .flex_col()
                                                                            .gap_2()
                                                                            .p_3()
                                                                            .cursor(Cursor::Auto)
                                                                            .on_press(move || {})
                                                                            .on_mouse_move(move |_: &MouseEvent| {})
                                                                            .style_with(move |s| {
                                                                                let b = picked.with(|el| el.as_ref().map(|x| x.r#box).unwrap_or_default());
                                                                                s.left(px((b.x - 4.0).max(8.0) as f32))
                                                                                    .top(px((b.y + b.height + 52.0) as f32))
                                                                                    .rounded(px(number::radius_lg()))
                                                                                    .bg(color::popover())
                                                                                    .text_color(color::popover_foreground())
                                                                                    .shadow(shadow::FLOAT.layers())
                                                                            })
                                                                            .child(
                                                                                view()
                                                                                    .flex_row()
                                                                                    .items_center()
                                                                                    .gap_1()
                                                                                    .child(
                                                                                        glyph_stroked(|| IconName::CursorMagicSelection02, None, "2")
                                                                                            .size(px(12.0))
                                                                                            .accessible(false)
                                                                                            .style_with(|s| s.text_color(color::muted_foreground())),
                                                                                    )
                                                                                    .child(
                                                                                        text(move || {
                                                                                            picked.with(|el| {
                                                                                                el.as_ref()
                                                                                                    .map(|x| x.selector.clone())
                                                                                                    .unwrap_or_default()
                                                                                            })
                                                                                        })
                                                                                        .flex_1()
                                                                                        .min_w_0()
                                                                                        .number_of_lines(1)
                                                                                        .style_with(|s| {
                                                                                            s.font_family(mono_family())
                                                                                                .text_size(px(number::text_xs()))
                                                                                                .text_color(color::muted_foreground())
                                                                                        }),
                                                                                    ),
                                                                            )
                                                                            .child(
                                                                                nsh_core::element::input()
                                                                                    .element_ref(&request_ref)
                                                                                    .test_id("browser-pick-request")
                                                                                    .label(move || labels().request)
                                                                                    .auto_focus(true)
                                                                                    .multiline(true)
                                                                                    .submit_behavior(SubmitBehavior::Submit)
                                                                                    .value(move || request_text.get().to_string())
                                                                                    .on_change(move |v: &str| {
                                                                                        request_text.set(v.to_string().into())
                                                                                    })
                                                                                    .on_submit(move |_: &str| submit_pick())
                                                                                    .w_full()
                                                                                    .min_h(px(40.0))
                                                                                    .max_h(px(160.0))
                                                                                    .bg(AdaptiveColor::TRANSPARENT)
                                                                                    .outline_none()
                                                                                    .style_with(|s| {
                                                                                        s.text_size(px(number::text_2sm()))
                                                                                            .line_height(LineHeight::Points(px(20.0)))
                                                                                            .text_color(color::foreground())
                                                                                    }),
                                                                            )
                                                                            .child(
                                                                                view()
                                                                                    .flex_row()
                                                                                    .items_center()
                                                                                    .gap_1()
                                                                                    .child(
                                                                                        viewer_tool()
                                                                                            .label(move || labels().with_screenshot)
                                                                                            .pressed(move || Some(with_screenshot.get()))
                                                                                            .on_press(move || {
                                                                                                with_screenshot.update(|s| *s = !*s)
                                                                                            })
                                                                                            .child(icon(IconName::Camera01)),
                                                                                    )
                                                                                    .child(
                                                                                        button()
                                                                                            .variant(ButtonVariant::Ghost)
                                                                                            .size(ButtonSize::Sm)
                                                                                            .ms(Length::Auto)
                                                                                            .on_press(move || picked.set(None))
                                                                                            .child(text(move || labels().cancel)),
                                                                                    )
                                                                                    .child(
                                                                                        button()
                                                                                            .size(ButtonSize::Sm)
                                                                                            .accessibility_label(move || Some(labels().add_to_chat))
                                                                                            .on_press(submit_pick)
                                                                                            .child(text(move || labels().add_to_chat))
                                                                                            .child(
                                                                                                kbd()
                                                                                                    .h_4()
                                                                                                    .min_w_0()
                                                                                                    .bg(AdaptiveColor::TRANSPARENT)
                                                                                                    .px_0()
                                                                                                    .opacity(0.6)
                                                                                                    .child(text("↵")),
                                                                                            ),
                                                                                    ),
                                                                            )
                                                                    },
                                                            ))
                                                    })),
                                        ),
                                ),
                        )
                        // Device size pill at the bottom of the stage.
                        .child(when(
                            move || device_box.with(Option::is_some),
                            move || {
                                let size_text = move || {
                                    let Some((w, h, scale)) = device_box.get() else {
                                        return SharedString::default();
                                    };
                                    SharedString::from(format!(
                                        "{w} × {h} · {}%",
                                        (scale * 100.0).round() as i64
                                    ))
                                };
                                view()
                                    .test_id("browser-device-size")
                                    .label(size_text)
                                    .absolute()
                                    .bottom_3()
                                    .h_6()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .px_3()
                                    .style_with(|s| {
                                        s.bg(color::background())
                                            .shadow(shadow::FLOAT.layers())
                                    })
                                    .child(
                                        text(size_text)
                                            .tabular_nums()
                                            .style_with(|s| {
                                                s.text_size(px(number::text_xs()))
                                                    .text_color(color::muted_foreground())
                                            }),
                                    )
                            },
                        )),
                )
                // Inset ring around the page while the agent drives it.
                .child(when(
                    move || p.content.with(|c| c.agent.is_some()),
                    move || {
                        view()
                            .pointer_events(PointerEvents::None)
                            .accessible(false)
                            .absolute()
                            .inset_0()
                            .style_with(|s| {
                                s.inset_ring(px(number::line_mark()))
                                    .inset_ring_color(color::foreground())
                            })
                    },
                ))
    };

    view()
        .flex_1()
        .min_h_0()
        .flex_col()
        .child(dynamic(move || match notice_mode.get() {
            Some(is_not_running) => notice_view(is_not_running).into_element(),
            None => page_body().into_element(),
        }))
        // Console / Network drawer stays available even while a notice is shown
        // (matching agentui's BrowserWebPage).
        .child(when(
            move || {
                p.view.with(|v| v.console)
                    && p.content
                        .with(|c| c.console.is_some() || c.network.is_some())
            },
            console_drawer,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_and_words() {
        assert_eq!(host_of("https://example.com/a?b"), "example.com");
        assert_eq!(host_of("http://localhost:5173/"), "localhost:5173");
        assert_eq!(host_of("not an address"), "not an address");
        let l = BrowserWebLabels::default();
        assert_eq!((l.console)(0.0), "Console");
        assert_eq!((l.console)(1.0), "Console, 1 error");
        assert_eq!((l.console)(3.0), "Console, 3 errors");
        assert_eq!((l.bytes)(512.0), "512 B");
        assert_eq!((l.bytes)(1536.0), "1.5 KB");
        assert_eq!((l.duration)(120.4), "120 ms");
        assert_eq!((l.duration)(1500.0), "1.50 s");
        assert_eq!(
            (l.load_failed)("localhost:5173"),
            "Could not load localhost:5173"
        );
    }

    #[test]
    fn devices_and_errors() {
        assert_eq!(BrowserDevice::Phone.size(), Some((390.0, 844.0)));
        assert_eq!(BrowserDevice::Fill.size(), None);
        let c = BrowserWebContent {
            console: Some(vec![
                BrowserConsoleMessage {
                    level: BrowserConsoleLevel::Error,
                    ..Default::default()
                },
                BrowserConsoleMessage::default(),
            ]),
            ..Default::default()
        };
        assert_eq!(c.errors(), 1);
        assert!(!c.errored());
    }

    #[test]
    fn kinds_requests_and_device_layout() {
        assert_eq!(kind_of("TypeError: missing"), Some("TypeError:"));
        assert_eq!(
            kind_of("Uncaught RangeError: boom"),
            Some("Uncaught RangeError:")
        );
        assert_eq!(kind_of("Error: nope"), Some("Error:"));
        assert_eq!(kind_of("DOMException: denied"), Some("DOMException:"));
        assert_eq!(kind_of("404 GET /api"), None);
        assert_eq!(kind_of("not an Error: here"), None);

        let req = |status| BrowserNetworkRequest {
            status,
            ..Default::default()
        };
        assert!(!request_failed(&req(None)));
        assert!(request_failed(&req(Some(0.0))));
        assert!(!request_failed(&req(Some(200.0))));
        assert!(request_failed(&req(Some(404.0))));
        assert!(request_failed(&req(Some(500.0))));

        assert_eq!(
            device_layout(BrowserDevice::Fill, false, (560.0, 700.0)),
            None
        );
        let (w, h, s) = device_layout(BrowserDevice::Phone, false, (560.0, 700.0)).unwrap();
        assert_eq!((w, h), (390.0, 844.0));
        assert!((s - (700.0 - 112.0) / 844.0).abs() < 1e-6);
        let (rw, rh, _) = device_layout(BrowserDevice::Phone, true, (560.0, 700.0)).unwrap();
        assert_eq!((rw, rh), (844.0, 390.0));

        let parsed = parse_evaluated_element(&serde_json::json!({
            "selector": "button.cta",
            "tag": "button",
            "text": "Go",
            "box": { "x": 10.0, "y": 20.0, "width": 80.0, "height": 32.0 }
        }))
        .unwrap();
        assert_eq!(parsed.selector, "button.cta");
        assert_eq!(parsed.r#box.width, 80.0);
        assert!(parse_evaluated_element(&serde_json::json!(null)).is_none());
    }
}

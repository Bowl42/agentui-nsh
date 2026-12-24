//! AgentApp and its parts: agentui's `src/components/agent-app/agent-app.tsx`,
//! written by hand. agentui lays
//! the page out from the DOM: a ResizeObserver on its root, CSS variables
//! on `<html>`, portals into the titlebar, a panel's content moved between
//! its places, `document.activeElement` read as a panel closes. Here the
//! root's width is its `on_layout` into a signal and the layout a memo of
//! it (crate::shell::layout, agentui's arithmetic, tested there); the
//! sidebar's width is crate::ui::sidebar's provider's `sidebarWidth`; the
//! titlebar is nsh-base's TitleBar (the window's own controls, its drag)
//! and the header's place in it a builder the header gives the layout;
//! the panels are nsh-base's resizable panel group beside the main area,
//! the crate's held Sheet over it, its Drawer on a phone.
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentApp
// source-sha256: 4d018a6050292d7a057b66dbaafd750f3b3e61c2263fa5361c54e16cd5bb615c
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#useAgentAppLayout
// source-sha256: f60ca040951c66872cbea77e1447e34e68eddd0605d122b392fd167d7ea30a02
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#Titlebar
// source-sha256: 8980223d0f0819db91d51f0f884149833112f58bd4b6acf9199a527efefc77fd
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#TitlebarButton
// source-sha256: 5d43cc436887787ae4ea0e00b88a1c8ac3b622f1b005c83f40bd57782de6e4a7
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#SheetReset
// source-sha256: 560c725dfcd2f3e9aeb7d55743dd0e85cb61cb42c8851a3e90e7a20d4b44461d
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppHeader
// source-sha256: 7f481a10ed5aa5f7274bcebb82ed098083858f2f8eab0ecd44fe647ede7ed847
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppColumn
// source-sha256: 6c6ad542d2a213c5ab2184e1bb7119473c7c94a48b4d9402352ebfebfa3af4f3
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppDock
// source-sha256: c85baf7e854732f63a7c9667830f027c5cf45bad4d5cd7e9f5a18aa0fb910c60
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppStart
// source-sha256: c4ebb6ac9461449ad272916205504033642aff0973ec5b2d17d7077ab90eb910
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppPanels
// source-sha256: be2ddf8d9ca491d92971c039d248cd3ec55c7d9ab0faaa10c1b31dbcf5b9754a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#PanelBar
// source-sha256: 6a581034a8a0c38edde9f79785a4d8bd7b783ce2bfd60f86ef8ea67d493a0f77
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppPanelTrigger
// source-sha256: 371ba85b4de839a458040ab4a4d8ac0ba748e473560229bc69a2fd453ca4f474
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppPanelExpand
// source-sha256: c24f4b8a17ac645f3363b45002f6beab166de7b9b711726b3ff227f024390add
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#AgentAppPanelClose
// source-sha256: d49be665ff5af20931e1c1ced0d0ab9a05256a02d694732072612b23952ec530
// source-rev: 00d0a93

// tsx2rs-override: src/components/agent-app/agent-app.tsx#useSidebarWidth
// source-sha256: 8d2d26213fbf9bb0362836e7dd1d63815e11a7cae6b3a7c811e1ca3009941313
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#panelPixels
// source-sha256: 863334e6db75c624eccb6547b1c53985b9e99ceb51d1a1f6949fa5e31e248ebd
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app.tsx#opensElsewhere
// source-sha256: 0b08d9684afef6ed9fd8ad4a225c09d9df64a3dc15bb987deac8133c46c9a722
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{element::Idiom, platform::ReservedRegionKind, prelude::*};
// The idiom JS sees: over the prelude's.
use crate::platform::idiom;
use crate::scroll::scroll;

use super::project_picker::{AppProject, own_name, project_name};
use crate::func::Func;
use crate::shell::layout::{self as shape, LayoutInput, PanelNeed, PanelWidth, Segments};
use crate::ui::{
    button::{ButtonSize, ButtonVariant},
    icon::{IconName, glyph_stroked},
    sheet::SheetSide,
    sidebar::SidebarContext,
};

/// Content one part makes for another's place (agentui's portals): the
/// header's for the titlebar's. Equal by pointer.
#[derive(Clone)]
pub struct Place(pub Rc<dyn Fn() -> AnyElement>);

impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// A sidebar's own button, which its rail shows while it is folded.
#[derive(Clone, PartialEq)]
pub struct SidebarAction {
    /// Its name.
    pub label: SharedString,
    /// Its shortcut, as `aria-keyshortcuts` says it.
    pub keys: Option<SharedString>,
    /// What it does.
    pub run: Func<dyn Fn()>,
}

/// agentui's `SidebarActions`: a new conversation and search, for the rail.
#[derive(Clone, PartialEq, Default)]
pub struct SidebarActions {
    /// A new conversation.
    pub new_conversation: Option<SidebarAction>,
    /// Search.
    pub search: Option<SidebarAction>,
}

/// agentui's `Layout`: how an AgentApp lays out at its width, a struct of
/// accessors made once by the app (contexts holding
/// functions).
#[derive(Clone, Copy)]
pub struct Layout {
    /// A phone's layout.
    pub phone: Memo<bool>,
    /// From 640pt, the sidebar folded to the rail for want of room.
    pub folded: Memo<bool>,
    /// The rail has the sidebar's button, a new conversation and search.
    pub rail_controls: Memo<bool>,
    /// The sidebar's button's name.
    pub toggle_label: Memo<SharedString>,
    /// The sidebar's buttons, for the rail while it is folded.
    pub sidebar_actions: Signal<Option<SidebarActions>>,
    /// Open as a book (two screens side by side across a vertical fold).
    pub book: Memo<bool>,
    /// The book fold's hinge and second screen start, in points.
    pub book_segments: Memo<Option<Segments>>,
    /// The sidebar pinned as a book's first screen (no panel beside).
    pub pinned: Memo<bool>,
    /// End padding keeping a pinned sidebar's rows clear of the hinge.
    pub pinned_end: Memo<Option<f64>>,
    /// Half open as a laptop (horizontal fold): top screen end and bottom start.
    pub tabletop: Memo<Option<Segments>>,
    /// Open as a book with a panel beside: main and panel each on a screen.
    pub split: Memo<bool>,
    /// The main area's narrowest beside a panel.
    pub min_main_width: Memo<f64>,
    /// Whether the sidebar closes while a panel is open beside.
    pub fold_for_panel: Memo<bool>,
    /// `railPlacement="sidebar"`.
    pub rail_in_sidebar: Memo<bool>,
    /// The sidebar's variant, inset or not, as the sidebar says.
    pub sidebar_inset: Signal<Option<bool>>,
    /// Folded, the main area a card past the rail on the sidebar's colour.
    pub cards: Memo<bool>,
    /// A bar across the window's top.
    pub titlebar: Memo<bool>,
    /// Where the titlebar meets the system's own items (agentui's root variables).
    pub titlebar_insets: Prop<Option<AgentAppTitlebarInsets>>,
    /// The rail's column before the sidebar, in points; 0 with none.
    pub rail_width: Memo<f64>,
    /// The header's content for the titlebar's place.
    pub titlebar_header: Signal<Option<Place>>,
    /// The panel expanded over the main area: the header's place goes too.
    pub titlebar_covered: Signal<bool>,
    /// A panel beside's bar for the titlebar's place over it (agentui's
    /// `titlebarPanelSlot`), and that place's width.
    pub titlebar_panel: Signal<Option<Place>>,
    /// The titlebar's place over the panel: its width.
    pub titlebar_panel_width: Signal<f32>,
    /// The sidebar's edge (SidebarEdge), drawn by AgentApp after the main
    /// area: it lies over the main area's first points, and nsh orders Tab
    /// by stacking, so raising it (or lowering the main area) would put the
    /// main area's stops before the sidebar's.
    pub edge: Signal<Option<Place>>,
    /// Gives the main area the keyboard's focus (agentui's
    /// `#agent-app-main`, `tabIndex={-1}`): the skip link's target, and
    /// where the focus goes from a closing panel with no trigger on the page.
    pub focus_main: Stored<Rc<dyn Fn()>>,
    input: Memo<Option<LayoutInput>>,
    panel: Signal<Option<PanelNeed>>,
}

impl Layout {
    /// agentui's `fitsBeside`: an open panel this narrow has room beside the main area.
    pub fn fits_beside(&self, min_width: PanelWidth) -> bool {
        match self.input.get() {
            Some(i) => i.fits_beside(min_width),
            None => !self.phone.get(),
        }
    }

    /// agentui's `panelRoom`: the widest a panel opens to beside a sidebar this wide.
    pub fn panel_room(&self, sidebar_width: f64) -> f64 {
        self.input
            .get()
            .map_or(f64::INFINITY, |i| i.panel_room(sidebar_width))
    }

    /// agentui's `setPanel`: a panel's need, open or not; `None` as it goes.
    pub fn set_panel(&self, panel: Option<PanelNeed>) {
        if self.panel.get_untracked() != panel {
            self.panel.set(panel);
        }
    }
}

/// agentui's `useAgentAppLayout`: the AgentApp's layout; out of one, by
/// the idiom alone.
pub fn use_agent_app_layout() -> Layout {
    if let Some(l) = use_context::<Layout>() {
        return l;
    }
    let phone = matches!(idiom(), Idiom::Phone);
    let no = computed(|| false);
    Layout {
        phone: computed(move || phone),
        folded: no,
        rail_controls: no,
        toggle_label: computed(|| SharedString::from("Toggle Sidebar")),
        sidebar_actions: signal(None),
        book: no,
        book_segments: computed(|| None),
        pinned: no,
        pinned_end: computed(|| None),
        tabletop: computed(|| None),
        split: no,
        min_main_width: computed(|| 0.0),
        fold_for_panel: no,
        rail_in_sidebar: no,
        sidebar_inset: signal(None),
        cards: no,
        titlebar: no,
        titlebar_insets: Prop::from(None),
        rail_width: computed(|| 0.0),
        titlebar_header: signal(None),
        titlebar_covered: signal(false),
        titlebar_panel: signal(None),
        titlebar_panel_width: signal(0.0),
        edge: signal(None),
        focus_main: stored(Rc::new(|| {}) as Rc<dyn Fn()>),
        input: computed(|| None),
        panel: signal(None),
    }
}

/// agentui's `SidebarWidth`: the sidebar's width, which its edge changes.
#[derive(Clone, Copy)]
pub struct SidebarWidth {
    /// Its width as drawn.
    pub width: Memo<f64>,
    /// `minSidebarWidth`.
    pub min: Memo<f64>,
    /// `maxSidebarWidth`.
    pub max: Memo<f64>,
    /// As the reader drags its edge, or by keys.
    pub resize: Stored<Rc<dyn Fn(f64)>>,
    /// The width the reader settled on.
    pub commit: Stored<Rc<dyn Fn(f64)>>,
    /// While its edge is dragged.
    pub set_dragging: Stored<Rc<dyn Fn(bool)>>,
}

/// agentui's `useSidebarWidth`: for an AgentAppSidebar's edge.
pub fn use_sidebar_width() -> Option<SidebarWidth> {
    use_context::<SidebarWidth>()
}

/// agentui's `AgentAppLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppLabels {
    /// The skip link to the main area.
    #[prop(default = AgentAppLabels::default().skip)]
    pub skip: SharedString,
    /// The main area's landmark (agentui's `<main>`; nsh has no main role,
    /// so it is a group named this).
    #[prop(default = AgentAppLabels::default().main)]
    pub main: SharedString,
    /// The sidebar's button.
    #[prop(default = AgentAppLabels::default().toggle_sidebar)]
    pub toggle_sidebar: SharedString,
    /// The titlebar's back button.
    #[prop(default = AgentAppLabels::default().back)]
    pub back: SharedString,
    /// The titlebar's forward button.
    #[prop(default = AgentAppLabels::default().forward)]
    pub forward: SharedString,
}

impl Default for AgentAppLabels {
    fn default() -> Self {
        Self {
            skip: "Skip to main content".into(),
            main: "Main".into(),
            toggle_sidebar: "Toggle Sidebar".into(),
            back: "Back".into(),
            forward: "Forward".into(),
        }
    }
}

/// agentui's `AgentAppTitlebarAction`: a titlebar button to go back or forward.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct AgentAppTitlebarAction {
    /// Nowhere to go.
    #[prop(default)]
    pub disabled: bool,
}

/// Where the titlebar shares the window's top with the system (agentui's
/// root variables `--agent-app-titlebar-inset`, `-height`, `-top`, `-end`,
/// which an app sets where the window gives no Window Controls Overlay or
/// the bar shares a system row with the system's status items). Each is in
/// points; an unset one keeps agentui's default.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct AgentAppTitlebarInsets {
    /// Room for the window's own buttons at the bar's start, where the
    /// window does not say it (`--agent-app-titlebar-inset`).
    pub inset: Option<f64>,
    /// The bar's height (`--agent-app-titlebar-height`, default 40).
    pub height: Option<f64>,
    /// Its content's offset from the row's top (`--agent-app-titlebar-top`).
    pub top: Option<f64>,
    /// Room its end leaves for the system's items (`--agent-app-titlebar-end`).
    pub end: Option<f64>,
    /// Room the shell's bottom chrome takes (`--agent-app-inset-bottom`).
    pub bottom: Option<f64>,
}

/// An AgentApp's `railPlacement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentAppRailPlacement {
    /// `"column"`: a column at the window's edge.
    #[default]
    Column,
    /// `"sidebar"`: a bar at the sidebar's foot.
    Sidebar,
}

/// The props of [`AgentApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppProps {
    /// Its sidebar (an AgentAppSidebar), drawn by its renderer. agentui's
    /// is an element; a TSX app's slot inside the sidebar provider's
    /// children would not be placed (nsh), a renderer's content is.
    pub sidebar: Prop<Option<Renderer<SidebarAt>>>,
    /// An AgentAppRail: the app's areas. Drawn by its renderer where it
    /// shows: the column (`menu: false`) or a phone's bar (`menu: true`).
    pub rail: Prop<Option<Renderer<RailMode>>>,
    /// The sidebar's width at first, in points (default 240, 268 on a touch screen).
    pub default_sidebar_width: Prop<Option<f64>>,
    /// The idiom as the app's JS sees it, `"phone"`, `"pad"` or `"desktop"`
    /// (port-only; unset, nsh's `idiom()`): a test's platform stand-in
    /// reaches JS alone, so a face passes it on.
    pub idiom: Prop<Option<SharedString>>,
    /// `minSidebarWidth` (default 208).
    #[prop(default = 208.0)]
    pub min_sidebar_width: Prop<f64>,
    /// `maxSidebarWidth` (default 480).
    #[prop(default = 480.0)]
    pub max_sidebar_width: Prop<f64>,
    /// The main area's narrowest (default 600): with less room, the
    /// sidebar folds to a sheet, then a panel goes over the page.
    #[prop(default = 600.0)]
    pub min_main_width: Prop<f64>,
    /// On a touch screen, the main area as narrow as this beside the
    /// sidebar before it folds (default 432; `None`: fold).
    #[prop(default = Some(432.0))]
    pub min_touch_main_width: Prop<Option<f64>>,
    /// Port-only: disables `min_touch_main_width` (agentui's `minTouchMainWidth={false}`)
    /// from JS where `undefined` falls back to the prop default.
    #[prop(default)]
    pub no_touch_main_width: Prop<bool>,
    /// The sidebar folds while a panel is open beside (default true).
    #[prop(default = true)]
    pub fold_for_panel: Prop<bool>,
    /// Where the app's areas are from 640pt (default `"column"`).
    #[prop(default)]
    pub rail_placement: Prop<AgentAppRailPlacement>,
    /// A bar across the window's top, for a desktop app's window.
    #[prop(default)]
    pub titlebar: Prop<bool>,
    /// The titlebar's back button (`Back` its press).
    pub back: Prop<Option<AgentAppTitlebarAction>>,
    /// The titlebar's forward button (`Forward` its press).
    pub forward: Prop<Option<AgentAppTitlebarAction>>,
    /// Where the titlebar meets the system's own items (agentui's root
    /// variables).
    pub titlebar_insets: Prop<Option<AgentAppTitlebarInsets>>,
    /// The on-screen keyboard's height in points (port-only; unset, nsh's
    /// `keyboard_height()`): a test's stand-in reaches JS only.
    pub keyboard: Prop<Option<f32>>,
    /// Open at first (default true).
    #[prop(default = true)]
    pub default_open: Prop<bool>,
    /// Open (controlled).
    pub open: Prop<Option<bool>>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<AgentAppLabels>,
    /// The main area's content.
    pub children: Prop<Children>,
}

/// The events of an [`AgentApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppEvent {
    /// The sidebar opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// The width the reader dragged the sidebar to, in points (`onSidebarWidthChange`).
    #[args(width)]
    SidebarWidthChange(f64),
    /// The titlebar's back button (`titlebar.back.onClick`).
    Back,
    /// The titlebar's forward button (`titlebar.forward.onClick`).
    Forward,
}

/// Where a rail is drawn: its own column, or a menu in the sidebar
/// (agentui's ModeContext).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, JsObject)]
pub struct RailMode {
    /// A bar at the sidebar's foot (a phone's sheet, `railPlacement="sidebar"`).
    pub menu: bool,
}

/// The app's rail as AgentApp gives it to the rail's places (agentui's RailContext).
#[derive(Clone)]
pub struct RailSource(pub Prop<Option<Renderer<RailMode>>>);

/// The rail drawn in `mode`, its parts told where they are.
pub fn place_rail(source: RailSource, mode: RailMode, key: &'static str) -> AnyElement {
    dynamic(move || {
        let render = source.0.get()?;
        provide_context(mode);
        // Its content as tall as its place (the column's), as the sidebar's.
        let placed = render.render(key, mode);
        Some(if mode.menu {
            placed.into_element()
        } else {
            placed.flex_row().self_stretch().into_element()
        })
    })
    .into_element()
}

/// What an AgentAppPanels' `panel` renderer is given: always the same, as
/// the sidebar's (each place draws it under its own key).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, JsObject)]
pub struct PanelAt {}

/// What an AgentApp's `sidebar` renderer is given: always the same, so
/// the sidebar is made once and keeps its state as it folds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, JsObject)]
pub struct SidebarAt {}

/// Where a header's or a panel's `actions` are drawn: what their renderer
/// is given. agentui's are elements its portal moves into the titlebar;
/// nsh places a slot only in the component it was given to, so the
/// actions are a renderer, which draws them wherever they go (the window's
/// titlebar is the app's tree, not the header's).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, JsObject)]
pub struct ActionsPlace {
    /// In the window's titlebar.
    pub titlebar: bool,
}

/// The app's `actions` drawn here (under `key`, one per place), in a row
/// of their own laid out as the row around them (`gap` its gap), the panel
/// they are about given to them (the titlebar is outside the panels).
fn place_actions(
    actions: Prop<Option<Renderer<ActionsPlace>>>,
    key: &'static str,
    titlebar: bool,
    gap: f32,
    panel: Option<PanelState>,
) -> AnyElement {
    dynamic(move || {
        let render = actions.get()?;
        let row = render
            .render(key, ActionsPlace { titlebar })
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(px(gap));
        Some(match panel {
            Some(panel) => panel_scope()
                .panel(PanelGiven(panel))
                .child(row)
                .into_element(),
            None => row.into_element(),
        })
    })
    .into_element()
}

/// A panel handed to [`PanelScope`]: Rust's alone.
#[derive(Clone, Copy)]
struct PanelGiven(PanelState);

impl PartialEq for PanelGiven {
    fn eq(&self, other: &Self) -> bool {
        self.0.element == other.0.element
    }
}

impl std::fmt::Debug for PanelGiven {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PanelGiven")
    }
}

impl nsh_core::element::JsValue for PanelGiven {
    fn ts_type(_types: &mut nsh_core::element::TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        Err(nsh_core::element::PropError(
            "a panel is given in Rust".into(),
        ))
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        Ok(nsh_core::element::JsOwned::new(host, host.undefined()))
    }
}

/// The props of [`PanelScope`].
#[derive(Debug, Clone, PartialEq, Props)]
struct PanelScopeProps {
    panel: Prop<Option<PanelGiven>>,
    #[prop(default)]
    fill: Prop<bool>,
    children: Prop<Children>,
}

/// Its children see `panel` as the panels' own parts do: what the
/// titlebar draws for a header or a panel's bar is AgentApp's tree, outside
/// the panels, and a component reads the contexts of the components it is
/// placed under (React's portal keeps the tree's contexts).
#[component]
fn PanelScope(props: PanelScopeProps) -> impl IntoElement {
    if let Some(PanelGiven(panel)) = untracked(|| props.panel.get()) {
        provide_context(panel);
    }
    let fill = untracked(|| props.fill.get());
    view()
        .flex_row()
        .style_with(move |s| {
            if fill {
                s.flex_1().min_w_0().h_full()
            } else {
                s.flex_shrink_0()
            }
        })
        .child(props.children)
}

/// agentui's skip link: first in the page, heard but not seen until the
/// keyboard's focus is on it, then over the window's top start corner; it
/// sends the focus to the main area (not by its address: the app may route
/// by it).
fn skip_link(
    label: impl Fn() -> SharedString + 'static,
    go: impl Fn() + 'static,
) -> (AnyElement, AnyElement) {
    let label = Rc::new(label);
    let go = Rc::new(go);
    // nsh orders Tab's stops by their stacking too (a child raised by `zIndex`
    // goes after its siblings): the link itself is never raised, so it stays
    // the first stop before the titlebar and sidebar. While the keyboard is on
    // it, what shows is its face, raised over the page (the titlebar's too):
    // unheard, not a stop, pressed as the link is.
    let link = element_ref();
    let shown = signal(false);
    link.on_focus_in(move || shown.set(true));
    link.on_focus_out(move || shown.set(false));
    let face = {
        let (label, go) = (label.clone(), go.clone());
        move || {
            let label = label.clone();
            let go = go.clone();
            view()
                .test_id("agent-app-skip-link-face")
                .accessible(false)
                .absolute()
                .top_2()
                .left_2()
                .z_index(50)
                .px_3()
                .py_2()
                .rounded(px(crate::theme::number::radius_md()))
                .bg(crate::theme::color::background())
                .shadow(crate::theme::shadow::FLOAT.layers())
                .app_class(Some(SharedString::from("ring-3 ring-ring/50")))
                .on_press(move || go())
                .child(
                    text(move || label())
                        .whitespace_nowrap()
                        .text_color(crate::theme::color::foreground())
                        .text_size(px(crate::theme::number::text_sm()))
                        .line_height(nsh_core::LineHeight::Points(px(
                            crate::theme::number::leading_sm(),
                        ))),
                )
        }
    };
    let link_el = nsh_base::link()
        .test_id("agent-app-skip-link")
        .element_ref(&link)
        .href(Some(SharedString::from("#agent-app-main")))
        .open_with(nsh_base::LinkOpenWith::App)
        .on_open(move |_: &SharedString| go())
        // `sr-only`: a 1x1 clipped box out of the flow.
        .absolute()
        .top_0()
        .left_0()
        .w(px(1.0))
        .h(px(1.0))
        .overflow_hidden()
        .opacity(0.0)
        .child(text(move || label()).whitespace_nowrap())
        .into_element();
    (link_el, when(move || shown.get(), face).into_element())
}

const GHOST: ButtonVariant = ButtonVariant::Ghost;

fn icon(name: IconName) -> nsh_core::element::Image {
    glyph_stroked(move || name, None, "2")
        .size(px(16.0))
        .accessible(false)
}

/// agentui's `TitlebarButton`: a ghost icon button, named in its hint.
fn titlebar_button(
    name: IconName,
    label: impl Fn() -> SharedString + Copy + 'static,
    disabled: impl Fn() -> bool + 'static,
    press: impl Fn() + 'static,
) -> AnyElement {
    crate::ui::button::button()
        .variant(GHOST)
        .size(ButtonSize::IconSm)
        .accessibility_label(move || Some(label()))
        .disabled(disabled)
        .tooltip(crate::ui::tooltip::tooltip().child(text(label)))
        .on_press(press)
        .child(icon(name))
        .into_element()
}

/// agentui's `Titlebar`: on the window's colour across its top (nsh-base's
/// TitleBar: clear of the window's own buttons, dragging the window), its
/// start as wide as the rail and the sidebar beside the main area, the
/// sidebar's rule on up through it; then the header's place.
#[component]
fn Titlebar(props: TitlebarProps, cx: Scope<AgentAppEvent>) -> impl IntoElement {
    let (labels, back, forward, insets) = (props.labels, props.back, props.forward, props.insets);
    let inset = move |f: fn(&AgentAppTitlebarInsets) -> Option<f64>| {
        insets.with(|i| i.as_ref().and_then(f)).unwrap_or(0.0) as f32
    };
    // agentui's start: past the window's own buttons, which nsh-base's
    // TitleBar keeps clear of where the window says them
    // (`env(titlebar-area-x)`); else the app's `inset`.
    let window = nsh_core::element::desktop::current_window();
    let own = computed(move || window.title_bar().left.0);
    let layout = use_agent_app_layout();
    let rail_width = layout.rail_width;
    let width = use_sidebar_width().map_or_else(|| computed(|| 0.0), |w| w.width);
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let beside = computed(move || sidebar.is_some_and(|s| s.open.get()) && !layout.folded.get());
    let start = view()
        .test_id("agent-app-titlebar-start")
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap_0p5()
        .pe_2()
        .ps(move || px((inset(|i| i.inset) - own.get()).max(0.0)))
        .app_class(Some(SharedString::from("text-muted-foreground")))
        .style_with(move |s| {
            if beside.get() {
                // Its end on the sidebar's, wherever the window's buttons put its start.
                let from = own.get().max(inset(|i| i.inset));
                s.w(px(((width.get() + rail_width.get()) as f32 - from).max(0.0)))
                    .border_r_1()
                    .border_color(crate::theme::color::border())
            } else {
                s
            }
        })
        .child(when(
            move || back.with(Option::is_some),
            move || {
                titlebar_button(
                    IconName::ArrowLeft01,
                    move || labels.get().back,
                    move || back.get().is_some_and(|b| b.disabled),
                    move || cx.emit(AgentAppEvent::Back),
                )
            },
        ))
        .child(when(
            move || forward.with(Option::is_some),
            move || {
                titlebar_button(
                    IconName::ArrowRight01,
                    move || labels.get().forward,
                    move || forward.get().is_some_and(|b| b.disabled),
                    move || cx.emit(AgentAppEvent::Forward),
                )
            },
        ))
        .child(when(
            move || !layout.pinned.get(),
            move || {
                titlebar_button(
                    IconName::SidebarLeft,
                    move || labels.get().toggle_sidebar,
                    || false,
                    move || {
                        if let Some(s) = sidebar {
                            (s.toggle_sidebar.get())()
                        }
                    },
                )
            },
        ));
    nsh_base::title_bar()
        .test_id("agent-app-titlebar")
        .w_full()
        .flex_shrink_0()
        .h(move || px(insets.with(|i| i.and_then(|i| i.height)).unwrap_or(40.0) as f32))
        .pt(move || px(inset(|i| i.top)))
        .pe(move || px(inset(|i| i.end) + 8.0))
        .z_index(20)
        .flex_row()
        .app_class(Some(SharedString::from("bg-frame")))
        .child(start)
        .child(
            view()
                .test_id("agent-app-titlebar-header")
                .flex_row()
                .flex_1()
                .min_w_0()
                .items_center()
                .style_with(move |s| {
                    if layout.titlebar_covered.get() {
                        s.hidden()
                    } else {
                        s
                    }
                })
                .child(dynamic(move || {
                    layout.titlebar_header.get().map(|p| (p.0)())
                })),
        )
        // Over a panel beside the main area, its bar: as wide as it, the line
        // between them on up through the bar (agentui's `agent-app-titlebar-panel`).
        .child(when(
            move || layout.titlebar_panel.with(Option::is_some),
            move || {
                view()
                    .test_id("agent-app-titlebar-panel")
                    .relative()
                    .flex_row()
                    .h_full()
                    .border_l_1()
                    .border_color(crate::theme::color::border())
                    .style_with(move |s| {
                        if layout.titlebar_covered.get() {
                            s.flex_1().min_w_0()
                        } else {
                            s.flex_shrink_0().w(px(layout.titlebar_panel_width.get()))
                        }
                    })
                    .child(dynamic(move || {
                        layout.titlebar_panel.get().map(|p| (p.0)())
                    }))
            },
        ))
}

/// The props of [`Titlebar`].
#[derive(Debug, Clone, PartialEq, Props)]
struct TitlebarProps {
    #[prop(default)]
    labels: Prop<AgentAppLabels>,
    back: Prop<Option<AgentAppTitlebarAction>>,
    forward: Prop<Option<AgentAppTitlebarAction>>,
    insets: Prop<Option<AgentAppTitlebarInsets>>,
}

/// agentui's `SheetReset`: a sheet's sidebar closes as it goes back beside
/// the main area, so it does not open by itself the next time it folds.
#[component]
fn SheetReset(_props: SheetResetProps) -> impl IntoElement {
    if let Some(s) = use_context::<SidebarContext>().map(|c| c.0) {
        let was = stored(untracked(|| s.is_mobile.get()));
        effect(move || {
            let now = s.is_mobile.get();
            if was.replace(now) != now {
                untracked(|| (s.set_open_mobile.get())(false));
            }
        });
    }
    view().hidden()
}

/// The props of [`SheetReset`].
#[derive(Debug, Clone, PartialEq, Props)]
struct SheetResetProps {}

/// agentui's `AgentApp`: an agent app's page, its sidebar (an
/// AgentAppSidebar) and the main area for what is open. ⌘B or Ctrl+B
/// opens and closes the sidebar. The main area is never narrower than
/// `minMainWidth`: with less room the sidebar folds to the rail and opens
/// as a sheet; on a phone it is a sheet. An AgentAppRail is a column before
/// the sidebar, kept while it is closed.
#[component]
pub fn AgentApp(props: AgentAppProps, cx: Scope<AgentAppEvent>) -> impl IntoElement {
    if let Some(seen) = untracked(|| props.idiom.get()) {
        crate::platform::see_idiom(&seen);
    }
    let phone = matches!(idiom(), Idiom::Phone);
    let coarse = !matches!(idiom(), Idiom::Desktop);
    // Until the reader drags it: the default, wider for a finger.
    let dragged = signal(None::<f64>);
    let dragging = signal(false);
    let area = signal(None::<f64>);
    let panel = signal(None::<PanelNeed>);
    let sidebar_inset = signal(None::<bool>);
    let rail_in_sidebar =
        computed(move || props.rail_placement.get() == AgentAppRailPlacement::Sidebar);
    let has_rail = computed(move || props.rail.with(Option::is_some));
    // agentui's `useSegments` over nsh's `reserved_regions()`: a vertical
    // division is a book fold (`horizontal-viewport-segments: 2`), a
    // horizontal division is tabletop (`vertical-viewport-segments: 2`).
    let book_segments = computed(move || {
        if phone {
            return None;
        }
        reserved_regions()
            .iter()
            .find(|r| {
                r.kind == ReservedRegionKind::Division && r.bounds.size.height > r.bounds.size.width
            })
            .map(|r| Segments {
                hinge: f64::from(r.bounds.origin.x.0.round()),
                start: f64::from((r.bounds.origin.x.0 + r.bounds.size.width.0).round()),
            })
    });
    let tabletop = computed(move || {
        reserved_regions()
            .iter()
            .find(|r| {
                r.kind == ReservedRegionKind::Division && r.bounds.size.width > r.bounds.size.height
            })
            .map(|r| Segments {
                hinge: f64::from(r.bounds.origin.y.0.round()),
                start: f64::from((r.bounds.origin.y.0 + r.bounds.size.height.0).round()),
            })
    });
    let input = computed(move || LayoutInput {
        phone,
        coarse,
        area: area.get(),
        rail: has_rail.get(),
        rail_in_sidebar: rail_in_sidebar.get(),
        width: dragged
            .get()
            .or(props.default_sidebar_width.get())
            .unwrap_or(if coarse {
                shape::TOUCH_SIDEBAR_WIDTH
            } else {
                shape::SIDEBAR_WIDTH
            }),
        min_sidebar: props.min_sidebar_width.get(),
        max_sidebar: props.max_sidebar_width.get(),
        min_main: props.min_main_width.get(),
        min_touch_main: if props.no_touch_main_width.get() {
            None
        } else {
            props.min_touch_main_width.get()
        },
        panel: panel.get(),
        book: book_segments.get(),
        sidebar_inset: sidebar_inset.get(),
    });
    let shape = computed(move || input.get().compute());
    let folded = computed(move || shape.get().folded);
    let book = computed(move || book_segments.get().is_some());
    let pinned = computed(move || shape.get().pinned);
    let pinned_end = computed(move || shape.get().pinned_end);
    let split = computed(move || shape.get().split);
    if use_context::<crate::shell::fold::FoldStore>().is_none() {
        crate::shell::fold::provide_fold_store(Default::default());
    }
    let column = computed(move || !rail_in_sidebar.get() && has_rail.get());
    let cards = computed(move || folded.get() && sidebar_inset.get() == Some(true));
    let titlebar_on = computed(move || !phone && props.titlebar.get());
    let rail_width = computed(move || if column.get() { shape::RAIL_WIDTH } else { 0.0 });
    // agentui's main area (`tabIndex={-1}`): focused by the skip link and
    // by a closing panel with no trigger, no stop of Tab otherwise. nsh has
    // no such focus, so the area is a stop while the focus is sent there,
    // and stops being one as the focus leaves it.
    let main = element_ref();
    let main_stop = signal(false);
    main.on_focus_out(move || main_stop.set(false));
    let focus_main = stored(Rc::new(move || {
        main_stop.set(true);
        main.focus();
    }) as Rc<dyn Fn()>);
    let layout = Layout {
        phone: computed(move || phone),
        folded,
        rail_controls: folded,
        toggle_label: computed(move || props.labels.get().toggle_sidebar),
        sidebar_actions: signal(None),
        book,
        book_segments,
        pinned,
        pinned_end,
        tabletop,
        split,
        min_main_width: computed(move || props.min_main_width.get()),
        fold_for_panel: computed(move || props.fold_for_panel.get()),
        rail_in_sidebar,
        sidebar_inset,
        cards,
        titlebar: titlebar_on,
        titlebar_insets: props.titlebar_insets,
        rail_width,
        titlebar_header: signal(None),
        titlebar_covered: signal(false),
        titlebar_panel: signal(None),
        titlebar_panel_width: signal(0.0),
        edge: signal(None),
        focus_main,
        input: computed(move || Some(input.get())),
        panel,
    };
    provide_context(layout);
    let clamp = move |w: f64| untracked(|| input.get().clamp(w));
    let width = computed(move || {
        let c = shape.get();
        c.pinned_width.unwrap_or(c.shown_width)
    });
    provide_context(SidebarWidth {
        width,
        min: computed(move || props.min_sidebar_width.get()),
        max: computed(move || props.max_sidebar_width.get()),
        resize: stored(Rc::new(move |w: f64| dragged.set(Some(clamp(w)))) as Rc<dyn Fn(f64)>),
        commit: stored(Rc::new(move |w: f64| {
            let w = clamp(w);
            dragged.set(Some(w));
            cx.emit(AgentAppEvent::SidebarWidthChange(w));
        }) as Rc<dyn Fn(f64)>),
        set_dragging: stored(Rc::new(move |d: bool| dragging.set(d)) as Rc<dyn Fn(bool)>),
    });
    provide_context(RailSource(props.rail));
    // The dialogs, sheets and drawers open in the app: a panel about to
    // cover the page waits for one to close (agentui's `dialogOpen()`).
    provide_context(crate::popup::OpenModals(signal(0)));
    let root_class = move || {
        let mut c = String::from("h-full min-h-0 overflow-hidden");
        if cards.get() {
            c.push_str(" bg-sidebar");
        }
        if titlebar_on.get() {
            c.push_str(" bg-frame");
        }
        Some(SharedString::from(c))
    };
    let inset_class = move || {
        let mut c = String::from("min-h-0 min-w-0 overflow-hidden");
        if cards.get() && !split.get() {
            c.push_str(" m-2 rounded-xl");
            if !rail_in_sidebar.get() {
                c.push_str(" ms-0");
            }
        }
        if titlebar_on.get() {
            c.push_str(" border-t border-border");
            if !split.get() {
                c.push_str(" rounded-e-xl border-e border-b");
            }
            if folded.get() {
                c.push_str(" rounded-s-xl border-s");
            }
        }
        Some(SharedString::from(c))
    };
    // The skip link first, before the provider: the provider places its
    // sidebar before the children it is given, so inside it the link would
    // not be the first stop of Tab, as agentui's is.
    let (skip, skip_face) = skip_link(
        move || props.labels.get().skip,
        move || (focus_main.get())(),
    );
    let provider = crate::ui::sidebar::sidebar_provider()
        .test_id("agent-app")
        .default_open(props.default_open)
        .open(move || {
            if pinned.get() {
                Some(true)
            } else {
                props.open.get()
            }
        })
        .sheet(move || shape.get().sheet)
        .sidebar_width(move || Some(width.get()))
        .on_open_change(move |open: &bool| cx.emit(AgentAppEvent::OpenChange(*open)))
        .on_layout(move |b: &Bounds<Points>| {
            let w = f64::from(b.size.width.0.round());
            // An unplaced window can report zero before its first layout.
            // It has no usable column yet, so do not mount the sheet rail.
            if w > 0.0 && area.get_untracked() != Some(w) {
                area.set(Some(w));
            }
        })
        .app_class(root_class)
        .style_with(|s| s.flex_col())
        // Keep the titlebar's stacking local to its row. nsh walks siblings
        // in paint order, and the titlebar precedes the sidebar and main in
        // agentui's DOM. Its height reserves the space above both columns.
        .child(when(titlebar_on, move || {
            view().flex_shrink_0().child(
                titlebar()
                    .labels(props.labels)
                    .back(props.back)
                    .forward(props.forward)
                    .insets(props.titlebar_insets)
                    .on_back(move || cx.emit(AgentAppEvent::Back))
                    .on_forward(move || cx.emit(AgentAppEvent::Forward)),
            )
        }));
    let body = view()
        .flex_row()
        .flex_1()
        .min_h_0()
        .app_class(move || {
            (titlebar_on.get() && !split.get()).then(|| SharedString::from("pe-2 pb-2"))
        })
        .child(sheet_reset())
        // The column at the start edge from 640pt: the app's rail, or, folded, the sidebar's own.
        .child(when(
            move || !phone && !rail_in_sidebar.get() && (has_rail.get() || folded.get()),
            move || {
                // As tall as the app (agentui's column in the wrapper's row).
                view().flex_row().flex_shrink_0().self_stretch().child(
                    when(has_rail, move || {
                        place_rail(RailSource(props.rail), RailMode { menu: false }, "rail")
                    })
                    .otherwise(super::agent_app_rail::rail_column),
                )
            },
        ))
        .child(dynamic(move || {
            props.sidebar.get().map(|render| {
                render
                    .render("sidebar", SidebarAt {})
                    .test_id("agent-app-sidebar")
                    .flex_row()
                    .flex_shrink_0()
                    .self_stretch()
            })
        }))
        .child({
            // agentui's `CoverPageContainer container={main}`: a touch-first
            // screen's pages opened in the main area cover it.
            // Its corners are set by the main area (MainArea), whose body
            // reads the provider's count of inset sidebars.
            let cover = super::cover_page::CoverContainer::provide(main);
            main_area()
                .test_id("agent-app-main")
                .label(move || props.labels.get().main)
                .element_ref(&main)
                .focusable(main_stop)
                .on_layout(move |_: &Bounds<Points>| cover.measure())
                .app_class(inset_class)
                .child(props.children)
        })
        // The sidebar's edge, at its end, after the main area (see `Layout::edge`).
        .child(sidebar_edge_host());
    // A phone's status bar, home indicator and software keyboard: agentui's
    // page sits in the browser's viewport; a native window's root does not,
    // so on a phone the app pads the part of the safe area / keyboard that
    // still overlaps it (measured: a host that already insets gets none).
    let root = element_ref();
    let surface = signal(None::<(f32, f32)>);
    let measure_surface = move || {
        if !phone {
            return;
        }
        spawn(async move {
            if let Some(m) = root.measure().await {
                let top = m.page.y.0.round();
                let bottom = (m.page.y.0 + m.frame.size.height.0).round();
                if surface.get_untracked() != Some((top, bottom)) {
                    surface.set(Some((top, bottom)));
                }
            }
        });
    };
    view()
        .relative()
        .w_full()
        .h_full()
        .min_h_0()
        .element_ref(&root)
        .on_layout(move |_: &Bounds<Points>| measure_surface())
        // agentui's `data-resizing:cursor-ew-resize data-resizing:select-none`:
        // while the reader drags the sidebar's edge, the resizing pointer
        // over the whole app and no text selected under it (nsh's nearest
        // cursor: `col-resize`).
        .style_with(move |s| {
            let s = if dragging.get() {
                s.cursor(Cursor::ColResize).select_none()
            } else {
                s
            };
            if !phone {
                return s;
            }
            let win_h = window().height.0;
            let (surf_top, surf_bottom) = surface.get().unwrap_or((0.0, win_h));
            let safe = safe_area();
            let sys_top = props
                .titlebar_insets
                .with(|i| i.and_then(|i| i.top))
                .unwrap_or(0.0) as f32;
            let sys_bottom = props
                .titlebar_insets
                .with(|i| i.and_then(|i| i.bottom))
                .unwrap_or(0.0) as f32;
            let kb = props.keyboard.get().unwrap_or_else(|| keyboard_height().0);
            let pad_top = (safe.top.0.max(sys_top) - surf_top).max(0.0);
            let pad_bottom =
                (kb.max(safe.bottom.0).max(sys_bottom) - (win_h - surf_bottom).max(0.0)).max(0.0);
            let s = if pad_top > 0.0 { s.pt(px(pad_top)) } else { s };
            if pad_bottom > 0.0 {
                s.pb(px(pad_bottom))
            } else {
                s
            }
        })
        .child(skip)
        .child(provider.child(body))
        // The skip link's face, over the page while the keyboard is on it.
        .child(skip_face)
}

#[derive(Debug, Clone, PartialEq, Props)]
struct SidebarEdgeHostProps {}

/// Read the same provider as the sidebar. Moving the edge must not remount
/// its responder in the middle of a drag.
#[component]
fn SidebarEdgeHost(_props: SidebarEdgeHostProps) -> impl IntoElement {
    let layout = use_agent_app_layout();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let width = use_sidebar_width();
    view()
        .absolute()
        .top_0()
        .bottom_0()
        .left(move || {
            let beside = sidebar.is_some_and(|c| c.open.get() && !c.is_mobile.get());
            let w = width.filter(|_| beside).map_or(0.0, |w| w.width.get());
            Length::from(px((layout.rail_width.get() + w) as f32))
        })
        .w(px(0.0))
        .child(dynamic(move || layout.edge.get().map(|place| (place.0)())))
}

/// The props of [`MainArea`].
#[derive(Debug, Clone, PartialEq, Props)]
struct MainAreaProps {
    /// Its landmark's name.
    #[prop(default)]
    label: Prop<SharedString>,
    /// The main area's content.
    children: Prop<Children>,
}

/// ui::sidebar's SidebarInset, carrying agentui's `<main>` landmark (a
/// component's builder takes no role): a component, so it reads the
/// provider's count of inset sidebars as SidebarInset does (its body runs
/// under the provider it is placed in).
#[component]
fn MainArea(props: MainAreaProps) -> impl IntoElement {
    let layout = use_agent_app_layout();
    let inset = crate::has::read("variant=inset");
    let card = move || {
        !matches!(idiom(), Idiom::Phone)
            && inset.is_some_and(|n| n.get() > 0)
            && !layout.split.get()
    };
    // The CoverPages opened in it take its corners, the inset card's
    // (`rounded-xl` beside an inset sidebar, not on a phone): read here, under
    // the provider, where the count is (`has::read` finds it from a body
    // placed under its owner, not from AgentApp's own).
    if let Some(cover) = use_context::<super::cover_page::CoverContainer>() {
        effect(move || {
            cover.radius.set(if card() {
                crate::theme::number::radius_xl()
            } else {
                0.0
            });
        });
    }
    view()
        .role(AccessibilityRole::Group)
        .label(move || props.label.get())
        .relative()
        .w_full()
        .flex_1()
        .style_with(move |s| {
            let s = s.text_color(crate::theme::color::foreground()).bg(
                if layout.split.get() && layout.cards.get() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    crate::theme::color::background()
                },
            );
            if layout.cards.get() && !layout.split.get() {
                s.shadow(crate::theme::shadow::FLOAT.layers())
            } else if card() {
                s.m_2()
                    .ml_0()
                    .rounded(px(crate::theme::number::radius_xl()))
                    .shadow_sm()
            } else {
                s
            }
        })
        .child(props.children)
}

/// agentui's `AgentAppHeaderLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppHeaderLabels {
    /// The sidebar's button.
    #[prop(default = AgentAppHeaderLabels::default().toggle_sidebar)]
    pub toggle_sidebar: SharedString,
    /// Where the reader is, the path's landmark.
    #[prop(default = AgentAppHeaderLabels::default().breadcrumb)]
    pub breadcrumb: SharedString,
}

impl Default for AgentAppHeaderLabels {
    fn default() -> Self {
        Self {
            toggle_sidebar: "Toggle Sidebar".into(),
            breadcrumb: "Breadcrumb".into(),
        }
    }
}

/// The props of [`AgentAppHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppHeaderProps {
    /// The project of what is open, if any.
    pub project: Prop<Option<AppProject>>,
    /// What is open: the page's heading.
    pub title: Prop<Option<SharedString>>,
    /// agentui's `title` as a node (a breadcrumb with links): the page's
    /// heading in place of `title`'s text, drawn by its renderer wherever
    /// the header is (the titlebar's row is AgentApp's tree).
    pub heading: Prop<Option<Renderer<ActionsPlace>>>,
    /// The project's name is a link to its page (agentui's `projectHref`
    /// or `onProjectSelect` given): `ProjectSelect` its press.
    #[prop(default)]
    pub project_link: Prop<bool>,
    /// The app's buttons, e.g. to open a side panel: drawn where the header
    /// is, the titlebar's row where there is one ([`ActionsPlace`]).
    pub actions: Prop<Option<Renderer<ActionsPlace>>>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<AgentAppHeaderLabels>,
}

/// The events of an [`AgentAppHeader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppHeaderEvent {
    /// The project's link was pressed (`onProjectSelect`).
    ProjectSelect,
}

/// agentui's `AgentAppHeader`: the main area's header, the sidebar's
/// button, then where the reader is ("app / Fix the slow deploy"), the
/// project's directory in its hint, then the app's actions. In the
/// titlebar where there is one; on a phone a finger's row.
#[component]
pub fn AgentAppHeader(
    props: AgentAppHeaderProps,
    cx: Scope<AgentAppHeaderEvent>,
) -> impl IntoElement {
    let layout = use_agent_app_layout();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    // The panel around the header: its trigger in the actions reads it, in
    // the titlebar too (AgentApp's tree, outside the panels; React's portal
    // keeps the header's contexts). An app's renderer captures its own.
    let panel = use_context::<PanelState>();
    let open = move || sidebar.is_some_and(|s| s.open.get());
    // The sidebar beside it names the project, and the rail has its button.
    let beside = move || {
        layout.rail_controls.get()
            && !layout.folded.get()
            && open()
            && !layout.rail_in_sidebar.get()
    };
    let toggle = move || {
        if let Some(s) = sidebar {
            (s.toggle_sidebar.get())()
        }
    };
    let has_heading = move || props.heading.with(Option::is_some);
    let has_title = move || props.title.with(Option::is_some) || has_heading();
    // The heading: the app's node, else the title's text.
    let title_part = move |key: &'static str, titlebar: bool, class: &'static str| {
        when(has_heading, move || {
            view()
                .role(AccessibilityRole::Header)
                .accessibility_level(1)
                .flex_row()
                .min_w_0()
                .items_center()
                .app_class(Some(SharedString::from(class)))
                .child(dynamic(move || {
                    props
                        .heading
                        .get()
                        .map(|r| r.render(key, ActionsPlace { titlebar }))
                }))
        })
        .otherwise(move || {
            // agentui's `<h1>`.
            text(move || props.title.get().unwrap_or_default())
                .role(AccessibilityRole::Header)
                .accessibility_level(1)
                .min_w_0()
                .app_class(Some(SharedString::from(class)))
        })
    };
    let has_project = move || props.project.with(Option::is_some);
    let project_part = move |linked: bool| -> AnyElement {
        let project = move || props.project.get().unwrap_or_default();
        if linked {
            crate::ui::breadcrumb::breadcrumb_link()
                .pressable(true)
                .on_press(move || cx.emit(AgentAppHeaderEvent::ProjectSelect))
                .tooltip(crate::ui::tooltip::tooltip().child(text(move || project().path)))
                .child(text(move || own_name(&project())))
                .into_element()
        } else {
            project_name().project(project).icon(false).into_element()
        }
    };
    if matches!(idiom(), Idiom::Phone) {
        // On a phone: the sidebar's button, what is open in the middle, its
        // project under it, and the app's actions; each a finger's size.
        return view()
            .test_id("agent-app-header")
            .h_12()
            .flex_shrink_0()
            .flex_row()
            .items_center()
            .gap_0p5()
            .px_1()
            .child(
                crate::ui::button::button()
                    .variant(GHOST)
                    .size(ButtonSize::IconLg)
                    .accessibility_label(move || Some(props.labels.get().toggle_sidebar))
                    .on_press(toggle)
                    .size_10()
                    .app_class(Some(SharedString::from("text-muted-foreground")))
                    .child(icon(IconName::Menu01)),
            )
            .child(
                view()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .child(when(has_title, move || {
                        title_part(
                            "heading",
                            false,
                            "max-w-full truncate text-(length:--text-md) leading-(--leading-md) font-semibold",
                        )
                    }))
                    .child(when(
                        move || has_project() && !beside() && has_title(),
                        move || {
                            view()
                                .app_class(Some(SharedString::from(
                                    "max-w-full text-xs text-subtle-foreground",
                                )))
                                .child(project_part(untracked(|| props.project_link.get())))
                        },
                    ))
                    .child(when(
                        move || has_project() && !has_title(),
                        move || {
                            view()
                                .app_class(Some(SharedString::from(
                                    "max-w-full text-(length:--text-md) leading-(--leading-md) font-semibold",
                                )))
                                .child(project_part(false))
                        },
                    )),
            )
            .child(
                view()
                    .test_id("agent-app-header-actions")
                    .min_w_10()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .justify_end()
                    .app_class(Some(SharedString::from("text-muted-foreground")))
                    .child(place_actions(props.actions, "actions", false, 0.0, panel)),
            )
            .into_element();
    }
    let header = move || {
        let coarse = !matches!(idiom(), Idiom::Desktop);
        view()
            .test_id("agent-app-header")
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap_2()
            .min_w_0()
            .style_with(move |s| {
                if layout.titlebar.get() {
                    s.h_full().flex_1()
                } else if coarse {
                    s.h(px(52.0))
                } else {
                    s.h_12()
                }
            })
            .child(
                view()
                    .flex_row()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .ps_3()
                    .style_with(move |s| if coarse { s.pe_1() } else { s.pe_3() })
                    // Folded, the sidebar's button is the rail's; the titlebar's, where there is one.
                    .child(when(
                        move || {
                            !layout.titlebar.get()
                                && !layout.pinned.get()
                                && (!layout.rail_controls.get() || layout.rail_in_sidebar.get())
                        },
                        move || {
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    crate::ui::sidebar::sidebar_trigger()
                                        .label(move || props.labels.get().toggle_sidebar)
                                        .app_class(Some(SharedString::from(
                                            "text-muted-foreground",
                                        ))),
                                )
                                .child(
                                    crate::ui::separator::separator()
                                        .test_id("agent-app-header-divider")
                                        .orientation(
                                            crate::ui::separator::SeparatorOrientation::Vertical,
                                        )
                                        .h_4()
                                        .self_center(),
                                )
                        },
                    ))
                    // None with nothing in it: no empty landmark.
                    .child(when(
                        move || (has_project() && !beside()) || has_title(),
                        move || {
                            crate::ui::breadcrumb::breadcrumb()
                                .accessibility_label(move || Some(props.labels.get().breadcrumb))
                                .min_w_0()
                                .flex_1()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .app_class(Some(SharedString::from(
                                            "text-(length:--text-2sm) leading-(--leading-2sm) text-muted-foreground",
                                        )))
                                        .child(when(
                                            move || has_project() && !beside(),
                                            move || {
                                                view().min_w_0().child(project_part(untracked(
                                                    || props.project_link.get() && has_title(),
                                                )))
                                            },
                                        ))
                                        .child(when(
                                            move || has_project() && !beside() && has_title(),
                                            || {
                                                text("/").accessible(false).app_class(Some(
                                                    SharedString::from("opacity-60"),
                                                ))
                                            },
                                        ))
                                        .child(when(has_title, move || {
                                            // The page's heading: a conversation has no other.
                                            let titlebar = layout.titlebar.get_untracked();
                                            title_part(
                                                if titlebar { "heading:titlebar" } else { "heading" },
                                                titlebar,
                                                "truncate font-medium text-foreground",
                                            )
                                        })),
                                )
                        },
                    ))
                    .child(when(
                        move || props.actions.with(Option::is_some),
                        move || {
                            view()
                                .test_id("agent-app-header-actions")
                                .flex_row()
                                .flex_shrink_0()
                                .items_center()
                                .style_with(move |s| if coarse { s } else { s.gap_1() })
                                .app_class(Some(SharedString::from(
                                    "ms-auto text-muted-foreground",
                                )))
                                .child(place_actions(
                                    props.actions,
                                    "actions",
                                    layout.titlebar.get_untracked(),
                                    if coarse { 0.0 } else { 4.0 },
                                    panel,
                                ))
                        },
                    )),
            )
            .into_element()
    };
    // In the titlebar, where there is one: none in the main area.
    effect(move || {
        if layout.titlebar.get() {
            layout.titlebar_header.set(Some(Place(Rc::new(header))));
            cleanup(move || {
                let _ = layout.titlebar_header.try_set(None);
            });
        }
    });
    when(move || !layout.titlebar.get(), header).into_element()
}

/// The props of [`AgentAppColumn`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppColumnProps {
    /// What is in it.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppColumn`: the conversation's column on the grid,
/// 784pt at most (12 columns of 48, 16 apart, 16 each side), centred.
#[component]
pub fn AgentAppColumn(props: AgentAppColumnProps) -> impl IntoElement {
    let column = use_context::<super::conversation_details::DetailsColumn>();
    cleanup(move || {
        if let Some(column) = column {
            column.0.try_set(None);
        }
    });
    view()
        .on_layout(move |bounds: &Bounds<Points>| {
            if let Some(column) = column {
                column.0.set(Some(bounds.size.width.0));
            }
        })
        .w_full()
        .max_w(px(784.0))
        .self_center()
        .px_4()
        .child(props.children)
}

/// The props of [`AgentAppDock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppDockProps {
    /// No fade over it (AgentAppStart's: nothing scrolls under it).
    #[prop(default)]
    pub plain: Prop<bool>,
    /// What is in it: the composer.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppDock`: the composer's place at the main area's
/// foot, 24pt from the bottom, the messages fading out above it; on a
/// phone nearer the edges and clear of the home indicator; on a foldable
/// half open as a laptop (tabletop), the bottom screen, the composer 12pt
/// under the hinge.
#[component]
pub fn AgentAppDock(props: AgentAppDockProps) -> impl IntoElement {
    let phone = matches!(idiom(), Idiom::Phone);
    let layout = use_agent_app_layout();
    let dock = element_ref();
    let foot = signal(None::<f64>);
    let sys_bottom = move || {
        layout
            .titlebar_insets
            .with(|i| i.and_then(|i| i.bottom))
            .unwrap_or(0.0) as f32
    };
    let measure = move || {
        if untracked(|| layout.tabletop.get().is_none() && sys_bottom() <= 0.0) {
            return;
        }
        spawn(async move {
            if let Some(m) = dock.measure().await {
                let bottom = f64::from((m.page.y.0 + m.frame.size.height.0).round());
                if foot.get_untracked() != Some(bottom) {
                    foot.set(Some(bottom));
                }
            }
        });
    };
    let bottom_screen = computed(move || {
        let t = layout.tabletop.get()?;
        let bottom = foot.get()?;
        (bottom > t.start).then_some((bottom - t.hinge, t.start - t.hinge))
    });
    view()
        .test_id("agent-app-dock")
        .element_ref(&dock)
        .on_layout(move |_: &Bounds<Points>| measure())
        .relative()
        .flex_shrink_0()
        .style_with(move |s| {
            let s = if phone {
                // AgentApp already clears the home indicator and keyboard on a phone.
                s.pb_2()
            } else {
                let sb = sys_bottom();
                if sb > 0.0 {
                    let win_h = window().height.0;
                    let dock_bottom = foot.get().map_or(win_h, |b| b as f32);
                    let pad = 24.0_f32.max(sb - (win_h - dock_bottom).max(0.0));
                    s.pb(px(pad))
                } else {
                    s.pb_6()
                }
            };
            match bottom_screen.get() {
                Some((min_h, pad_top)) => s.min_h(px(min_h as f32)).pt(px(pad_top as f32)),
                None if phone => s.pt_2(),
                None => s,
            }
        })
        .child(when(
            move || !props.plain.get(),
            || {
                view()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h_12()
                    .accessible(false)
                    .pointer_events(PointerEvents::None)
                    .app_class(Some(SharedString::from(
                        "bottom-full bg-linear-to-b from-transparent to-background",
                    )))
            },
        ))
        .child(
            view()
                .w_full()
                .max_w(px(784.0))
                .self_center()
                .style_with(move |s| {
                    let s = if phone { s.px_2() } else { s.px_4() };
                    if bottom_screen.get().is_some() {
                        s.pt_3()
                    } else {
                        s
                    }
                })
                .child(props.children),
        )
}

/// The props of [`AgentAppStart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppStartProps {
    /// "What should we work on?"
    pub title: Prop<SharedString>,
    /// Under the heading, centred and muted.
    pub description: Prop<Option<SharedString>>,
    /// The composer, and what the app puts over it.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppStart`: a new conversation's page, its composer
/// already where the conversation's will be (an AgentAppDock), over it,
/// centred in the room left, what to ask.
#[component]
pub fn AgentAppStart(props: AgentAppStartProps) -> impl IntoElement {
    let phone = matches!(idiom(), Idiom::Phone);
    view()
        .test_id("agent-app-start")
        .flex_1()
        .min_h_0()
        .child(
            scroll().test_id("agent-app-start-room").flex_1().min_h_0().py_6().child(
                view()
                    .test_id("agent-app-start-heading")
                    .w_full()
                    .max_w(px(784.0))
                    .self_center()
                    .app_class(Some(SharedString::from("my-auto")))
                    .style_with(move |s| if phone { s.px_2() } else { s.px_4() })
                    .gap_2()
                    .child(
                        text(move || props.title.get())
                            .role(AccessibilityRole::Header)
                            .text_center()
                            .app_class(Some(SharedString::from(
                                "text-(length:--text-display) leading-(--leading-display) font-medium",
                            ))),
                    )
                    .child(when(
                        move || props.description.with(Option::is_some),
                        move || {
                            text(move || props.description.get().unwrap_or_default())
                                .text_center()
                                .app_class(Some(SharedString::from(
                                    "text-sm text-muted-foreground",
                                )))
                        },
                    )),
            ),
        )
        .child(
            agent_app_dock()
                .plain(true)
                .child(view().gap_6().child(props.children)),
        )
}

/// Where an open panel is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelPlace {
    /// Beside the main area.
    Beside,
    /// A sheet over it from the end.
    Sheet,
    /// A phone's sheet from the bottom.
    Drawer,
}

/// agentui's `PanelState`: what an AgentAppPanels gives its triggers and bar.
#[derive(Clone, Copy)]
pub struct PanelState {
    /// Open.
    pub open: Memo<bool>,
    /// Asks to open or close it.
    pub set_open: Stored<Rc<dyn Fn(bool)>>,
    /// Its title.
    pub title: Memo<SharedString>,
    /// The close button's name.
    pub close: Memo<SharedString>,
    /// It takes the whole area.
    pub expanded: Signal<bool>,
    /// Its expand button's names.
    pub expand: Memo<SharedString>,
    /// Its collapse button's name.
    pub collapse: Memo<SharedString>,
    /// Where it is.
    pub place: Memo<PanelPlace>,
    /// The panel's element, wherever it is (agentui's `id`, which its
    /// trigger's `aria-controls` names).
    pub element: ElementRef,
    /// Its trigger (agentui's `setOpener`): where the focus goes back as
    /// the panel beside closes with the focus in it.
    pub trigger: ElementRef,
    /// Its bar is in the titlebar's row or a host's system row (agentui's
    /// `bar`): the header's trigger gives way to the bar's, and
    /// `AgentAppPanelTabBar` places a content's own bar there.
    pub bar: Memo<bool>,
    /// Specifically in the window's titlebar (not a system row).
    pub bar_in_titlebar: Memo<bool>,
    /// Specifically in an expanded sheet's or drawer's system row.
    pub system_row: Memo<bool>,
    /// A content's own bar (e.g. a Browser's tab bar) placed in the titlebar
    /// or system row when `bar` is active (`useAgentAppPanelBar`).
    pub custom_bar: Signal<Option<Place>>,
}

/// agentui's `AgentAppPanelsLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentAppPanelsLabels {
    /// The close button.
    #[prop(default = AgentAppPanelsLabels::default().close)]
    pub close: SharedString,
    /// Its edge, which the reader drags (by default its title).
    #[prop(skip_none)]
    pub resize: Option<SharedString>,
    /// AgentAppPanelExpand's, as it takes the whole area.
    #[prop(default = AgentAppPanelsLabels::default().expand)]
    pub expand: SharedString,
    /// AgentAppPanelExpand's, back.
    #[prop(default = AgentAppPanelsLabels::default().collapse)]
    pub collapse: SharedString,
}

impl Default for AgentAppPanelsLabels {
    fn default() -> Self {
        Self {
            close: "Close".into(),
            resize: None,
            expand: "Expand".into(),
            collapse: "Collapse".into(),
        }
    }
}

/// The props of [`AgentAppPanels`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppPanelsProps {
    /// The panel's content, drawn by its renderer where the panel is:
    /// beside, in a sheet, in a phone's drawer ([`PanelAt`]). agentui's is
    /// an element; a TSX app's slot placed in the sheet or the drawer
    /// (other components) would not be placed (nsh), a renderer's content is.
    pub panel: Prop<Option<Renderer<PanelAt>>>,
    /// The panel's name: "Files".
    pub title: Prop<SharedString>,
    /// In a sheet, under its bar, what it is about.
    pub description: Prop<Option<SharedString>>,
    /// The app's buttons in the panel's bar, before its close button: drawn
    /// where the bar is, the titlebar's row where it is up ([`ActionsPlace`]).
    pub actions: Prop<Option<Renderer<ActionsPlace>>>,
    /// Open (the app's).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Its width as it opens, in points (else `defaultShare`).
    pub default_size: Prop<Option<f64>>,
    /// Its width as it opens, a share of the area (default 40).
    #[prop(default = 40.0)]
    pub default_share: Prop<f64>,
    /// Its narrowest, in points (default 280).
    #[prop(default = 280.0)]
    pub min_size: Prop<f64>,
    /// Its bar: its title, `actions` and a close button (default true).
    #[prop(default = true)]
    pub bar: Prop<bool>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<AgentAppPanelsLabels>,
    /// The main area: its header and what is open.
    pub children: Prop<Children>,
}

/// The events of an [`AgentAppPanels`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppPanelsEvent {
    /// It asks to open or close (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// Its width as the reader changes it, in points (`onSizeChange`).
    #[args(size)]
    SizeChange(f64),
}

/// agentui's `PanelBar`: the panel's bar, as tall as the main area's
/// header, its title, the app's buttons and a close button.
fn panel_bar(
    title: Memo<SharedString>,
    phone: bool,
    actions: Prop<Option<Renderer<ActionsPlace>>>,
    key: &'static str,
) -> AnyElement {
    let coarse = !matches!(idiom(), Idiom::Desktop);
    view()
        .test_id("agent-app-panel-bar")
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .ps_4()
        .style_with(move |s| {
            if phone {
                s.h_12().pe_2()
            } else if coarse {
                s.h(px(52.0)).pe_1()
            } else {
                s.h_12().pe_2()
            }
        })
        .child(
            text(move || title.get())
                .role(AccessibilityRole::Header)
                .label(move || title.get())
                .flex_1()
                .min_w_0()
                .app_class(Some(SharedString::from("truncate text-sm font-medium"))),
        )
        .child(place_actions(actions, key, false, 4.0, None))
        .child(agent_app_panel_close())
        .into_element()
}

/// agentui's `PanelBar` in the titlebar's row (`titlebar`): as tall as the
/// row, its end the header's (12pt in); its close button the header's
/// trigger in its place (agentui's AgentAppPanelClose with a bar): the
/// panel's icon and name, expanded, naming the panel.
fn titlebar_panel_bar(
    panel: PanelState,
    actions: Prop<Option<Renderer<ActionsPlace>>>,
    bar: ElementRef,
) -> AnyElement {
    view()
        .test_id("agent-app-panel-bar")
        .element_ref(&bar)
        .flex_row()
        .flex_1()
        .h_full()
        .items_center()
        .gap_1()
        .ps_4()
        .pe_3()
        .child(
            text(move || panel.title.get())
                .role(AccessibilityRole::Header)
                .flex_1()
                .min_w_0()
                .app_class(Some(SharedString::from("truncate text-sm font-medium"))),
        )
        .child(place_actions(
            actions,
            "actions:titlebar",
            true,
            4.0,
            Some(panel),
        ))
        .child(
            crate::ui::button::button()
                .variant(GHOST)
                .size(ButtonSize::IconSm)
                .element_ref(&panel.trigger)
                .accessibility_label(move || Some(panel.title.get()))
                .expanded(Some(true))
                .accessibility_controls(Some(panel.element))
                .tooltip(crate::ui::tooltip::tooltip().child(text(move || panel.title.get())))
                .on_press(move || (panel.set_open.get())(false))
                .child(icon(IconName::SidebarRight)),
        )
        .into_element()
}

/// agentui's `AgentAppPanels`: the main area beside a panel of the app's
/// (a conversation's files): on its end, as wide as the reader drags it;
/// where the main area would be narrower than `minMainWidth` beside it, a
/// sheet over the page from the end; on a phone a sheet from the bottom.
#[component]
pub fn AgentAppPanels(
    props: AgentAppPanelsProps,
    cx: Scope<AgentAppPanelsEvent>,
) -> impl IntoElement {
    let layout = use_agent_app_layout();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let min = move || PanelWidth::Points(props.min_size.get());
    let place = computed(move || {
        if layout.phone.get() {
            PanelPlace::Drawer
        } else if layout.fits_beside(min()) {
            PanelPlace::Beside
        } else {
            PanelPlace::Sheet
        }
    });
    // agentui's `waiting`: a dialog opened from the panel's content, open as
    // the window narrows and the panel becomes a sheet or a drawer: that
    // waits for it to close (over it, it would make it inert and hide it).
    let modals = use_context::<crate::popup::OpenModals>();
    let covering = computed(move || props.open.get() && place.get() != PanelPlace::Beside);
    let waiting = signal(false);
    {
        let was = stored(untracked(|| covering.get()));
        effect(move || {
            let now = covering.get();
            if was.replace(now) != now {
                waiting.set(now && untracked(|| modals.is_some_and(|m| m.any())));
            }
        });
        effect(move || {
            if waiting.get() && !modals.is_some_and(|m| m.any()) {
                waiting.set(false);
            }
        });
    }
    // The sidebar folds first, for an open panel.
    effect(move || {
        let need = PanelNeed {
            open: props.open.get(),
            min_width: min(),
        };
        untracked(|| layout.set_panel(Some(need)));
    });
    cleanup(move || {
        let _ = layout.panel.try_set(None);
    });
    // Beside the main area, the panel takes the sidebar's room: the sidebar
    // closes as it opens and opens again as it closes, unless the reader
    // opened or closed it in between.
    let beside_open = computed(move || props.open.get() && place.get() == PanelPlace::Beside);
    let fold_beside = computed(move || beside_open.get() && !layout.book.get());
    if let Some(s) = sidebar {
        let closed_for = stored(false);
        let was = stored(None::<bool>);
        effect(move || {
            let now = fold_beside.get();
            let before = was.replace(Some(now));
            if !layout.fold_for_panel.get() || before == Some(now) {
                return;
            }
            untracked(|| {
                let open = s.open.get();
                if now && open {
                    closed_for.replace(true);
                    (s.set_open.get())(false);
                } else if !now && closed_for.replace(false) && !open {
                    (s.set_open.get())(true);
                }
            });
        });
        // The reader opened it again beside the panel: theirs from now on.
        effect(move || {
            if fold_beside.get() && s.open.get() {
                closed_for.replace(false);
            }
        });
    }
    let expanded = signal(false);
    effect(move || {
        if !props.open.get() {
            untracked(|| {
                if expanded.get() {
                    expanded.set(false)
                }
            });
        }
    });
    let over = computed(move || {
        expanded.get()
            && props.open.get()
            && place.get() == PanelPlace::Beside
            && !layout.book.get()
    });
    let trigger = element_ref();
    // agentui's `returnFrom`: beside, the panel goes as it closes, and the
    // focus in it (its close button's) would fall to the page: back to its
    // trigger. A sheet and a drawer give it back themselves.
    let aside = element_ref();
    let focus_in = stored(false);
    aside.on_focus_in(move || {
        focus_in.replace(true);
    });
    aside.on_focus_out(move || {
        focus_in.replace(false);
    });
    // Its bar in the titlebar's row (AgentApp's tree, outside the panel):
    // the focus there goes with the bar as the panel closes.
    let bar = element_ref();
    let focus_in_bar = stored(false);
    bar.on_focus_in(move || {
        focus_in_bar.replace(true);
    });
    bar.on_focus_out(move || {
        focus_in_bar.replace(false);
    });
    // agentui's panel motion: beside, opened or closed (not dragged), the
    // panel widens from nothing or narrows to it as the main area gives way,
    // and expanded the main area narrows to nothing or widens back, as
    // `motion-size`; none where motion is reduced or as a book. As agentui's
    // `handle.resize(size)`/`collapse()` after a frame at its start, the
    // panel is held at nothing (`moving`: its narrowest nothing) and its size
    // changes under nsh's native layout animation of the commit
    // (crate::shell::motion); closing, it stays (its content too) until the
    // motion is over.
    #[derive(Clone, Copy, PartialEq)]
    enum Motion {
        /// At rest: the panel at its size, or hidden.
        Still,
        /// Closing: going to nothing, still shown.
        To,
    }
    let moving = signal(Motion::Still);
    let close_timer: Stored<Option<Spawned<()>>> = stored(None);
    // Shown: set with the motion, so the panel's content (the app's, placed
    // once) is never taken out and put back between the two.
    let present = signal(untracked(|| beside_open.get()));
    {
        let was = stored(untracked(|| beside_open.get()));
        effect(move || {
            let now = beside_open.get();
            if was.replace(now) == now {
                return;
            }
            if !now && focus_in.replace(false) {
                // agentui's `returnFrom`: its trigger, or the main area where
                // no trigger is on the page.
                if trigger.node().is_some() {
                    trigger.focus();
                } else {
                    (layout.focus_main.get())();
                }
            } else if !now && focus_in_bar.replace(false) {
                // Its bar was in the titlebar, the focus there gone with it:
                // the header's trigger, on the page again once the bar has
                // gone (agentui's `barWas`).
                after_answer(move || {
                    if trigger.node().is_some() {
                        trigger.focus();
                    }
                });
            }
            untracked(|| {
                if let Some(t) = close_timer.replace(None) {
                    t.cancel();
                }
                if reduce_motion() || layout.book.get() {
                    moving.set(Motion::Still);
                    present.set(now);
                    return;
                }
                if now {
                    // Open straight to the panel's width on this commit under
                    // nsh's layout animation so the restored panel and its tabs
                    // are immediately laid out and never wait on an async rAF
                    // from a 0pt frame.
                    crate::shell::motion::animate_size();
                    moving.set(Motion::Still);
                    present.set(true);
                } else {
                    crate::shell::motion::animate_size();
                    moving.set(Motion::To);
                    let timer = set_timeout(
                        std::time::Duration::from_millis(crate::theme::motion::SIZE as u64),
                        move || {
                            if untracked(|| moving.try_get()) == Some(Motion::To) {
                                let _ = moving.try_set(Motion::Still);
                                let _ = present.try_set(false);
                            }
                        },
                    );
                    close_timer.replace(Some(timer));
                }
            });
        });
        cleanup(move || {
            if let Some(Some(t)) = close_timer.try_with(Option::take) {
                t.cancel();
            }
        });
        let was_over = stored(untracked(|| over.get()));
        effect(move || {
            let now = over.get();
            if was_over.replace(now) != now && untracked(|| !layout.book.get()) {
                crate::shell::motion::animate_size();
            }
        });
    }
    let title = computed(move || props.title.get());
    let element = element_ref();
    // Expanded over the whole window where a host's shell has a system row
    // (`titlebarInsets.top` set, agentui's `--agent-app-titlebar-top`): its bar
    // in that row, its end clear of the system's status items (`end`).
    let system_row = computed(move || {
        expanded.get()
            && props.open.get()
            && place.get() != PanelPlace::Beside
            && layout
                .titlebar_insets
                .with(|i| i.and_then(|i| i.top).is_some())
    });
    // Under a titlebar, beside the main area: its bar in the titlebar's row
    // over it (agentui's `titlebarPanelSlot`), as wide as the panel with the
    // lines either side.
    let bar_in_titlebar =
        computed(move || layout.titlebar.get() && beside_open.get() && !layout.book.get());
    let bar_up = computed(move || bar_in_titlebar.get() || system_row.get());
    let custom_bar = signal(None::<Place>);
    let state = PanelState {
        open: computed(move || props.open.get()),
        set_open: stored(
            Rc::new(move |o: bool| cx.emit(AgentAppPanelsEvent::OpenChange(o))) as Rc<dyn Fn(bool)>,
        ),
        title,
        close: computed(move || props.labels.get().close),
        expanded,
        expand: computed(move || props.labels.get().expand),
        collapse: computed(move || props.labels.get().collapse),
        place,
        element,
        trigger,
        bar: bar_up,
        bar_in_titlebar,
        system_row,
        custom_bar,
    };
    provide_context(state);
    effect(move || {
        let up = bar_in_titlebar.get();
        let built_in = props.bar.get();
        untracked(|| {
            layout.titlebar_panel.set(up.then(|| {
                if built_in {
                    Place(Rc::new(move || {
                        titlebar_panel_bar(state, props.actions, bar)
                    }))
                } else {
                    Place(Rc::new(move || {
                        view()
                            .test_id("agent-app-titlebar-custom-panel")
                            .element_ref(&bar)
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex_row()
                            .items_stretch()
                            .child(
                                panel_scope()
                                    .panel(PanelGiven(state))
                                    .fill(true)
                                    .child(dynamic(move || {
                                        state.custom_bar.get().map(|p| (p.0)())
                                    })),
                            )
                            .into_element()
                    }))
                }
            }));
        });
    });
    effect(move || {
        let covered = bar_in_titlebar.get() && over.get();
        untracked(|| layout.titlebar_covered.set(covered));
    });
    cleanup(move || {
        let _ = layout.titlebar_panel.try_set(None);
        let _ = layout.titlebar_covered.try_set(false);
    });
    // As a book: the panel the second screen, the main area the first, clear
    // of the hinge between them.
    let book_split = computed(move || {
        if !beside_open.get() {
            return None;
        }
        let seg = layout.book_segments.get()?;
        let win_w = f64::from(window().width.0.round());
        Some((
            (win_w - seg.start).max(0.0),
            (seg.start - seg.hinge).max(0.0),
        ))
    });
    let book_cards = computed(move || book_split.get().is_some() && layout.cards.get());
    // As wide as it opens, as far as the main area keeps its narrowest beside it.
    let size = computed(move || {
        let sidebar_w = if !layout.fold_for_panel.get()
            && sidebar.is_some_and(|s| s.open.get() && !s.is_mobile.get())
        {
            use_sidebar_width().map_or(0.0, |w| w.width.get())
        } else {
            0.0
        };
        let narrowest = min().pixels(layout.panel_room(0.0));
        let room = if layout.panel_room(sidebar_w) > narrowest {
            layout.panel_room(sidebar_w)
        } else {
            layout.panel_room(0.0)
        };
        let first = props.default_size.get().map_or(
            PanelWidth::Share(props.default_share.get()),
            PanelWidth::Points,
        );
        if room.is_infinite() {
            return first.pixels(1000.0);
        }
        let area = room + layout.min_main_width.get();
        min().pixels(area).max(first.pixels(area).min(room)).round()
    });
    // Its width as it opened: a new one each opening, the reader's kept between.
    let opened_at = signal(None::<f64>);
    effect(move || {
        if beside_open.get() {
            untracked(|| {
                if opened_at.get().is_none() {
                    opened_at.set(Some(size.get()));
                }
            });
        } else {
            untracked(|| opened_at.set(None));
        }
    });
    let resize_label = move || {
        Some(
            props
                .labels
                .get()
                .resize
                .unwrap_or_else(|| props.title.get()),
        )
    };
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum PanelHost {
        Docked,
        Sheet,
        Drawer,
    }
    let desired_host = move || {
        if props.open.get() && !waiting.get() {
            match place.get() {
                PanelPlace::Beside => PanelHost::Docked,
                PanelPlace::Sheet => PanelHost::Sheet,
                PanelPlace::Drawer => PanelHost::Drawer,
            }
        } else {
            PanelHost::Docked
        }
    };
    let host = signal(Some(untracked(desired_host)));
    let move_gen = stored(0u64);
    let move_timer: Stored<Option<Spawned<()>>> = stored(None);
    let schedule_host = move |next: PanelHost, delay_ms: u64| {
        if untracked(|| host.get()) == Some(next) {
            return;
        }
        let id = move_gen.get().wrapping_add(1);
        move_gen.replace(id);
        if let Some(t) = move_timer.replace(None) {
            t.cancel();
        }
        if delay_ms == 0 {
            host.set(None);
            let t = set_timeout(std::time::Duration::from_millis(16), move || {
                if move_gen.try_with(|g| *g) == Some(id) {
                    host.try_set(Some(next));
                }
            });
            move_timer.replace(Some(t));
        } else {
            let t = set_timeout(std::time::Duration::from_millis(delay_ms), move || {
                if move_gen.try_with(|g| *g) == Some(id) {
                    host.try_set(None);
                    let t2 = set_timeout(std::time::Duration::from_millis(16), move || {
                        if move_gen.try_with(|g| *g) == Some(id) {
                            host.try_set(Some(next));
                        }
                    });
                    move_timer.replace(Some(t2));
                }
            });
            move_timer.replace(Some(t));
        }
    };
    effect(move || {
        let next = desired_host();
        let cur = untracked(|| host.get());
        if cur == Some(next) {
            return;
        }
        // When closing a sheet/drawer while still compact, let its exit finish
        // before handing the single panel consumer back to the docked pane.
        let closing_overlay = next == PanelHost::Docked
            && !untracked(|| props.open.get())
            && matches!(cur, Some(PanelHost::Sheet | PanelHost::Drawer));
        let delay = if closing_overlay {
            if reduce_motion() { 16 } else { 260 }
        } else {
            0
        };
        schedule_host(next, delay);
    });
    cleanup(move || {
        if let Some(t) = move_timer.try_with(|t| t.is_some())
            && t
            && let Some(t) = move_timer.replace(None)
        {
            t.cancel();
        }
    });
    let has_panel = computed(move || props.panel.with(Option::is_some));
    let content = move |key: &'static str, owner_host: PanelHost| {
        view()
            .test_id("agent-app-panel-content")
            .element_ref(&element)
            .flex_1()
            .min_h_0()
            .child(when(
                move || has_panel.get() && host.get() == Some(owner_host),
                move || {
                    props
                        .panel
                        .get_untracked()
                        .map(|render| render.render(key, PanelAt {}).flex_1().min_h_0())
                },
            ))
    };
    let panel_row = move |key: &'static str| {
        let row_h = move || {
            let h = layout
                .titlebar_insets
                .with(|i| i.and_then(|i| i.height))
                .unwrap_or(48.0);
            let top = layout
                .titlebar_insets
                .with(|i| i.and_then(|i| i.top))
                .unwrap_or(0.0);
            (h - top).max(0.0) as f32
        };
        let row_end = move || {
            layout
                .titlebar_insets
                .with(|i| i.and_then(|i| i.end))
                .unwrap_or(0.0) as f32
        };
        let _ = key;
        view()
            .test_id("agent-app-panel-row")
            .flex_row()
            .flex_shrink_0()
            .items_stretch()
            .h(move || px(row_h()))
            .pe(move || px(row_end()))
            .child(
                when(props.bar, move || {
                    titlebar_panel_bar(state, props.actions, bar)
                })
                .otherwise(move || {
                    panel_scope()
                        .panel(PanelGiven(state))
                        .fill(true)
                        .child(dynamic(move || state.custom_bar.get().map(|p| (p.0)())))
                }),
            )
    };
    let beside = nsh_base::resizable_panel_group()
        .axis(nsh_core::geometry::Axis::Horizontal)
        .flex_1()
        .min_h_0()
        .disabled(move || over.get() || !beside_open.get() || book_split.get().is_some())
        .handle_class(move || {
            Some(SharedString::from(if over.get() || book_cards.get() {
                "opacity-0"
            } else {
                "bg-border"
            }))
        })
        .handle_accessibility_label(resize_label)
        .on_resize(move |sizes: &Vec<Points>| {
            // While it moves of itself, or at a book hinge, its sizes are not the reader's.
            if let Some(last) = sizes.last()
                && beside_open.get_untracked()
                && book_split.get_untracked().is_none()
                && moving.get_untracked() == Motion::Still
                && sizes.len() > 1
            {
                let w = f64::from(last.0.round());
                opened_at.set(Some(w));
                cx.emit(AgentAppPanelsEvent::SizeChange(w));
            }
        })
        .child(
            nsh_base::resizable_panel()
                .min_size(move || {
                    if book_split.get().is_some() {
                        px(0.0)
                    } else {
                        px(320.0)
                    }
                })
                .visible(move || !over.get())
                .style_with(move |s| {
                    if let Some((_, hinge)) = book_split.get()
                        && book_cards.get()
                    {
                        let s = s.py_2().pe(px((hinge + shape::CARD_INSET) as f32));
                        if layout.rail_in_sidebar.get() {
                            s.ps_2()
                        } else {
                            s
                        }
                    } else {
                        s
                    }
                })
                .child(
                    view()
                        .test_id("agent-app-main-panel")
                        .h_full()
                        .min_w_0()
                        .style_with(move |s| {
                            if book_cards.get() {
                                s.overflow_hidden()
                                    .rounded(px(crate::theme::number::radius_xl()))
                                    .bg(crate::theme::color::background())
                                    .shadow(crate::theme::shadow::FLOAT.layers())
                            } else if let Some((_, hinge)) = book_split.get() {
                                s.pe(px((hinge - 1.0).max(0.0) as f32))
                            } else {
                                s
                            }
                        })
                        .child(props.children),
                ),
        )
        .child(
            nsh_base::resizable_panel()
                .visible(present)
                .fixed(move || !over.get())
                .size(move || {
                    if let Some((panel_w, _)) = book_split.get() {
                        Some(px(panel_w as f32))
                    } else if moving.get() == Motion::Still {
                        opened_at.get().map(|w| px(w as f32))
                    } else {
                        Some(px(0.0))
                    }
                })
                .min_size(move || {
                    if let Some((panel_w, _)) = book_split.get() {
                        px(panel_w as f32)
                    } else if moving.get() == Motion::Still {
                        px(props.min_size.get() as f32)
                    } else {
                        px(0.0)
                    }
                })
                .max_size(move || book_split.get().map(|(panel_w, _)| px(panel_w as f32)))
                .style_with(move |s| if book_cards.get() { s.p_2() } else { s })
                .child(
                    view()
                        .test_id("agent-app-panel")
                        .element_ref(&aside)
                        .role(AccessibilityRole::None)
                        // Keep the dock mounted for the closing animation, but
                        // retire its name and controls as the trigger closes.
                        .accessibility_elements_hidden(move || !beside_open.get())
                        .optional_label(move || beside_open.get().then(|| props.title.get()))
                        .h_full()
                        .min_w_0()
                        .style_with(move |s| {
                            if book_cards.get() {
                                s.overflow_hidden()
                                    .rounded(px(crate::theme::number::radius_xl()))
                                    .bg(crate::theme::color::background())
                                    .shadow(crate::theme::shadow::FLOAT.layers())
                            } else {
                                s.border_l_1()
                                    .border_color(crate::theme::color::border())
                                    .bg(crate::theme::color::background())
                            }
                        })
                        .on_layout(move |b: &Bounds<Points>| {
                            let w = b.size.width.0 + 2.0;
                            if layout.titlebar_panel_width.get_untracked() != w {
                                layout.titlebar_panel_width.set(w);
                            }
                        })
                        .child(when(
                            move || present.get() && props.bar.get() && !bar_in_titlebar.get(),
                            move || panel_bar(title, false, props.actions, "actions:beside"),
                        ))
                        .child(content("panel", PanelHost::Docked)),
                ),
        );
    let sheet = move || {
        crate::ui::sheet::sheet()
        .open(move || Some(props.open.get() && place.get() == PanelPlace::Sheet && !waiting.get()))
        .side(SheetSide::Right)
        .show_close_button(false)
        .test_id("agent-app-panel-sheet")
        .class(move || {
            if expanded.get() {
                let top_pad = if system_row.get() {
                    layout
                        .titlebar_insets
                        .with(|i| i.and_then(|i| i.top))
                        .unwrap_or(0.0) as f32
                } else {
                    safe_area().top.0
                };
                Some(SharedString::from(format!(
                    "gap-0 overflow-hidden border-0 bg-background inset-0 h-auto w-full max-w-none rounded-none pt-[{top_pad}px]"
                )))
            } else {
                let top = if layout.titlebar.get() {
                    layout
                        .titlebar_insets
                        .with(|i| i.and_then(|i| i.height))
                        .unwrap_or(40.0) as f32
                        + 8.0
                } else {
                    safe_area().top.0 + 8.0
                };
                Some(SharedString::from(format!(
                    "gap-0 overflow-hidden border-0 bg-background rounded-xl top-[{top}px] right-2 bottom-2 h-auto w-112 max-w-112"
                )))
            }
        })
        .on_open_change(move |o: &bool| {
            if !*o {
                cx.emit(AgentAppPanelsEvent::OpenChange(false))
            }
        })
        // Named by its title, as the drawer.
        .child(popup_name().text(move || title.get()))
        .child(when(system_row, move || panel_row("actions:sheet:row")))
        .child(when(
            move || !system_row.get() && props.bar.get(),
            move || panel_bar(title, false, props.actions, "actions:sheet"),
        ))
        .child(content("panel:sheet", PanelHost::Sheet))
    };
    let drawer = move || {
        crate::ui::drawer::drawer()
            .open(move || {
                Some(props.open.get() && place.get() == PanelPlace::Drawer && !waiting.get())
            })
            .show_swipe_handle(move || !expanded.get())
            .test_id("agent-app-panel-drawer")
            // agentui's `--drawer-height`: nearly the screen's height (the
            // page shows 48pt above it), the whole of it expanded.
            .class(move || {
                let screen = window().height.0;
                let h = if expanded.get() {
                    screen
                } else {
                    screen - 48.0
                };
                let extra = if expanded.get() {
                    let top_pad = if system_row.get() {
                        layout
                            .titlebar_insets
                            .with(|i| i.and_then(|i| i.top))
                            .unwrap_or(0.0) as f32
                    } else {
                        safe_area().top.0
                    };
                    format!(" rounded-t-none border-t-0 pt-[{top_pad}px]")
                } else {
                    String::new()
                };
                // On the main area's colour, as beside.
                Some(SharedString::from(format!(
                    "bg-background text-foreground h-[{h}px] max-h-[{h}px]{extra}"
                )))
            })
            .on_open_change(move |o: &bool| {
                if !*o {
                    cx.emit(AgentAppPanelsEvent::OpenChange(false))
                }
            })
            .child({
                view()
                    // Named by its title (agentui's `aria-labelledby` its
                    // bar's title, or `aria-label`).
                    .child(popup_name().text(move || title.get()))
                    .flex_1()
                    .min_h_0()
                    .child(when(system_row, move || panel_row("actions:drawer:row")))
                    .child(when(
                        move || !system_row.get() && props.bar.get(),
                        move || panel_bar(title, true, props.actions, "actions:drawer"),
                    ))
                    .child(content("panel:drawer", PanelHost::Drawer))
            })
    };
    view()
        .flex_1()
        .min_h_0()
        .flex_row()
        .child(beside)
        .child(when(move || !layout.phone.get(), sheet))
        .child(when(layout.phone, drawer))
}

/// The props of [`PopupName`].
#[derive(Debug, Clone, PartialEq, Props)]
struct PopupNameProps {
    /// The name.
    text: Prop<SharedString>,
}

/// Names the popup it is placed in (its body runs there): nothing drawn.
#[component]
fn PopupName(props: PopupNameProps) -> impl IntoElement {
    crate::popup::naming(crate::popup::Naming::Title, move || Some(props.text.get()));
    view().absolute()
}

/// agentui's `useAgentAppPanelBar`: beside the main area under a titlebar,
/// or expanded over the window in a host's system row, returns the panel's
/// state so a content's own bar (e.g. a Browser's tabs) can register itself
/// in that row (`custom_bar`).
pub fn use_agent_app_panel_bar() -> Option<PanelState> {
    use_context::<PanelState>()
}

/// The props of [`AgentAppPanelTabBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppPanelTabBarProps {
    /// The panel's own bar (e.g. a Browser's tab strip), drawn in the
    /// titlebar or expanded system row when active, else inline in the panel.
    pub content: Prop<Option<Renderer<ActionsPlace>>>,
}

/// Places a panel content's own bar (e.g. a `Browser`'s tabs) in the
/// titlebar over a docked panel or in a host's system row when expanded,
/// and inline in the panel body otherwise (agentui's `useAgentAppPanelBar`
/// portal pattern, matching the TSX library's `AgentAppPanelTabBar`).
#[component]
pub fn AgentAppPanelTabBar(props: AgentAppPanelTabBarProps) -> impl IntoElement {
    let layout = use_agent_app_layout();
    let panel = use_context::<PanelState>();
    if let Some(panel) = panel {
        effect(move || {
            let active = panel.bar.get();
            let in_row = panel.system_row.get();
            untracked(|| {
                if active {
                    let key = if in_row {
                        "panel-bar:row"
                    } else {
                        "panel-bar:titlebar"
                    };
                    panel.custom_bar.set(Some(Place(Rc::new(move || {
                        dynamic(move || {
                            props.content.get().map(|render| {
                                render
                                    .render(key, ActionsPlace { titlebar: true })
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                            })
                        })
                        .into_element()
                    }))));
                } else {
                    let _ = panel.custom_bar.try_set(None);
                }
            });
        });
        cleanup(move || {
            let _ = panel.custom_bar.try_set(None);
        });
    }
    when(
        move || !panel.is_some_and(|p| p.bar.get()),
        move || {
            view()
                .flex_shrink_0()
                .style_with(move |s| if layout.titlebar.get() { s.h_10() } else { s })
                .child(dynamic(move || {
                    props.content.get().map(|render| {
                        render.render("panel-bar:inline", ActionsPlace { titlebar: false })
                    })
                }))
        },
    )
}

/// The props of [`AgentAppPanelTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppPanelTriggerProps {}

/// agentui's `AgentAppPanelTrigger`: opens and closes the panel of the
/// AgentAppPanels it is in, named by its title, expanded while open.
#[component]
pub fn AgentAppPanelTrigger(_props: AgentAppPanelTriggerProps) -> impl IntoElement {
    let Some(panel) = use_context::<PanelState>() else {
        return view().hidden().into_element();
    };
    // Its bar in the titlebar: the bar's close button is it, at the same place.
    when(move || !panel.bar.get(), move || panel_trigger(panel)).into_element()
}

/// AgentAppPanelTrigger's button.
fn panel_trigger(panel: PanelState) -> AnyElement {
    let coarse = !matches!(idiom(), Idiom::Desktop);
    crate::ui::button::button()
        .variant(GHOST)
        .size(ButtonSize::IconSm)
        .element_ref(&panel.trigger)
        .accessibility_label(move || Some(panel.title.get()))
        .expanded(move || Some(panel.open.get()))
        .accessibility_controls(move || panel.open.get().then_some(panel.element))
        .tooltip(crate::ui::tooltip::tooltip().child(text(move || panel.title.get())))
        .on_press(move || (panel.set_open.get())(!panel.open.get_untracked()))
        .app_class(move || coarse.then(|| SharedString::from("size-11")))
        .child(icon(IconName::SidebarRight))
        .into_element()
}

/// The props of [`AgentAppPanelExpand`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppPanelExpandProps {}

/// agentui's `AgentAppPanelExpand`: expands the panel over the main area
/// (beside) or the whole window (a sheet), and back. Hidden beside on a
/// foldable's book layout.
#[component]
pub fn AgentAppPanelExpand(_props: AgentAppPanelExpandProps) -> impl IntoElement {
    let Some(panel) = use_context::<PanelState>() else {
        return view().hidden().into_element();
    };
    let layout = use_agent_app_layout();
    let coarse = !matches!(idiom(), Idiom::Desktop);
    when(
        move || !(panel.place.get() == PanelPlace::Beside && layout.book.get()),
        move || {
            let label = move || {
                if panel.expanded.get() {
                    panel.collapse.get()
                } else {
                    panel.expand.get()
                }
            };
            crate::ui::button::button()
                .variant(GHOST)
                .size(ButtonSize::IconSm)
                .accessibility_label(move || Some(label()))
                .tooltip(crate::ui::tooltip::tooltip().child(text(label)))
                .on_press(move || panel.expanded.set(!panel.expanded.get_untracked()))
                .app_class(move || coarse.then(|| SharedString::from("size-11")))
                .child(
                    glyph_stroked(
                        move || {
                            if panel.expanded.get() {
                                IconName::ArrowShrink02
                            } else {
                                IconName::ArrowExpand01
                            }
                        },
                        None,
                        "2",
                    )
                    .size(px(16.0))
                    .accessible(false),
                )
        },
    )
    .into_element()
}

/// The props of [`AgentAppPanelClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppPanelCloseProps {}

/// agentui's `AgentAppPanelClose`: closes the panel it is in. With the bar
/// in a titlebar or host system row, becomes the panel's trigger button.
#[component]
pub fn AgentAppPanelClose(_props: AgentAppPanelCloseProps) -> impl IntoElement {
    let Some(panel) = use_context::<PanelState>() else {
        return view().hidden().into_element();
    };
    let drawer = move || panel.place.get() == PanelPlace::Drawer;
    let coarse = !matches!(idiom(), Idiom::Desktop);
    when(
        move || panel.bar.get(),
        move || {
            crate::ui::button::button()
                .variant(GHOST)
                .size(ButtonSize::IconSm)
                .element_ref(&panel.trigger)
                .accessibility_label(move || Some(panel.title.get()))
                .expanded(Some(true))
                .accessibility_controls(Some(panel.element))
                .tooltip(crate::ui::tooltip::tooltip().child(text(move || panel.title.get())))
                .on_press(move || (panel.set_open.get())(false))
                .child(icon(IconName::SidebarRight))
        },
    )
    .otherwise(move || {
        crate::ui::button::button()
            .variant(GHOST)
            .size(move || {
                if drawer() {
                    ButtonSize::IconLg
                } else {
                    ButtonSize::IconSm
                }
            })
            .accessibility_label(move || Some(panel.close.get()))
            .on_press(move || (panel.set_open.get())(false))
            // Under a finger, as the header's: 40pt in a phone's sheet, 44pt
            // elsewhere (agentui's `size-10`, `pointer-coarse:size-11`).
            .app_class(move || {
                if drawer() {
                    Some(SharedString::from("size-10"))
                } else if coarse {
                    Some(SharedString::from("size-11"))
                } else {
                    None
                }
            })
            .child(icon(IconName::Cancel01))
    })
    .into_element()
}

/// Payload emitted when an [`AgentAppWindow`] opens or closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, JsObject)]
pub struct WindowOpenChange {
    /// Whether the window is now open.
    pub open: bool,
}

/// The props of [`AgentAppWindow`]: a native desktop window whose system
/// titlebar is hidden (`TitleBarStyle::Hidden`) so [`AgentApp`] draws its own.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppWindowProps {
    /// Window id (default `"main"`).
    #[prop(default = "main".into())]
    pub id: Prop<SharedString>,
    /// Window title.
    pub title: Prop<Option<SharedString>>,
    /// Initial content size in points (`defaultSize`).
    pub default_size: Prop<Option<Size<Points>>>,
    /// Minimum content size in points (`minSize`).
    pub min_size: Prop<Option<Size<Points>>>,
    /// Maximum content size in points (`maxSize`).
    pub max_size: Prop<Option<Size<Points>>>,
    /// Whether the user may resize the window.
    pub resizable: Prop<Option<bool>>,
    /// Restore placement by `id` (`restoreBounds`).
    #[prop(default)]
    pub restore_bounds: Prop<bool>,
    /// Controlled open state (default `true`).
    #[prop(default = true)]
    pub open: Prop<bool>,
    /// Window kind.
    pub kind: Prop<Option<nsh_core::desktop::WindowKind>>,
    /// Initial position (`defaultPosition`).
    pub default_position: Prop<Option<nsh_core::desktop::WindowPosition>>,
    /// Initial mode (`defaultMode`).
    pub default_mode: Prop<Option<nsh_core::desktop::WindowMode>>,
    /// Parent window id.
    pub parent: Prop<Option<SharedString>>,
    /// Modal to its parent.
    #[prop(default)]
    pub modal: Prop<bool>,
    /// Window content.
    pub children: Prop<Children>,
}

/// The events of [`AgentAppWindow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppWindowEvent {
    /// The window opened or closed (`onOpenChange`).
    OpenChange(WindowOpenChange),
}

/// A shell window with native traffic lights and drag handling (`TitleBarStyle::Hidden`);
/// its content is an [`AgentApp`].
#[component]
pub fn AgentAppWindow(
    props: AgentAppWindowProps,
    cx: Scope<AgentAppWindowEvent>,
) -> impl IntoElement {
    let children = props.children;
    let mut w = nsh_core::element::desktop::window()
        .id(untracked(|| props.id.get().to_string()))
        .modal(untracked(|| props.modal.get()))
        .restore_bounds(untracked(|| props.restore_bounds.get()))
        .open(move || props.open.get())
        .attributes(move || {
            let mut attrs = nsh_core::desktop::WindowAttributes::default();
            let mut tb = nsh_core::desktop::TitleBarOptions::default();
            tb.style = nsh_core::desktop::TitleBarStyle::Hidden;
            attrs.title_bar = Some(tb);
            if let Some(t) = props.title.get() {
                attrs.title = Some(t.to_string());
            }
            if let Some(min) = props.min_size.get() {
                attrs.min_size = Some(Some(min));
            }
            if let Some(max) = props.max_size.get() {
                attrs.max_size = Some(Some(max));
            }
            if let Some(r) = props.resizable.get() {
                attrs.resizable = Some(r);
            }
            attrs
        })
        .on_open_change(move |e| {
            cx.emit(AgentAppWindowEvent::OpenChange(WindowOpenChange {
                open: e.open,
            }));
        })
        .content(move || children);
    if let Some(sz) = untracked(|| props.default_size.get()) {
        w = w.default_size(sz);
    }
    if let Some(kind) = untracked(|| props.kind.get()) {
        w = w.kind(kind);
    }
    if let Some(pos) = untracked(|| props.default_position.get()) {
        w = w.default_position(pos);
    }
    if let Some(mode) = untracked(|| props.default_mode.get()) {
        w = w.default_mode(mode);
    }
    if let Some(parent) = untracked(|| props.parent.get()) {
        w = w.parent(parent.to_string());
    }
    w
}

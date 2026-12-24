//! AgentAppRail and its parts: agentui's `src/components/agent-app/agent-app-rail.tsx`,
//! written by hand, beside
//! crate::components::agent_app, whose layout it reads. The app's rail is
//! a renderer AgentApp draws where it shows (agentui's RailContext holding
//! the element): its column, or a phone's bar at the sidebar's foot
//! (agentui's ModeContext, here the renderer's `RailMode`). The bar's fit
//! (a row, squeezed, wrapped; names or icons only) is crate::shell::rail_fit:
//! each item's width into a keyed map, the fit a memo.
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#RailButton
// source-sha256: 04f8ee36548ab526b0f32590891bc173e0dbd66a4e6463a4cdebe0d8e489009a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#RailControls
// source-sha256: becf9e06362f437ab6f1d76d0dd75d12e307c099e628478e7b7912033244f705
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#RailColumn
// source-sha256: 0b9e5f4479b02537fbe930def238de908a48faf9bf5f1bdc7247f8c75690e849
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#AgentAppRail
// source-sha256: 1f82e15f5a537a2e8d3fd55336bc57a5a7853c74b82f227b253a0db2d4c017b0
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#RailBar
// source-sha256: cd79f0c8b7c6e08ef8d57606edea8d1c2b6615037912bb9498333f41eec1d03b
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#AgentAppRailBrand
// source-sha256: 718e4c55bca43269b2e62a680003147bdcd42c0e950bb95649e8bd6f5028aa7e
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#AgentAppRailFooter
// source-sha256: 0a3b3a94287730c44ca5d3e6276527ae235bde1259f775a10e79cd417890639f
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#AgentAppRailItem
// source-sha256: f6840623c291eeffdb8ad68e20fef8f79153c8e19c87e403f709a99ddc51d888
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-app/agent-app-rail.tsx#AgentAppRailMenu
// source-sha256: a99e1617300e5439c2dfbf2592077cef43292efaae24b13a80488428fb042372
// source-rev: 00d0a93

use nsh_core::prelude::*;

use super::agent_app::{RailMode, RailSource, place_rail, use_agent_app_layout};
use crate::scroll::scroll;
use crate::shell::rail_fit::{Fit, RailFit};
use crate::ui::{
    button::{ButtonSize, ButtonVariant},
    icon::{IconName, glyph_stroked},
    sidebar::SidebarContext,
};

/// agentui's `sidebarRow`: the sidebar's ink, softer icons but the
/// current one's, the current one on the main area's colour.
const SIDEBAR_ROW: &str = "text-sidebar-foreground hover:bg-sidebar-accent";
const CURRENT: &str = "bg-background dark:bg-sidebar-accent";

/// Where the rail is drawn. A Rust renderer's content reads the mode its
/// place provides; a JS app's content is made by JS into AgentApp's node
/// and reads AgentApp's contexts, not its place's. The two places never
/// show together (the column only where neither a phone's sheet nor
/// `railPlacement="sidebar"` takes the rail), so with no mode provided it
/// is the layout's: a bar where AgentAppRailMenu shows it.
fn mode() -> RailMode {
    use_context::<RailMode>().unwrap_or_else(|| {
        let layout = use_agent_app_layout();
        RailMode {
            menu: untracked(|| layout.phone.get() || layout.rail_in_sidebar.get()),
        }
    })
}

/// agentui's `RailButton`/`railItem`: 32pt on desktop, 44pt real hit target
/// on touch (no pseudo-elements), its icon, its name in a hint at
/// its end.
fn rail_button(
    name: impl Fn() -> IconName + 'static,
    label: impl Fn() -> SharedString + Copy + 'static,
    current: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + 'static,
) -> crate::ui::button::ButtonElement {
    let coarse = !matches!(crate::platform::idiom(), nsh_core::element::Idiom::Desktop);
    crate::ui::button::button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .accessibility_label(move || Some(label()))
        .current(current)
        .tooltip(
            crate::ui::tooltip::tooltip()
                .side(crate::ui::tooltip::TooltipSide::InlineEnd)
                .child(text(label)),
        )
        .on_press(press)
        .style_with(move |s| {
            let s = if coarse { s.size(px(44.0)) } else { s.size_8() };
            if current() {
                s.shadow(crate::theme::shadow::RAISED.layers())
            } else {
                s
            }
        })
        .app_class(move || {
            Some(SharedString::from(if current() {
                format!("{SIDEBAR_ROW} {CURRENT}")
            } else {
                SIDEBAR_ROW.to_string()
            }))
        })
        .child(
            glyph_stroked(name, None, "2")
                .accessible(false)
                .size_4()
                .app_class(move || {
                    Some(SharedString::from(if current() {
                        "text-sidebar-foreground"
                    } else {
                        "text-muted-foreground"
                    }))
                }),
        )
}

/// agentui's `RailControls`: where the sidebar is folded, the rail's first
/// items: its button, then a new conversation and search where the
/// sidebar has them.
fn rail_controls() -> AnyElement {
    let layout = use_agent_app_layout();
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let toggle = move || !layout.titlebar.get() && !layout.pinned.get();
    let actions = layout.sidebar_actions;
    when(
        move || {
            layout.rail_controls.get()
                && (toggle()
                    || actions.with(|a| {
                        a.as_ref()
                            .is_some_and(|a| a.new_conversation.is_some() || a.search.is_some())
                    }))
        },
        move || {
            view()
                .test_id("agent-app-rail-controls")
                .w_full()
                .items_center()
                .gap_1()
                .pb_1()
                .mb_1()
                .border_b_1()
                .app_class(Some(SharedString::from("border-sidebar-border")))
                .child(when(toggle, move || {
                    rail_button(
                        || IconName::SidebarLeft,
                        move || layout.toggle_label.get(),
                        || false,
                        move || {
                            if let Some(s) = sidebar {
                                (s.toggle_sidebar.get())();
                            }
                        },
                    )
                }))
                .child(when(
                    move || {
                        actions.with(|a| a.as_ref().is_some_and(|a| a.new_conversation.is_some()))
                    },
                    move || {
                        rail_button(
                            || IconName::PencilEdit02,
                            move || {
                                actions.with(|a| {
                                    a.as_ref()
                                        .and_then(|a| a.new_conversation.as_ref())
                                        .map(|n| n.label.clone())
                                        .unwrap_or_default()
                                })
                            },
                            || false,
                            move || {
                                if let Some(n) =
                                    actions.get_untracked().and_then(|a| a.new_conversation)
                                {
                                    (n.run)()
                                }
                            },
                        )
                    },
                ))
                .child(when(
                    move || actions.with(|a| a.as_ref().is_some_and(|a| a.search.is_some())),
                    move || {
                        rail_button(
                            || IconName::Search01,
                            move || {
                                actions.with(|a| {
                                    a.as_ref()
                                        .and_then(|a| a.search.as_ref())
                                        .map(|n| n.label.clone())
                                        .unwrap_or_default()
                                })
                            },
                            || false,
                            move || {
                                if let Some(n) = actions.get_untracked().and_then(|a| a.search) {
                                    (n.run)()
                                }
                            },
                        )
                    },
                ))
        },
    )
    .into_element()
}

/// The props of [`RailColumn`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RailColumnProps {
    /// At its top, before the sidebar's buttons: the app's mark.
    pub header: Prop<Option<Slot>>,
    /// The app's areas.
    pub children: Prop<Children>,
}

/// The column: `header`, the sidebar's buttons, then `body`.
fn column(header: Prop<Option<Slot>>, body: impl Fn() -> AnyElement + 'static) -> AnyElement {
    let layout = use_agent_app_layout();
    let body = std::rc::Rc::new(body);
    when(
        move || !layout.phone.get(),
        move || {
            // Beside an inset sidebar, or under a titlebar, one surface with it: no rule.
            let plain = move || layout.titlebar.get() || layout.sidebar_inset.get() == Some(true);
            // agentui's column is a flex column that scrolls: its areas fill
            // it, the footer at its foot. nsh's scroll sizes its content by
            // the content, so the content is at least as tall as the column.
            let tall = signal(0.0_f32);
            scroll()
                .test_id("agent-app-rail")
                .relative()
                .z_index(20)
                .w_12()
                .flex_shrink_0()
                .on_layout(move |b: &Bounds<Points>| {
                    let h = b.size.height.0;
                    if tall.get_untracked() != h {
                        tall.set(h);
                    }
                })
                .app_class(move || {
                    Some(SharedString::from(if plain() {
                        "bg-frame text-sidebar-foreground"
                    } else {
                        "bg-frame text-sidebar-foreground border-r border-sidebar-border"
                    }))
                })
                .child(
                    view()
                        .items_center()
                        .gap_1()
                        .min_h(move || px(tall.get()))
                        // Centres at 24pt plain / 32pt inset on desktop (32pt
                        // buttons), 26pt plain / 34pt inset on touch (44pt
                        // buttons).
                        .app_class(move || {
                            let coarse = !matches!(
                                crate::platform::idiom(),
                                nsh_core::element::Idiom::Desktop
                            );
                            Some(SharedString::from(match (coarse, plain()) {
                                (false, true) => "px-2 pt-4 pb-4",
                                (false, false) => "p-2",
                                (true, true) => "px-0.5 pt-3 pb-3",
                                (true, false) => "px-0.5 pt-1 pb-1",
                            }))
                        })
                        .child(header.place(|h| h))
                        .child(rail_controls())
                        .child(body()),
                )
        },
    )
    .into_element()
}

/// agentui's `RailColumn`: the column at the window's start edge from
/// 640pt, 48pt for a mouse and a finger alike, the sidebar's button where
/// it is folded, then the app's areas. None on a phone.
#[component]
pub fn RailColumn(props: RailColumnProps) -> impl IntoElement {
    column(props.header, move || props.children.into_element())
}

/// The props of [`AgentAppRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppRailProps {
    /// Its name, a landmark's: "Areas".
    pub label: Prop<SharedString>,
    /// Above its areas: the app's mark (an AgentAppRailBrand); none in a phone's bar.
    pub header: Prop<Option<Slot>>,
    /// Its areas: AgentAppRailItems, an AgentAppRailFooter.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppRail`: the app's areas ("Chat", "Files"), a column
/// of icons at the window's start edge before the sidebar; on a phone a
/// bar of icons over their names at the foot of the sidebar's sheet.
#[component]
pub fn AgentAppRail(props: AgentAppRailProps) -> impl IntoElement {
    if mode().menu {
        return rail_bar(props.label, props.children);
    }
    column(props.header, move || {
        // agentui's `<nav aria-label>`.
        view()
            .role(AccessibilityRole::Navigation)
            .optional_label(move || Some(props.label.get()))
            .flex_1()
            .min_h_0()
            .items_center()
            .gap_1()
            .child(props.children)
            .into_element()
    })
}

/// agentui's `RailBar`: the rail's areas as a bar across the sidebar's
/// foot, icons over their names, each a finger's size; where a name has no
/// room, all are icons only.
fn rail_bar(label: Prop<SharedString>, children: Prop<Children>) -> AnyElement {
    let fit = RailFit::new();
    provide_context(fit);
    view()
        .test_id("agent-app-rail-menu")
        .role(AccessibilityRole::Navigation)
        .optional_label(move || Some(label.get()))
        .flex_row()
        .flex_wrap()
        .flex_shrink_0()
        .items_stretch()
        .border_t_1()
        .pt_1()
        .style_with(|s| s.pb(px(safe_area().bottom.0.max(8.0))))
        .app_class(move || {
            Some(SharedString::from(match fit.fit.get() {
                Fit::Row => "border-sidebar-border px-2",
                _ => "border-sidebar-border px-1",
            }))
        })
        .on_layout(move |b: &Bounds<Points>| {
            let pad = if untracked(|| fit.fit.get()) == Fit::Row {
                16.0
            } else {
                8.0
            };
            fit.set_width(b.size.width.0 - pad)
        })
        .child(children)
        .into_element()
}

/// The props of [`AgentAppRailBrand`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppRailBrandProps {
    /// The app's name.
    pub label: Prop<SharedString>,
    /// Its letters on a tile (else `children`, the app's own mark).
    pub letters: Prop<Option<SharedString>>,
    /// The app's own mark, in its own colours, with no tile under it.
    pub children: Prop<Children>,
}

/// agentui's `AgentAppRailBrand`: the app's mark at the top of the rail, a
/// letter on the text's colour, 24pt in a rail item's place.
#[component]
pub fn AgentAppRailBrand(props: AgentAppRailBrandProps) -> impl IntoElement {
    view()
        .mb_2()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            view()
                .role(AccessibilityRole::Image)
                .optional_label(move || Some(props.label.get()))
                .size_6()
                .items_center()
                .justify_center()
                .rounded_md()
                .app_class(move || {
                    Some(SharedString::from(if props.letters.with(Option::is_some) {
                        "bg-foreground text-background text-xs font-semibold"
                    } else {
                        "text-foreground"
                    }))
                })
                .child(when(
                    move || props.letters.with(Option::is_some),
                    move || text(move || props.letters.get().unwrap_or_default()),
                ))
                .child(props.children),
        )
}

/// The props of [`AgentAppRailFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppRailFooterProps {
    /// The rail's last items: "Settings".
    pub children: Prop<Children>,
}

/// agentui's `AgentAppRailFooter`: the rail's last items, at its foot; in
/// a phone's bar on with the areas, on a row of their own where they wrap.
#[component]
pub fn AgentAppRailFooter(props: AgentAppRailFooterProps) -> impl IntoElement {
    if let Some(fit) = mode().menu.then(use_context::<RailFit>).flatten() {
        // agentui's footer is `contents` in a bar: its items are the bar's,
        // as wide as the areas, its other buttons (an app's menu) after
        // them. nsh has no `contents`: in a row the footer's items take an
        // area's width, the footer its natural width, and what is left of
        // it is the other buttons' (agentui's `buttons`, measured the same
        // whether wrapped or not, so kept while wrapped).
        let items = signal(0u32);
        provide_context(FooterItems(items));
        let other = fit.other();
        return view()
            .test_id("agent-app-rail-footer")
            .flex_row()
            .items_center()
            .on_layout(move |b: &Bounds<Points>| {
                if untracked(|| fit.fit.get()) != Fit::Wrapped {
                    let mine = untracked(|| items.get() as f32 * fit.each());
                    other((b.size.width.0 - mine).max(0.0).round());
                }
            })
            .style_with(move |s| {
                if fit.fit.get() == Fit::Wrapped {
                    s.w_full().justify_end()
                } else {
                    s.flex_none()
                }
            })
            .child(props.children)
            .into_element();
    }
    view()
        .test_id("agent-app-rail-footer")
        .app_class(Some(SharedString::from("mt-auto")))
        .items_center()
        .gap_1()
        .child(props.children)
        .into_element()
}

/// The count of a bar's footer's items, by which the footer tells its
/// other buttons' width.
#[derive(Clone, Copy)]
struct FooterItems(Signal<u32>);

/// The props of [`AgentAppRailItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppRailItemProps {
    /// Disable a button in either rail placement.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its icon.
    pub icon: Prop<IconName>,
    /// Its name.
    pub label: Prop<SharedString>,
    /// The area the reader is in.
    #[prop(default)]
    pub current: Prop<bool>,
    /// A switch, not an area: whether it is on (the dark theme).
    pub pressed: Prop<Option<bool>>,
    /// Where it goes (agentui's `href`): a link, opened by the app
    /// (`Press`, agentui's `onClick` routing it).
    pub href: Prop<Option<SharedString>>,
}

/// The events of an [`AgentAppRailItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentAppRailItemEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `AgentAppRailItem`: an area, its icon, its name in a hint
/// (under it in a phone's bar). Pressed on a phone, the sidebar's sheet
/// closes, but for a switch.
#[component]
pub fn AgentAppRailItem(
    props: AgentAppRailItemProps,
    cx: Scope<AgentAppRailItemEvent>,
) -> impl IntoElement {
    let sidebar = use_context::<SidebarContext>().map(|c| c.0);
    let press = move || {
        cx.emit(AgentAppRailItemEvent::Press);
        if let Some(s) = sidebar
            && s.is_mobile.get_untracked()
            && props.pressed.get_untracked().is_none()
        {
            (s.set_open_mobile.get())(false);
        }
    };
    if let Some(fit) = mode().menu.then(use_context::<RailFit>).flatten() {
        let (name_width, room) = fit.item();
        let in_footer = use_context::<FooterItems>().is_some();
        if let Some(FooterItems(n)) = use_context::<FooterItems>() {
            n.update(|n| *n += 1);
            cleanup(move || {
                if let Some(v) = n.try_get() {
                    let _ = n.try_set(v.saturating_sub(1));
                }
            });
        }
        // agentui's `text-xs sm:text-2xs`: 11pt from 640pt (a sidebar is
        // narrower than a phone's sheet), by the idiom.
        let (size, leading) = if matches!(crate::platform::idiom(), nsh_core::element::Idiom::Phone)
        {
            (
                crate::theme::number::text_xs(),
                crate::theme::number::leading_xs(),
            )
        } else {
            (
                crate::theme::number::text_2xs(),
                crate::theme::number::leading_2xs(),
            )
        };
        // The name's own width on one line (agentui's `scrollWidth` of the
        // name): by the text engine, as its label changes. A hidden text's
        // layout is not reported, so it cannot be measured by its view.
        effect(move || name_width(crate::shell::rail_fit::name_width(&props.label.get(), size)));
        // The item's face, the same on a button and a link.
        macro_rules! face {
            ($el:expr) => {
                $el.accessibility_label(move || Some(props.label.get()))
                    .current(move || props.current.get())
                    .on_layout(move |b: &Bounds<Points>| room(b.size.width.0 - 8.0))
                    .min_h_12()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .px_1()
                    .py_1()
                    .style_with(move |s| {
                        let s = if fit.fit.get() == Fit::Row {
                            s.min_w_10()
                        } else {
                            s.min_w_7()
                        };
                        // In the footer: an area's width in a row, its own
                        // where the footer wraps (agentui's `flex-none`).
                        match (in_footer, fit.fit.get()) {
                            (false, _) => s,
                            (true, Fit::Wrapped) => s.flex_none().basis(Length::Auto),
                            (true, _) => s.flex_none().basis(px(fit.each())),
                        }
                    })
                    .child(
                        glyph_stroked(move || props.icon.get(), None, "2")
                            .accessible(false)
                            .size_5(),
                    )
                    .child(
                        view()
                            .app_class(Some(SharedString::from("max-w-full")))
                            .accessible(false)
                            .style_with(move |s| if fit.compact.get() { s.hidden() } else { s })
                            .child(
                                text(move || props.label.get())
                                    .text_size(px(size))
                                    .line_height(nsh_core::LineHeight::Points(px(leading)))
                                    .app_class(Some(SharedString::from("truncate"))),
                            ),
                    )
            };
        }
        let ink = move || {
            Some(SharedString::from(if props.current.get() {
                "h-auto text-xs text-sidebar-foreground hover:bg-sidebar-accent"
            } else {
                "h-auto text-xs text-muted-foreground hover:bg-sidebar-accent"
            }))
        };
        let press = std::rc::Rc::new(press);
        // agentui's `render={<a href>}`: an item with an address is a link,
        // opened by the app.
        return when(move || props.href.with(Option::is_some), {
            let press = press.clone();
            move || {
                let press = press.clone();
                face!(
                    nsh_base::link()
                        .disabled(props.disabled)
                        .href(move || props.href.get())
                        .open_with(nsh_base::LinkOpenWith::App)
                        .on_open(move |_: &SharedString| press())
                        .rounded(px(crate::theme::number::radius_md()))
                        .app_class(ink)
                )
                .into_element()
            }
        })
        .otherwise(move || {
            let press = press.clone();
            face!(
                crate::ui::button::button()
                    .variant(ButtonVariant::Ghost)
                    .disabled(props.disabled)
                    .pressed(props.pressed)
                    .on_press(move || press())
                    // agentui's SidebarMenuButton has no border.
                    .app_class(move || ink().map(|c| SharedString::from(format!("{c} border-0"))))
            )
            .into_element()
        })
        .into_element();
    }
    let press = std::rc::Rc::new(press);
    when(move || props.href.with(Option::is_some), {
        let press = press.clone();
        move || {
            let press = press.clone();
            rail_link(
                move || props.icon.get(),
                move || props.label.get(),
                move || props.current.get(),
                props.disabled,
                move || props.href.get(),
                move || press(),
            )
        }
    })
    .otherwise(move || {
        let press = press.clone();
        rail_button(
            move || props.icon.get(),
            move || props.label.get(),
            move || props.current.get(),
            move || press(),
        )
        .disabled(props.disabled)
        .pressed(props.pressed)
        .into_element()
    })
    .into_element()
}

/// A rail item with an address: [`rail_button`]'s look on nsh-base's link
/// (agentui's `render={<a href>}`), opened by the app.
fn rail_link(
    name: impl Fn() -> IconName + 'static,
    label: impl Fn() -> SharedString + Copy + 'static,
    current: impl Fn() -> bool + Copy + 'static,
    disabled: Prop<bool>,
    href: impl Fn() -> Option<SharedString> + 'static,
    press: impl Fn() + 'static,
) -> AnyElement {
    let coarse = !matches!(crate::platform::idiom(), nsh_core::element::Idiom::Desktop);
    nsh_base::link()
        .disabled(disabled)
        .href(href)
        .open_with(nsh_base::LinkOpenWith::App)
        .current(current)
        .accessibility_label(move || Some(label()))
        .on_open(move |_: &SharedString| press())
        .tooltip(
            crate::ui::tooltip::tooltip()
                .side(crate::ui::tooltip::TooltipSide::InlineEnd)
                .child(text(label)),
        )
        .style_with(move |s| {
            let s = if coarse { s.size(px(44.0)) } else { s.size_8() };
            if current() {
                s.shadow(crate::theme::shadow::RAISED.layers())
            } else {
                s
            }
        })
        .items_center()
        .justify_center()
        .rounded(px(crate::theme::number::radius_md()))
        .app_class(move || {
            Some(SharedString::from(if current() {
                format!("{SIDEBAR_ROW} {CURRENT}")
            } else {
                SIDEBAR_ROW.to_string()
            }))
        })
        .child(
            glyph_stroked(name, None, "2")
                .accessible(false)
                .size_4()
                .app_class(move || {
                    Some(SharedString::from(if current() {
                        "text-sidebar-foreground"
                    } else {
                        "text-muted-foreground"
                    }))
                }),
        )
        .into_element()
}

/// The props of [`AgentAppRailMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentAppRailMenuProps {}

/// agentui's `AgentAppRailMenu`: where a phone's sheet, or a sidebar with
/// `railPlacement="sidebar"`, shows the rail's areas, at the foot of a
/// sidebar of the app's own; nothing where they are a column.
#[component]
pub fn AgentAppRailMenu(_props: AgentAppRailMenuProps) -> impl IntoElement {
    let layout = use_agent_app_layout();
    let Some(source) = use_context::<RailSource>() else {
        return view().hidden().into_element();
    };
    when(
        move || layout.phone.get() || layout.rail_in_sidebar.get(),
        move || place_rail(source.clone(), RailMode { menu: true }, "rail-menu"),
    )
    .into_element()
}

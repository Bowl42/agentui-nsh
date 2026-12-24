//! Browser tab strip, tab triggers, hover card preview, context menu, and
//! narrow pane switcher: agentui's `src/components/browser.tsx`
//! (`useTabsScroll`, `PaneSwitcher`, `TabCard`, `BrowserTabTrigger`).
// tsx2rs-override: src/components/browser.tsx#useTabsScroll
// source-sha256: 7061a97de158b7f2bf16479e4af0a17cb38a49ab6e6640818786aae241925c27
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#PaneSwitcher
// source-sha256: 12459ea95fc43648bb57882e87a3ca7a98f351555708802c2ee69647da172d51
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#TabCard
// source-sha256: 70eecab6e3ef0913cfb90ee8403a9666ba4de754895123bc0f691190ef4376bd
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#BrowserTabTrigger
// source-sha256: c18281856d5b969163f368ce22ddd411e3fc9d4047bb05fdea932866d18c883f
// source-rev: 00d0a93

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use nsh_core::{
    AccessibilityState, Cursor, LineHeight, PointerEvents,
    element::{Idiom, Renderer},
    prelude::*,
};

use super::{
    gestures::{Drag, Region},
    model::{BrowserContentKind, BrowserLabels, BrowserPage, BrowserTab, Pane, TABS_FADE},
    toolbar::{browser_toolbar_button, render_page_icon},
};
use crate::scroll::scroll;
use crate::{
    node::{Content, Nodes},
    platform::idiom,
    theme::{color, number, shadow},
    ui::{
        context_menu::{
            context_menu, context_menu_item, context_menu_label, context_menu_separator,
            context_menu_shortcut,
        },
        dropdown_menu::{
            DropdownMenuAlign, dropdown_menu, dropdown_menu_radio_group, dropdown_menu_radio_item,
        },
        icon::{IconName, glyph_stroked},
        tooltip::tooltip,
    },
};

/// Visual appearance of the browser tab strip (port-only opt-in `"titlebar"`
/// for native shell titlebar hosts; default `"line"` matches agentui).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BrowserTabAppearance {
    /// Standard agentui tab bar (`h-12` = 48pt desktop, `h-8` muted active tab).
    #[default]
    Line,
    /// Native titlebar cards filling the caller host height, with 1pt dividers
    /// only between adjacent unselected tabs.
    Titlebar,
}

/// Destination of a tab move event.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct BrowserTabMove {
    /// Tab id being moved.
    pub tab: SharedString,
    /// Target pane id.
    pub pane: SharedString,
    /// Target insertion index within `pane`.
    pub index: usize,
}

/// Props of [`PaneSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaneSwitcherProps {
    /// All open panes.
    #[prop(default)]
    pub panes: Prop<Vec<Pane>>,
    /// The currently shown pane's id.
    pub shown_id: Prop<SharedString>,
    /// 1-based display number of the shown pane.
    #[prop(default = 1)]
    pub number: Prop<usize>,
    /// Labels.
    #[prop(default)]
    pub labels: Prop<BrowserLabels>,
}

/// Events of [`PaneSwitcher`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaneSwitcherEvent {
    /// User picked a pane from the menu.
    #[args(pane)]
    FocusPane(SharedString),
}

/// Narrow-pane switcher button (`1/2`) and radio menu (agentui's `PaneSwitcher`).
#[component]
pub fn PaneSwitcher(props: PaneSwitcherProps, cx: Scope<PaneSwitcherEvent>) -> impl IntoElement {
    let p = props;
    let labels = move || p.labels.get();
    let count = move || p.panes.with(Vec::len);
    let label_text = move || (labels().panes)(p.number.get() as f64, count() as f64);

    let trigger_ref = element_ref();
    let picked_pane = signal(false);

    dropdown_menu()
        .align(DropdownMenuAlign::End)
        .on_open_change(move |open: &bool| {
            if *open {
                picked_pane.set(false);
            } else if !picked_pane.get_untracked() {
                trigger_ref.focus();
            }
        })
        .trigger(
            nsh_base::button()
                .element_ref(&trigger_ref)
                .accessibility_label(label_text)
                .tooltip(tooltip().child(text(label_text)))
                .h_7()
                .flex_row()
                .items_center()
                .gap_1()
                .rounded(px(number::radius_lg()))
                .px_2p5()
                .cursor(Cursor::Pointer)
                .style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color::foreground())
                })
                .hover(|s| s.style_with(|s| s.bg(color::muted())))
                .child(
                    glyph_stroked(|| IconName::LayoutTwoColumn, None, "2")
                        .size(px(16.0))
                        .accessible(false),
                )
                .child(
                    text(move || SharedString::from(format!("{}/{}", p.number.get(), count())))
                        .tabular_nums(),
                ),
        )
        .child(
            dropdown_menu_radio_group()
                .value(move || Some(p.shown_id.get()))
                .on_value_change(move |id: &SharedString| {
                    picked_pane.set(true);
                    cx.emit(PaneSwitcherEvent::FocusPane(id.clone()))
                })
                .children(untracked(|| {
                    p.panes
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(index, pane)| {
                            let active_title = pane
                                .active
                                .as_deref()
                                .and_then(|aid| pane.tabs.iter().find(|t| t.id.as_ref() == aid))
                                .and_then(BrowserTab::current)
                                .map(|pg| pg.title.clone())
                                .unwrap_or_default();
                            let num = index + 1;
                            let item_label = if active_title.is_empty() {
                                SharedString::from(num.to_string())
                            } else {
                                SharedString::from(format!("{num} {active_title}"))
                            };
                            dropdown_menu_radio_item()
                                .value(pane.id.clone())
                                .accessibility_label(item_label)
                                .child(text(num.to_string()).tabular_nums())
                                .child(
                                    text(active_title)
                                        .flex_shrink(1.0)
                                        .min_w_0()
                                        .number_of_lines(1),
                                )
                        })
                        .collect::<Vec<_>>()
                })),
        )
}

/// Props of [`BrowserTabBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserTabBarProps {
    /// Unique pairing key for a tab strip mounted outside the Browser.
    pub external_bar_id: Prop<Option<SharedString>>,
    /// The pane whose tabs are shown.
    pub pane: Prop<Pane>,
    /// All panes (for move-to-pane context menu items and `PaneSwitcher`).
    #[prop(default)]
    pub panes: Prop<Vec<Pane>>,
    /// 1-based pane number (used for split tablist label `"Open pages, pane N"`).
    #[prop(default = 1)]
    pub number: Prop<usize>,
    /// Whether narrow stacked mode is active (shows `PaneSwitcher` when `panes.len() > 1`).
    #[prop(default)]
    pub stacked: Prop<bool>,
    /// Whether the "+" New tab button is shown (`start` is present).
    #[prop(default)]
    pub has_new_tab: Prop<bool>,
    /// Visual appearance (`Line` or `Titlebar`).
    #[prop(default)]
    pub appearance: Prop<BrowserTabAppearance>,
    /// Labels.
    #[prop(default)]
    pub labels: Prop<BrowserLabels>,
    /// Optional trailing app actions slot.
    pub actions: Prop<Option<Slot>>,
    /// Rust caller's slot nodes (`"actions"`).
    #[prop(default)]
    pub slot_nodes: Prop<Nodes>,
    /// Optional renderer for TSX tab icons and hover-card previews.
    pub render_part: Prop<Option<Renderer<SharedString>>>,
}

/// Events of [`BrowserTabBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserTabBarEvent {
    /// A tab was selected.
    #[args(tab)]
    SelectTab(SharedString),
    /// A tab was closed (via button, context menu, Delete/Backspace, or middle click).
    #[args(tab)]
    CloseTab(SharedString),
    /// A tab was moved to a pane/index.
    #[args(movement)]
    MoveTab(BrowserTabMove),
    /// A tab was split into a new pane beside its own.
    #[args(tab)]
    SplitTab(SharedString),
    /// "+" New tab button pressed.
    NewTab,
    /// `PaneSwitcher` selected another pane.
    #[args(pane)]
    FocusPane(SharedString),
}

fn tab_display_name(page: &BrowserPage) -> SharedString {
    match page.count {
        Some(c) => SharedString::from(format!("{} {}", page.title, c as i64)),
        None => page.title.clone(),
    }
}

/// A pane's tab bar: horizontally scrollable tab strip revealing the active tab
/// clear of the 32pt edge fade, pointer-only hover preview card, per-tab
/// context menus and keyboard shortcuts, optional `+` button, optional narrow
/// `PaneSwitcher`, and trailing `actions`.
#[component]
pub fn BrowserTabBar(props: BrowserTabBarProps, cx: Scope<BrowserTabBarEvent>) -> impl IntoElement {
    if let Some(id) = props.external_bar_id.get_untracked() {
        let paired = computed(move || {
            let drag = Drag::external(&id)?;
            Some((drag, drag.single_pane()?))
        });
        return view()
            .min_w_0()
            .style_when(
                move || props.appearance.get() == BrowserTabAppearance::Titlebar,
                |s| s.h_full().flex_1(),
            )
            .style_when(move || paired.get().is_none(), |s| s.hidden())
            .child(dynamic(move || {
                paired.get().map(|(drag, pane)| {
                    untracked(|| strip(props.clone(), cx, Some(drag), pane).into_element())
                })
            }))
            .into_element();
    }
    let pane = props.pane.with_untracked(|pn| pn.id.clone());
    strip(props, cx, use_context::<Drag>(), pane).into_element()
}

fn strip(
    p: BrowserTabBarProps,
    cx: Scope<BrowserTabBarEvent>,
    drag: Option<Drag>,
    pane: SharedString,
) -> impl IntoElement {
    let move_command = move |m: BrowserTabMove| {
        if let Some(d) = drag {
            d.command(m.tab.clone(), Some(m));
        } else {
            cx.emit(BrowserTabBarEvent::MoveTab(m));
        }
    };
    let split_command = move |tab: SharedString| {
        if let Some(d) = drag {
            d.command(tab, None);
        } else {
            cx.emit(BrowserTabBarEvent::SplitTab(tab));
        }
    };
    let labels = move || p.labels.get();

    // Active tab reveal inside the horizontal scroll strip (`useTabsScroll`).
    let bar = drag.map(|d| d.register(Region::Bar(pane.clone())));
    let strip_ref = drag.map_or_else(element_ref, |d| d.register(Region::Strip(pane.clone())));
    let pane_for_tabs = pane.clone();
    let tablist_ref = element_ref();
    let tab_refs: Rc<RefCell<HashMap<SharedString, ElementRef>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let layout_tick = signal(0u64);
    let focused_tab = signal(Option::<SharedString>::None);

    // Keyboard shortcuts when any tab trigger holds keyboard focus (agentui's
    // Delete/Backspace close, Ctrl+Shift+PageUp/PageDown reorder, Ctrl+\ split,
    // ArrowLeft/ArrowRight traversal, Enter/Space activate).
    {
        let tab_refs = tab_refs.clone();
        effect(move || {
            let Some(tid) = focused_tab.get() else {
                return;
            };
            let keys = KeyOptions {
                when: nsh_core::keymap::When::NotEditing,
                repeat: false,
                for_focus: true,
                ..KeyOptions::default()
            };
            for close_key in ["delete", "backspace"] {
                let tid = tid.clone();
                on_key_with(close_key, keys, move |_| {
                    let pinned = p.pane.with(|pn| {
                        pn.tabs
                            .iter()
                            .find(|t| t.id == tid)
                            .is_some_and(|t| t.pinned)
                    });
                    if !pinned {
                        cx.emit(BrowserTabBarEvent::CloseTab(tid.clone()));
                    }
                });
            }
            {
                let tid = tid.clone();
                on_key_with("ctrl+shift+pageup", keys, move |_| {
                    let all = p.panes.get();
                    let pn = p.pane.get();
                    let Some(pi) = all.iter().position(|x| x.id == pn.id) else {
                        return;
                    };
                    let Some(ti) = pn.tabs.iter().position(|t| t.id == tid) else {
                        return;
                    };
                    let m = if ti > 0 {
                        Some(BrowserTabMove {
                            tab: tid.clone(),
                            pane: pn.id,
                            index: ti - 1,
                        })
                    } else if pi > 0 {
                        let prev = &all[pi - 1];
                        Some(BrowserTabMove {
                            tab: tid.clone(),
                            pane: prev.id.clone(),
                            index: prev.tabs.len(),
                        })
                    } else {
                        None
                    };
                    if let Some(m) = m {
                        move_command(m);
                    }
                });
            }
            {
                let tid = tid.clone();
                on_key_with("ctrl+shift+pagedown", keys, move |_| {
                    let all = p.panes.get();
                    let pn = p.pane.get();
                    let Some(pi) = all.iter().position(|x| x.id == pn.id) else {
                        return;
                    };
                    let Some(ti) = pn.tabs.iter().position(|t| t.id == tid) else {
                        return;
                    };
                    let m = if ti + 1 < pn.tabs.len() {
                        Some(BrowserTabMove {
                            tab: tid.clone(),
                            pane: pn.id,
                            index: ti + 2,
                        })
                    } else if pi + 1 < all.len() {
                        let next = &all[pi + 1];
                        Some(BrowserTabMove {
                            tab: tid.clone(),
                            pane: next.id.clone(),
                            index: 0,
                        })
                    } else {
                        None
                    };
                    if let Some(m) = m {
                        move_command(m);
                    }
                });
            }
            {
                let tid = tid.clone();
                on_key_with("ctrl+\\", keys, move |_| {
                    if p.pane.with(|pn| pn.tabs.len() > 1) {
                        split_command(tid.clone());
                    }
                });
            }
            for arrow in ["left", "right"] {
                let tid = tid.clone();
                let tab_refs = tab_refs.clone();
                on_key_with(arrow, keys, move |_| {
                    let tabs = p.pane.with(|pn| pn.tabs.clone());
                    if let Some(pos) = tabs.iter().position(|t| t.id == tid) {
                        let next_pos = if arrow == "left" {
                            pos.checked_sub(1).unwrap_or(tabs.len() - 1)
                        } else {
                            (pos + 1) % tabs.len()
                        };
                        let target_id = tabs[next_pos].id.clone();
                        if let Some(r) = tab_refs.borrow().get(&target_id) {
                            r.focus();
                        }
                    }
                });
            }
            for act in ["enter", "space"] {
                let tid = tid.clone();
                on_key_with(act, keys, move |_| {
                    cx.emit(BrowserTabBarEvent::SelectTab(tid.clone()));
                });
            }
        });
    }

    let reveal_active = {
        let tab_refs = tab_refs.clone();
        move || {
            let Some(active_id) = p.pane.with(|pn| pn.active.clone()) else {
                return;
            };
            let Some(tab_ref) = tab_refs.borrow().get(&active_id).cloned() else {
                return;
            };
            spawn(async move {
                let strip = strip_ref.measure();
                let tablist = tablist_ref.measure();
                let tab = tab_ref.measure();
                let (Some(vp), Some(ct), Some(sel)) = (strip.await, tablist.await, tab.await)
                else {
                    return;
                };
                if p.pane.with(|pn| pn.active.as_ref() != Some(&active_id)) {
                    return;
                }
                let vw = vp.frame.size.width.0;
                let total = ct.frame.size.width.0;
                if vw <= 0.0 {
                    return;
                }
                let current_x = (vp.page.x.0 - ct.page.x.0).max(0.0);
                let left = sel.page.x.0 - ct.page.x.0;
                let width = sel.frame.size.width.0;
                let right = left + width;
                let room = TABS_FADE.min(((vw - width) / 2.0).max(0.0));
                let left_fade = if current_x > 0.5 { room } else { 0.0 };
                let right_fade = if current_x + vw < total - 0.5 {
                    room
                } else {
                    0.0
                };
                let target = if left < current_x + left_fade {
                    (left - room).max(0.0)
                } else if right > current_x + vw - right_fade {
                    (right + room - vw).clamp(0.0, (total - vw).max(0.0))
                } else {
                    return;
                };
                if (target - current_x).abs() > 0.5 {
                    strip_ref.scroll_to(point(px(target), px(0.0)), false);
                }
            });
        }
    };

    {
        let reveal_active = reveal_active.clone();
        effect(move || {
            let _ = p.pane.with(|pn| (pn.active.clone(), pn.tabs.len()));
            let _ = layout_tick.get();
            let reveal = reveal_active.clone();
            set_timeout(Duration::ZERO, reveal);
        });
    }

    // Shared pointer-only hover preview card state (`TabCard`).
    let hovered_tab = signal(Option::<SharedString>::None);
    let card_tab = signal(Option::<SharedString>::None);
    let hover_ticket = signal(0u64);
    let card_over = signal(false);

    let close_card = move || {
        hover_ticket.update(|n| *n += 1);
        hovered_tab.set(None);
        card_tab.set(None);
    };

    let enter_tab_hover = move |tab_id: SharedString, is_start: bool| {
        hover_ticket.update(|n| *n += 1);
        let ticket = hover_ticket.get_untracked();
        if is_start || drag.is_some_and(|d| d.active.get_untracked().is_some()) {
            hovered_tab.set(None);
            card_tab.set(None);
            return;
        }
        hovered_tab.set(Some(tab_id.clone()));
        if card_tab.get_untracked().is_some() {
            // Card already open: follow the pointer to the new tab at once.
            card_tab.set(Some(tab_id));
        } else {
            set_timeout(Duration::from_millis(450), move || {
                if hover_ticket.get_untracked() == ticket
                    && hovered_tab.get_untracked().as_ref() == Some(&tab_id)
                {
                    card_tab.set(Some(tab_id));
                }
            });
        }
    };

    let leave_tab_hover = move |tab_id: SharedString| {
        if hovered_tab.get_untracked().as_ref() == Some(&tab_id) {
            hovered_tab.set(None);
        }
        hover_ticket.update(|n| *n += 1);
        let ticket = hover_ticket.get_untracked();
        set_timeout(Duration::from_millis(120), move || {
            if hover_ticket.get_untracked() == ticket
                && hovered_tab.get_untracked().is_none()
                && !card_over.get_untracked()
            {
                card_tab.set(None);
            }
        });
    };

    let tablist_label = move || {
        let l = labels();
        if p.panes.with(|all| all.len() > 1) {
            (l.pane_tabs)(p.number.get() as f64)
        } else {
            l.tabs
        }
    };

    let in_titlebar = move || p.appearance.get() == BrowserTabAppearance::Titlebar;
    let is_phone = move || idiom() == Idiom::Phone;

    let render_preview_card = {
        let tab_refs = tab_refs.clone();
        move || {
            let Some(tid) = card_tab.get() else {
                return view().hidden().into_element();
            };
            let Some(page) = p.pane.with(|pn| {
                pn.tabs
                    .iter()
                    .find(|t| t.id == tid)
                    .and_then(BrowserTab::current)
                    .cloned()
            }) else {
                return view().hidden().into_element();
            };
            let Some(anchor) = tab_refs.borrow().get(&tid).cloned() else {
                return view().hidden().into_element();
            };
            let location = page.location.clone().or_else(|| {
                if page.content.kind == BrowserContentKind::Web {
                    page.content.web.as_ref().map(|w| w.url.clone())
                } else {
                    None
                }
            });
            let preview_el = if let (Some(key), Some(renderer)) =
                (page.preview_key.as_ref(), untracked(|| p.render_part.get()))
            {
                let full = SharedString::from(format!("preview:{key}"));
                Some(renderer.render(full.to_string(), full).into_element())
            } else {
                page.preview.as_ref().and_then(|c| match c {
                    Content::Text(t) => Some(text(t.clone()).into_element()),
                    Content::Node(n) => Some(n.place().into_element()),
                    Content::None => None,
                })
            };

            overlay()
                .anchor(&anchor)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(6.0))
                .z_index(50)
                .on_mouse_enter(move |_: &MouseEvent| card_over.set(true))
                .on_mouse_leave(move |_: &MouseEvent| {
                    card_over.set(false);
                    if hovered_tab.get_untracked().is_none() {
                        card_tab.set(None);
                    }
                })
                .on_press_outside(move |_: &Point<Points>| close_card())
                .on_cancel(close_card)
                .child(
                    view()
                        .test_id("browser-tab-card")
                        .w_72()
                        .flex_col()
                        .gap_3()
                        .p_3()
                        .style_with(|s| {
                            s.rounded(px(number::radius_lg()))
                                .bg(color::popover())
                                .text_color(color::popover_foreground())
                                .border_1()
                                .border_color(color::border())
                                .shadow(shadow::FLOAT.layers())
                        })
                        .child(
                            view()
                                .min_w_0()
                                .flex_col()
                                .gap_0p5()
                                .child(
                                    text(page.title.clone())
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(|s| {
                                            s.text_size(px(number::text_sm())).line_height(
                                                LineHeight::Points(px(number::leading_sm())),
                                            )
                                        }),
                                )
                                .when_some(location, |el, loc| {
                                    el.child(text(loc).style_with(|s| {
                                        s.text_size(px(number::text_xs()))
                                            .line_height(LineHeight::Points(px(
                                                number::leading_xs(),
                                            )))
                                            .text_color(color::muted_foreground())
                                    }))
                                }),
                        )
                        .when_some(preview_el, |el, pv| el.child(pv)),
                )
                .into_element()
        }
    };

    view()
        .test_id("browser-bar")
        .when_some(bar, |v, el| v.element_ref(&el))
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .ps_2()
        .pe_3()
        .style_with(move |s| {
            if in_titlebar() {
                s.h_full().flex_1().min_w_0()
            } else {
                s.h_12()
            }
        })
        // Scrollable tablist.
        .child(
            scroll()
                .horizontal()
                .element_ref(&strip_ref)
                .test_id("browser-tab-scroll")
                .flex_shrink(1.0)
                .min_w_0()
                .on_layout(move |_: &Bounds<Points>| {
                    layout_tick.update(|n| *n += 1);
                })
                .style_with(move |s| {
                    if in_titlebar() {
                        s.h_full()
                    } else {
                        s.h_9()
                    }
                })
                .child(
                    view()
                        .element_ref(&tablist_ref)
                        .role(AccessibilityRole::Tablist)
                        .label(tablist_label)
                        .flex_row()
                        .items_center()
                        .on_layout(move |_: &Bounds<Points>| {
                            layout_tick.update(|n| *n += 1);
                        })
                        .style_with(move |s| {
                            if in_titlebar() {
                                s.h_full().gap_1()
                            } else {
                                s.h_9().gap_0p5().px_1()
                            }
                        })
                        .child(each(
                            move || p.pane.with(|pn| pn.tabs.clone()),
                            |t| t.id.clone(),
                            {
                                let tab_refs = tab_refs.clone();
                                move |tab_sig: ReadSignal<BrowserTab>, idx: ReadSignal<usize>| {
                                    let tab_id = untracked(|| tab_sig.with(|t| t.id.clone()));
                                    let tab_ref = drag.map_or_else(element_ref, |d| d.register(Region::Focus(tab_id.clone())));
                                    tab_refs.borrow_mut().insert(tab_id.clone(), tab_ref);
                                    {
                                        let tid_in = tab_id.clone();
                                        tab_ref.on_focus_in(move || {
                                            focused_tab.set(Some(tid_in.clone()));
                                        });
                                        let tid_out = tab_id.clone();
                                        tab_ref.on_focus_out(move || {
                                            if focused_tab.get_untracked().as_ref() == Some(&tid_out) {
                                                focused_tab.set(None);
                                            }
                                        });
                                    }

                                    let tid_cleanup = tab_id.clone();
                                    let refs_cleanup = tab_refs.clone();
                                    cleanup(move || {
                                        refs_cleanup.borrow_mut().remove(&tid_cleanup);
                                    });

                                    let is_active = {
                                        let tid = tab_id.clone();
                                        computed(move || {
                                            p.pane.with(|pn| pn.active.as_ref() == Some(&tid))
                                        })
                                    };
                                    let is_pinned = move || tab_sig.with(|t| t.pinned);
                                    let page_sig = computed(move || {
                                        tab_sig.with(|t| t.current().cloned().unwrap_or_default())
                                    });
                                    let is_start = move || {
                                        page_sig.with(|pg| pg.content.kind == BrowserContentKind::Start)
                                    };

                                    // Adjacent divider in titlebar mode: shown only when this tab is
                                    // unselected, is not last, and the next tab is also unselected.
                                    let show_divider = {
                                        let tid = tab_id.clone();
                                        computed(move || {
                                            if !in_titlebar() || is_active.get() {
                                                return false;
                                            }
                                            p.pane.with(|pn| {
                                                let i = idx.get();
                                                let Some(next) = pn.tabs.get(i + 1) else {
                                                    return false;
                                                };
                                                pn.active.as_ref() != Some(&tid)
                                                    && pn.active.as_ref() != Some(&next.id)
                                            })
                                        })
                                    };

                                    // Compute move-left / move-right / split actions dynamically.
                                    let compute_move_left = {
                                        let tid = tab_id.clone();
                                        move || -> Option<BrowserTabMove> {
                                            let all = p.panes.get();
                                            let pn = p.pane.get();
                                            let pi = all.iter().position(|x| x.id == pn.id)?;
                                            let ti = pn.tabs.iter().position(|t| t.id == tid)?;
                                            if ti > 0 {
                                                Some(BrowserTabMove {
                                                    tab: tid.clone(),
                                                    pane: pn.id,
                                                    index: ti - 1,
                                                })
                                            } else if pi > 0 {
                                                let prev = &all[pi - 1];
                                                Some(BrowserTabMove {
                                                    tab: tid.clone(),
                                                    pane: prev.id.clone(),
                                                    index: prev.tabs.len(),
                                                })
                                            } else {
                                                None
                                            }
                                        }
                                    };
                                    let compute_move_right = {
                                        let tid = tab_id.clone();
                                        move || -> Option<BrowserTabMove> {
                                            let all = p.panes.get();
                                            let pn = p.pane.get();
                                            let pi = all.iter().position(|x| x.id == pn.id)?;
                                            let ti = pn.tabs.iter().position(|t| t.id == tid)?;
                                            if ti + 1 < pn.tabs.len() {
                                                Some(BrowserTabMove {
                                                    tab: tid.clone(),
                                                    pane: pn.id,
                                                    index: ti + 2,
                                                })
                                            } else if pi + 1 < all.len() {
                                                let next = &all[pi + 1];
                                                Some(BrowserTabMove {
                                                    tab: tid.clone(),
                                                    pane: next.id.clone(),
                                                    index: 0,
                                                })
                                            } else {
                                                None
                                            }
                                        }
                                    };
                                    let can_split = move || p.pane.with(|pn| pn.tabs.len() > 1);

                                    let tid_drag = tab_id.clone();
                                    let card = drag.map(|d| d.register(Region::Tab(
                                        pane_for_tabs.clone(),
                                        tab_id.clone(),
                                    )));
                                    let tid_select = tab_id.clone();
                                    let tid_middle = tab_id.clone();
                                    // Whether the pointer came onto the tab with the middle
                                    // button already down: its press was elsewhere.
                                    let middle_from_elsewhere = Rc::new(Cell::new(false));
                                    let middle_enter = middle_from_elsewhere.clone();
                                    let tid_close_btn = tab_id.clone();
                                    let tid_hover_in = tab_id.clone();
                                    let tid_hover_out = tab_id.clone();
                                    let tid_test = format!("browser-tab:{tab_id}");
                                    let div_test = format!("browser-tab-divider:{tab_id}");

                                    let trigger = view()
                                        .flex_row()
                                        .items_center()
                                        .style_with(move |s| {
                                            if in_titlebar() {
                                                s.h_full()
                                            } else {
                                                s.h_8()
                                            }
                                        })
                                        .child(
                                            view()
                                                .test_id(&tid_test)
                                                .when_some(card, |v, el| v.element_ref(&el))
                                                .flex_row()
                                                .items_center()
                                                .on_mouse_enter(move |_: &MouseEvent| {
                                                    enter_tab_hover(
                                                        tid_hover_in.clone(),
                                                        is_start(),
                                                    );
                                                })
                                                .on_mouse_leave(move |_: &MouseEvent| {
                                                    leave_tab_hover(tid_hover_out.clone());
                                                })
                                                .style_with(move |s| {
                                                    let active = is_active.get();
                                                    let pinned = is_pinned();
                                                    let titlebar = in_titlebar();
                                                    let s = s.text_size(px(number::text_2sm()));
                                                    let s = if titlebar {
                                                        s.h_full().rounded(px(number::radius_lg()))
                                                    } else {
                                                        s.h_8().rounded(px(number::radius_lg()))
                                                    };
                                                    let s = if pinned {
                                                        s.w(Length::Auto).flex_shrink_0().pe_3()
                                                    } else {
                                                        s.min_w(px(112.0))
                                                            .max_w(px(if titlebar {
                                                                240.0
                                                            } else {
                                                                208.0
                                                            }))
                                                            .pe_1()
                                                    };
                                                    if titlebar {
                                                        if active {
                                                            s.bg(color::background())
                                                                .text_color(color::foreground())
                                                                .dark(|d| {
                                                                    d.bg(color::foreground()
                                                                        .opacity(0.15))
                                                                })
                                                        } else {
                                                            s.bg(AdaptiveColor::TRANSPARENT)
                                                                .text_color(
                                                                    color::foreground()
                                                                        .opacity(0.7),
                                                                )
                                                        }
                                                    } else if active {
                                                        s.bg(color::muted())
                                                            .text_color(color::foreground())
                                                    } else {
                                                        s.bg(AdaptiveColor::TRANSPARENT)
                                                            .text_color(color::muted_foreground())
                                                    }
                                                })
                                                .hover(move |s| {
                                                    s.style_with(move |s| {
                                                        if is_active.get() {
                                                            s
                                                        } else if in_titlebar() {
                                                            s.bg(color::foreground().opacity(0.05))
                                                        } else {
                                                            s.bg(color::muted().opacity(0.6))
                                                        }
                                                    })
                                                })
                                                .child(
                                                    view()
                                                        .element_ref(&tab_ref)
                                                        .when_some(drag, |v, d| {
                                                            v.claim_touches(TouchClaim::on_move().ask(move |r: &nsh_core::element::ClaimRequest| {
                                                                let delta = r.event.gesture.delta;
                                                                if delta.x.0.hypot(delta.y.0) >= 4.0 {
                                                                    r.claim();
                                                                }
                                                            }))
                                                            .keep_touches(true)
                                                            .on_responder_grant(move |e: &ResponderEvent| {
                                                                close_card();
                                                                d.start(tid_drag.clone(), e.page);
                                                            })
                                                            .on_responder_move(move |e: &ResponderEvent| d.update(e.page, false))
                                                            .on_responder_release(move |e: &ResponderEvent| d.update(e.page, true))
                                                            .on_responder_terminate(move |_: &ResponderEvent| d.cancel())
                                                        })
                                                        .role(AccessibilityRole::Tab)
                                                        .accessibility_state(move || {
                                                            AccessibilityState {
                                                                selected: is_active.get(),
                                                                ..Default::default()
                                                            }
                                                        })
                                                        .label(move || {
                                                            page_sig.with(tab_display_name)
                                                        })
                                                        .hint(move || {
                                                            if is_pinned() {
                                                                SharedString::from(
                                                                    "Control+Shift+PageUp Control+Shift+PageDown Control+\\",
                                                                )
                                                            } else {
                                                                SharedString::from(
                                                                    "Delete Control+Shift+PageUp Control+Shift+PageDown Control+\\",
                                                                )
                                                            }
                                                        })
                                                        .focusable(true)
                                                        .cursor(Cursor::Pointer)
                                                        .h_full()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap_2()
                                                        .ps_3()
                                                        .on_press_down(move |_: &PressEvent| {
                                                            close_card()
                                                        })
                                                        .on_press(move || {
                                                            close_card();
                                                            cx.emit(BrowserTabBarEvent::SelectTab(
                                                                tid_select.clone(),
                                                            ));
                                                        })
                                                        // A middle click closes an unpinned tab,
                                                        // as agentui's `onAuxClick` (button 1):
                                                        // pressed and released on the tab. nsh
                                                        // sends views no middle press, only its
                                                        // release where the pointer is
                                                        // (nsh-platform-macos-0.8.1
                                                        // src/input.rs:1177-1181, 3391-3411), and
                                                        // the button held on a drag's enter
                                                        // (src/input.rs:1145-1153, 3268-3279): a
                                                        // release after coming on with it down
                                                        // was pressed elsewhere and closes nothing.
                                                        .on_mouse_enter(move |e: &MouseEvent| {
                                                            middle_enter.set(
                                                                e.pressed_button
                                                                    == Some(MouseButton::Middle),
                                                            )
                                                        })
                                                        .on_mouse_up(move |e: &MouseEvent| {
                                                            if e.button == Some(MouseButton::Middle)
                                                                && !middle_from_elsewhere.replace(false)
                                                                && !is_pinned()
                                                            {
                                                                close_card();
                                                                cx.emit(BrowserTabBarEvent::CloseTab(
                                                                    tid_middle.clone(),
                                                                ));
                                                            }
                                                        })
                                                        // Page icon.
                                                        .child(dynamic(move || {
                                                            let pg = page_sig.get();
                                                            let rp = untracked(|| p.render_part.get());
                                                            view()
                                                                .flex_shrink_0()
                                                                .accessible(false)
                                                                .style_with(move |s| {
                                                                    if is_active.get() {
                                                                        s.text_color(
                                                                            color::foreground(),
                                                                        )
                                                                    } else {
                                                                        s.text_color(
                                                                            color::muted_foreground(),
                                                                        )
                                                                    }
                                                                })
                                                                .child(render_page_icon(
                                                                    &pg, 16.0, rp,
                                                                ))
                                                                .into_element()
                                                        }))
                                                        // Truncated title.
                                                        .child(
                                                            text(move || {
                                                                page_sig.with(|pg| pg.title.clone())
                                                            })
                                                            .flex_shrink(1.0)
                                                            .min_w_0()
                                                            .number_of_lines(1),
                                                        )
                                                        // Optional count badge.
                                                        .child(when(
                                                            move || {
                                                                page_sig
                                                                    .with(|pg| pg.count.is_some())
                                                            },
                                                            move || {
                                                                text(move || {
                                                                    page_sig.with(|pg| {
                                                                        pg.count
                                                                            .map(|c| {
                                                                                SharedString::from(
                                                                                    (c as i64)
                                                                                        .to_string(),
                                                                                )
                                                                            })
                                                                            .unwrap_or_default()
                                                                    })
                                                                })
                                                                .tabular_nums()
                                                                .flex_shrink_0()
                                                                .style_with(|s| {
                                                                    s.text_size(px(
                                                                        number::text_2xs(),
                                                                    ))
                                                                    .text_color(
                                                                        color::subtle_foreground(),
                                                                    )
                                                                })
                                                            },
                                                        )),
                                                )
                                                // Close button (sibling after role:tab so its
                                                // phone hit_slop sits above the tab label).
                                                .child(when(
                                                    move || !is_pinned(),
                                                    move || {
                                                        let tid = tid_close_btn.clone();
                                                        let close_label = move || {
                                                            let l = labels();
                                                            let title = page_sig
                                                                .with(|pg| pg.title.clone());
                                                            SharedString::from(format!(
                                                                "{} {title}",
                                                                l.close_tab
                                                            ))
                                                        };
                                                        nsh_base::button()
                                                            .accessibility_label(close_label)
                                                            .hit_slop(EdgeInsets::all(px(
                                                                if is_phone() { 14.0 } else { 0.0 },
                                                            )))
                                                            .on_press(move || {
                                                                close_card();
                                                                cx.emit(
                                                                    BrowserTabBarEvent::CloseTab(
                                                                        tid.clone(),
                                                                    ),
                                                                );
                                                            })
                                                            .size_5()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded_full()
                                                            .cursor(Cursor::Pointer)
                                                            .style_with(|s| {
                                                                s.text_color(
                                                                    color::muted_foreground(),
                                                                )
                                                            })
                                                            .hover(|s| {
                                                                s.style_with(|s| {
                                                                    s.bg(color::foreground()
                                                                        .opacity(0.1))
                                                                        .text_color(
                                                                            color::foreground(),
                                                                        )
                                                                })
                                                            })
                                                            .child(
                                                                glyph_stroked(
                                                                    || IconName::Cancel01,
                                                                    None,
                                                                    "2",
                                                                )
                                                                .size(px(14.0))
                                                                .accessible(false),
                                                            )
                                                    },
                                                )),
                                        )
                                        // Titlebar divider between adjacent unselected tabs.
                                        .child(when(
                                            move || show_divider.get(),
                                            move || {
                                                view()
                                                    .test_id(&div_test)
                                                    .pointer_events(PointerEvents::None)
                                                    .accessible(false)
                                                    .w(px(1.0))
                                                    .h_4()
                                                    .flex_shrink_0()
                                                    .style_with(|s| s.bg(color::border()))
                                            },
                                        ));

                                    // Context menu over each tab (`#[prop(lazy)]` children).
                                    let tid_menu_close = tab_id.clone();
                                    let tid_menu_split = tab_id.clone();
                                    let menu_move_left = compute_move_left.clone();
                                    let menu_move_right = compute_move_right.clone();

                                    context_menu()
                                        .on_open_change(move |open: &bool| {
                                            if *open {
                                                close_card();
                                            }
                                        })
                                        .trigger(trigger)
                                        .child(
                                            context_menu_label()
                                                .child(text(move || {
                                                    page_sig.with(|pg| pg.title.clone())
                                                })),
                                        )
                                        .child(
                                            context_menu_item()
                                                .disabled({
                                                    let f = menu_move_left.clone();
                                                    move || f().is_none()
                                                })
                                                .accessibility_label(move || Some(labels().move_left))
                                                .on_press(move || {
                                                    if let Some(m) = menu_move_left() {
                                                        move_command(m);
                                                    }
                                                })
                                                .child(text(move || labels().move_left))
                                                .child(
                                                    context_menu_shortcut()
                                                        .child(text("Ctrl+Shift+PgUp")),
                                                ),
                                        )
                                        .child(
                                            context_menu_item()
                                                .disabled({
                                                    let f = menu_move_right.clone();
                                                    move || f().is_none()
                                                })
                                                .accessibility_label(move || Some(labels().move_right))
                                                .on_press(move || {
                                                    if let Some(m) = menu_move_right() {
                                                        move_command(m);
                                                    }
                                                })
                                                .child(text(move || labels().move_right))
                                                .child(
                                                    context_menu_shortcut()
                                                        .child(text("Ctrl+Shift+PgDn")),
                                                ),
                                        )
                                        .child(
                                            context_menu_item()
                                                .disabled(move || !can_split())
                                                .accessibility_label(move || Some(labels().split))
                                                .on_press(move || {
                                                    split_command(tid_menu_split.clone());
                                                })
                                                .child(text(move || labels().split))
                                                .child(
                                                    context_menu_shortcut().child(text("Ctrl+\\")),
                                                ),
                                        )
                                        .child(each(
                                            move || {
                                                let current = p.pane.with(|pn|pn.id.clone());
                                                p.panes.with(|all| all.iter().enumerate()
                                                    .filter(|(_,other)| other.id != current)
                                                    .map(|(i,other)| (i+1,other.id.clone(),other.tabs.len()))
                                                    .collect::<Vec<_>>())
                                            },
                                            |(_,id,_)| id.clone(),
                                            {
                                                let tid = tab_id.clone();
                                                move |dest: ReadSignal<(usize,SharedString,usize)>, _| {
                                                    let tid = tid.clone();
                                                    let label = move || (labels().move_to_pane)(dest.with(|d|d.0) as f64);
                                                    context_menu_item()
                                                        .accessibility_label(move || Some(label()))
                                                        .on_press(move || {
                                                            let (_,pane,index) = dest.get_untracked();
                                                            move_command(BrowserTabMove { tab:tid.clone(),pane,index });
                                                        })
                                                        .child(text(label))
                                                }
                                            },
                                        ))
                                        .child(when(
                                            move || !is_pinned(),
                                            move || {
                                                let tid = tid_menu_close.clone();
                                                let close_item_label = move || {
                                                    let l = labels();
                                                    let title =
                                                        page_sig.with(|pg| pg.title.clone());
                                                    SharedString::from(format!(
                                                        "{} {title}",
                                                        l.close_tab
                                                    ))
                                                };
                                                view()
                                                    .child(context_menu_separator())
                                                    .child(
                                                        context_menu_item()
                                                            .accessibility_label(close_item_label)
                                                            .on_press(move || {
                                                                cx.emit(
                                                                    BrowserTabBarEvent::CloseTab(
                                                                        tid.clone(),
                                                                    ),
                                                                )
                                                            })
                                                            .child(text(move || labels().close_tab))
                                                            .child(
                                                                context_menu_shortcut()
                                                                    .child(text("Del")),
                                                            ),
                                                    )
                                            },
                                        ))
                                }
                            },
                        )),
                ),
        )
        // "+" New tab button.
        .child(when(
            move || p.has_new_tab.get(),
            move || {
                browser_toolbar_button()
                    .label(move || labels().new_tab)
                    .on_press(move || cx.emit(BrowserTabBarEvent::NewTab))
                    .flex_shrink_0()
                    .child(
                        glyph_stroked(|| IconName::Add01, None, "2")
                            .size(px(16.0))
                            .accessible(false),
                    )
            },
        ))
        // Trailing PaneSwitcher (when narrow stacked) + caller actions.
        .child(
            view()
                .ms(Length::Auto)
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap_1()
                .child(when(
                    move || p.stacked.get() && p.panes.with(|all| all.len() > 1),
                    move || {
                        pane_switcher()
                            .panes(move || p.panes.get())
                            .shown_id(move || p.pane.with(|pn| pn.id.clone()))
                            .number(move || p.number.get())
                            .labels(move || p.labels.get())
                            .on_focus_pane(move |id: &SharedString| {
                                cx.emit(BrowserTabBarEvent::FocusPane(id.clone()))
                            })
                    },
                ))
                .child(crate::node::place(p.actions, p.slot_nodes, "actions")),
        )
        .when_some(drag, |v,d| v.child(d.overlay(pane,true)))
        // Shared hover preview overlay.
        .child(dynamic(render_preview_card))
}

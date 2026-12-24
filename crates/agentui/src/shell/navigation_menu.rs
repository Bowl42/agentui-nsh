//! Shared popup coordination for [`crate::ui::NavigationMenu`] over
//! [`nsh_base::popover`]:
//! - Uses `nsh_base::popover()` so triggers join `NavigationMenuList`
//!   (`Toolbar`)'s roving focus bar via `bar_trigger` while popup panel links
//!   leave the bar via `leave_bar` and stay focusable stops of their own.
//! - Only one item's panel is open at a time (opening another closes the
//!   previous one immediately, without a 50 ms gap or overlap).
//! - Switching between triggers while a panel is already open is instant
//!   (`0 ms` hover delay) and records the activation direction (`-1` or `+1`).
//! - Pressing Escape closes the panel and returns focus to its trigger;
//!   pressing a [`crate::ui::NavigationMenuLink`] closes the active menu.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use nsh_base::{OpenChangeReason, PopoverEvent};
use nsh_core::prelude::*;

use crate::popup::Popup;

/// Default hover open/close delay (agentui / base-ui's 50 ms).
const DELAY: Duration = Duration::from_millis(50);

struct Shared {
    next_id: usize,
    items: Vec<(usize, Popup)>,
}

/// Context provided by `NavigationMenu` and joined by each
/// `NavigationMenuContent` so all items behave as one shared popup.
#[derive(Clone, Copy)]
pub struct NavMenuState {
    active: Signal<Option<usize>>,
    trigger: Signal<Option<ElementRef>>,
    layout: Signal<u64>,
    direction: Signal<i8>,
    shared: Stored<Rc<RefCell<Shared>>>,
}

/// Provides a [`NavMenuState`] in the current `NavigationMenu`.
pub fn provide() -> NavMenuState {
    let state = NavMenuState {
        active: signal(None),
        trigger: signal(None),
        layout: signal(0),
        direction: signal(0),
        shared: stored(Rc::new(RefCell::new(Shared {
            next_id: 0,
            items: Vec::new(),
        }))),
    };
    provide_context(state);
    state
}

/// Builder passed to generated `NavigationMenuContent` panel closures so
/// generated placement/align/offset and styled content wire straight into
/// [`nsh_base::popover`].
pub struct NavMenuPanel {
    placement: Signal<Placement>,
    align: Signal<Align>,
    offset: Signal<Points>,
    child: Option<AnyElement>,
}

impl NavMenuPanel {
    /// Sets the popup's placement side reactively.
    pub fn placement(self, f: impl Fn() -> Placement + 'static) -> Self {
        let sig = self.placement;
        sig.set(untracked(&f));
        effect(move || {
            let v = f();
            if sig.get_untracked() != v {
                sig.set(v);
            }
        });
        self
    }

    /// Sets the popup's alignment along its side reactively.
    pub fn align(self, f: impl Fn() -> Align + 'static) -> Self {
        let sig = self.align;
        sig.set(untracked(&f));
        effect(move || {
            let v = f();
            if sig.get_untracked() != v {
                sig.set(v);
            }
        });
        self
    }

    /// Sets the popup's offset from its trigger reactively.
    pub fn offset(self, f: impl Fn() -> Points + 'static) -> Self {
        let sig = self.offset;
        sig.set(untracked(&f));
        effect(move || {
            let v = f();
            if sig.get_untracked() != v {
                sig.set(v);
            }
        });
        self
    }

    /// Accepted for generated overlay compatibility (handled by `nsh_base::popover`).
    pub fn z_index(self, _z: i32) -> Self {
        self
    }

    /// Accepted for generated overlay compatibility (handled by `nsh_base::popover`).
    pub fn max_w(self, _f: impl Fn() -> Points + 'static) -> Self {
        self
    }

    /// Accepted for generated overlay compatibility (handled by `nsh_base::popover`).
    pub fn transition_all(self) -> Self {
        self
    }

    /// Sets the panel's rendered card element.
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.child = Some(el.into_element());
        self
    }
}

/// Renders one `NavigationMenuContent` on [`nsh_base::popover`] coordinated
/// through its enclosing [`NavMenuState`].
pub fn content(
    popup: Popup,
    trigger: Prop<Option<Slot>>,
    opened: impl Fn() + 'static,
    build: impl Fn(NavMenuPanel) -> NavMenuPanel + 'static,
) -> AnyElement {
    join(popup);
    let desktop = crate::platform::is_desktop();
    let placement = signal(Placement::Bottom);
    let align = signal(Align::Start);
    let offset = signal(px(8.0));
    let trigger_ref = element_ref();
    let menu = use_context::<NavMenuState>();
    if let Some(menu) = menu {
        effect(move || {
            if popup.is_open() {
                menu.trigger.set(Some(trigger_ref));
                // Closing and unmounting both release this trigger. A sibling may
                // already own the indicator by the time the old panel leaves.
                cleanup(move || {
                    if menu.trigger.try_get() == Some(Some(trigger_ref)) {
                        menu.trigger.try_set(None);
                    }
                });
            }
        });
    }
    let restore = Rc::new(Cell::new(false));
    let restore_change = restore.clone();
    let restore_press = restore.clone();
    let restore_close = restore;
    let build = Rc::new(build);

    nsh_base::popover()
        .open(move || Some(popup.is_open()))
        .placement(move || placement.get())
        .align(move || align.get())
        .offset(move || offset.get())
        .popup_class(Some(SharedString::from("z-50 transition-all")))
        .on_open_change(move |e: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, reason) = e {
                match reason {
                    OpenChangeReason::Cancel => {
                        restore_change.set(true);
                        popup.set_open(false);
                    }
                    OpenChangeReason::PressOutside => {
                        restore_change.set(false);
                        popup.close_outside();
                    }
                    OpenChangeReason::TriggerPress => {
                        // Handled directly on the trigger below (avoiding double-Place).
                    }
                    _ => {
                        restore_change.set(false);
                        popup.set_open(*next);
                    }
                }
            }
        })
        .on_open(opened)
        .on_close(move || {
            if restore_close.replace(false) {
                trigger_ref.focus();
            }
        })
        .on_position(move |e: &PopoverEvent| {
            if let PopoverEvent::Position(_, _, available) = e {
                popup.set_available(Some(*available));
            }
        })
        .trigger(trigger.place(move |e| {
            let restore_press = restore_press.clone();
            let e = e
                .element_ref(&trigger_ref)
                .on_layout(move |_: &Bounds<Points>| {
                    if let Some(menu) = menu
                        && popup.is_open()
                    {
                        menu.layout.update(|version| *version += 1);
                    }
                })
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(popup.is_open()),
                    has_popup: true,
                    ..AccessibilityState::default()
                })
                .on_press(move || {
                    restore_press.set(false);
                    popup.set_open(!popup.is_open());
                });
            if desktop {
                e.on_mouse_enter(move |_: &MouseEvent| popup.hover(false, true))
                    .on_mouse_leave(move |_: &MouseEvent| popup.hover(false, false))
            } else {
                e
            }
        }))
        .child(dynamic(move || {
            let popup = popup.showing();
            let panel = build(NavMenuPanel {
                placement,
                align,
                offset,
                child: None,
            });
            panel.child.map(|c| {
                view()
                    .when(desktop, |v| {
                        v.on_mouse_enter(move |_: &MouseEvent| popup.hover(true, true))
                            .on_mouse_leave(move |_: &MouseEvent| popup.hover(true, false))
                    })
                    .child(c)
                    .into_element()
            })
        }))
        .into_element()
}

pub(crate) fn indicator(marker: View) -> View {
    let Some(menu) = use_context::<NavMenuState>() else {
        return marker.hidden();
    };
    let node = element_ref();
    let bounds = signal(None::<(Points, Points)>);
    effect(move || {
        let version = menu.layout.get();
        let Some(target) = menu.trigger.get() else {
            bounds.set(None);
            return;
        };
        spawn(async move {
            let trigger = target.measure();
            let marker = node.measure();
            let Some(trigger) = trigger.await else {
                return;
            };
            let Some(marker) = marker.await else {
                return;
            };
            if menu.trigger.get_untracked() == Some(target)
                && menu.layout.get_untracked() == version
            {
                let parent = marker.page.x - marker.frame.origin.x;
                bounds.set(Some((trigger.page.x - parent, trigger.frame.size.width)));
            }
        });
    });
    marker
        .accessible(false)
        .absolute()
        .element_ref(&node)
        .pointer_events(PointerEvents::None)
        .style_with(move |style| match bounds.get() {
            Some((left, width)) => style.left(left).w(width),
            None => style.left(px(0.0)).w(px(0.0)).opacity(0.0),
        })
}

fn join(popup: Popup) {
    let Some(state) = use_context::<NavMenuState>() else {
        return;
    };
    let id = state.shared.with(|s| {
        let mut s = s.borrow_mut();
        let id = s.next_id;
        s.next_id += 1;
        s.items.push((id, popup));
        id
    });
    cleanup(move || {
        state.shared.with(|s| {
            s.borrow_mut().items.retain(|(k, _)| *k != id);
        });
        if state.active.get_untracked() == Some(id) {
            let _ = state.active.try_set(None);
        }
    });

    // When this item opens, close any other open sibling immediately and record
    // the activation direction for directional entry.
    effect(move || {
        let open = popup.is_open();
        let prev = state.active.get_untracked();
        if open {
            if prev != Some(id) {
                if let Some(p) = prev {
                    state.direction.set(if id > p { 1 } else { -1 });
                } else {
                    state.direction.set(0);
                }
                state.active.set(Some(id));
                let others: Vec<Popup> = state.shared.with(|s| {
                    s.borrow()
                        .items
                        .iter()
                        .filter(|(k, _)| *k != id)
                        .map(|(_, p)| *p)
                        .collect()
                });
                for other in others {
                    if other.is_open() {
                        other.set_open(false);
                    }
                }
            }
        } else if prev == Some(id) {
            state.active.set(None);
        }
    });

    // Instant switching (0 ms delay) while any panel in the bar is open;
    // restore 50 ms delay once all panels close.
    effect(move || {
        let any_open = state.active.get().is_some();
        popup.set_delay(if any_open { Duration::ZERO } else { DELAY });
    });
}

/// Closes whichever panel is currently open in the enclosing `NavigationMenu`
/// (called when a [`crate::ui::NavigationMenuLink`] is chosen).
pub fn close_active() {
    let Some(state) = use_context::<NavMenuState>() else {
        return;
    };
    let Some(active) = state.active.get_untracked() else {
        return;
    };
    let target = state.shared.with(|s| {
        s.borrow()
            .items
            .iter()
            .find(|(k, _)| *k == active)
            .map(|(_, p)| *p)
    });
    if let Some(popup) = target {
        popup.set_open(false);
    }
}

/// Returns the activation direction (`-1` from start, `+1` from end, `0` initial)
/// of the enclosing `NavigationMenu`, for directional panel animation.
pub fn direction() -> i8 {
    use_context::<NavMenuState>().map_or(0, |s| s.direction.get())
}

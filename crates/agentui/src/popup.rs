//! base-ui's popups (Popover, PreviewCard, Menu) on nsh's anchored
//! overlay: the Root owns the open state (controlled or its own, as
//! base-ui's `open`/`defaultOpen`/`onOpenChange`) and the anchor; the
//! Trigger is the single press (or hover) target, the element base-ui
//! renders (its `render` element, else a button) carrying the anchor and
//! the toggle; the Positioner is an overlay shown while open, placed
//! against the anchor, closing on a press outside and on Escape.
//!
//! A Popover's Popup is a dialog named by its Title and described by its
//! Description (base-ui's `aria-labelledby`/`aria-describedby`); the
//! keyboard focus in it goes back to the trigger as it closes (not after a
//! press outside, which put the focus where it pressed), as nsh-base's
//! Popover does. On a phone a popup with `sheet` is nsh-base's bottom
//! Sheet (agentui's phone sheet: across the screen, over a scrim, a handle
//! to swipe it down by), not anchored to its trigger.
//!
//! A Dialog (AlertDialog) is base-ui's Portal, Backdrop and Popup on
//! nsh-base's dialog layer ([`modal`]): presented while open, its popup
//! placed in the window as agentui's classes place it ([`ModalPlace`]),
//! named by its Title and described by its Description, closed by Escape
//! and (not an alert dialog) a press on its backdrop; the layer keeps the
//! keyboard focus and screen readers in it and gives the focus back as it
//! goes.
//!
//! A menu is held by its trigger ([`held_menu`]): no Root context, and
//! nsh-base's menu made only while open; a submenu keeps its parts.
//!
//! The generated components call this module; apps do not need to.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use nsh_core::{
    ModalAnimation,
    element::{Idiom, StyleRefinement},
    prelude::*,
};

use crate::platform::{idiom, is_desktop};
use crate::scroll::scroll;
use nsh_core::keymap::{OverFocused, When};

/// What a popup's parts share (the Root provides it). Each kind makes only
/// the cells it uses: a popover none of a hover card's or a submenu's.
#[derive(Clone, Copy)]
pub struct Popup {
    /// The trigger: the overlay is placed against it.
    pub anchor: ElementRef,
    open: Memo<bool>,
    /// How a change is asked for, and whether the last close came from a
    /// press outside (the focus stays where it pressed).
    state: Stored<State>,
    /// What its shown parts share: from the start for a Root's parts, made
    /// in its overlay's region for a held popup.
    shown: Option<Shown>,
    /// A hover card's delays and pointer (base-ui's PreviewCard).
    hover: Option<Stored<Hover>>,
    /// A submenu's row (its Trigger's), for its Content.
    sub_row: Option<Signal<Option<SubRow>>>,
}

/// What a popup's shown parts share.
#[derive(Clone, Copy)]
struct Shown {
    /// The popup element (base-ui's Popup): where the keyboard focus is
    /// watched, to give it back to the trigger.
    popup: ElementRef,
    /// What its Title and Description say (its dialog's name and description).
    naming: Signal<(Option<SharedString>, Option<SharedString>)>,
    /// The room on the side it went on (base-ui's `--available-width`/`--available-height`).
    available: Signal<Option<Size<Points>>>,
}

impl Shown {
    fn new() -> Self {
        Shown {
            popup: element_ref(),
            naming: signal((None, None)),
            available: signal(None),
        }
    }
}

struct State {
    request: Rc<dyn Fn(bool)>,
    closed_outside: bool,
}

/// A hover-opened popup's delays (its Trigger's `delay`, `closeDelay`),
/// where the pointer is (the trigger, the card) and its pending open or
/// close.
struct Hover {
    delay: Duration,
    close_delay: Duration,
    over: (bool, bool),
    opening: Option<Spawned<()>>,
    closing: Option<Spawned<()>>,
}

impl Hover {
    fn over_either(&self) -> bool {
        self.over.0 || self.over.1
    }
}

/// Which parts a popup has beyond a popover's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    Hover,
    Sub,
}

/// What names or describes a popup's dialog (base-ui's Title, Description).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Naming {
    /// The Title: the dialog's name.
    Title,
    /// The Description: what screen readers read after the name.
    Description,
}

impl Popup {
    /// A Root: open while `open` says so, else its own state from
    /// `default_open`; `change` hears each change asked for.
    pub fn root(
        open: impl Fn() -> Option<bool> + 'static,
        default_open: bool,
        change: impl Fn(bool) + 'static,
    ) -> Self {
        Self::make(open, default_open, change, Kind::Plain)
    }

    /// A hover card's Root (base-ui's PreviewCard): a [`Self::root`] that
    /// opens on the pointer's rest and keeps its delays.
    pub fn hover_root(
        open: impl Fn() -> Option<bool> + 'static,
        default_open: bool,
        change: impl Fn(bool) + 'static,
    ) -> Self {
        Self::make(open, default_open, change, Kind::Hover)
    }

    /// A menu's Root (base-ui's Menu, SubmenuRoot): a [`Self::root`] whose
    /// submenu Trigger's row its Content shows.
    pub fn sub_root(
        open: impl Fn() -> Option<bool> + 'static,
        default_open: bool,
        change: impl Fn(bool) + 'static,
    ) -> Self {
        Self::make(open, default_open, change, Kind::Sub)
    }

    /// A popup held by its trigger (api.json `held: "popup"`): a
    /// [`Self::root`] (a hover card's with `hover`) whose parts are all
    /// made while it is shown, so it provides itself only there (its
    /// overlay's region), not to every closed instance.
    pub fn held(
        open: impl Fn() -> Option<bool> + 'static,
        default_open: bool,
        change: impl Fn(bool) + 'static,
        hover: bool,
    ) -> Self {
        Self::new(
            open,
            default_open,
            change,
            if hover { Kind::Hover } else { Kind::Plain },
        )
    }

    fn make(
        open: impl Fn() -> Option<bool> + 'static,
        default_open: bool,
        change: impl Fn(bool) + 'static,
        kind: Kind,
    ) -> Self {
        let mut popup = Self::new(open, default_open, change, kind);
        popup.shown = Some(Shown::new());
        provide_context(popup);
        popup
    }

    /// The popup as its shown parts see it, provided to them: a held
    /// popup's shared cells are made here, in its overlay's region.
    pub(crate) fn showing(mut self) -> Self {
        if self.shown.is_none() {
            self.shown = Some(Shown::new());
        }
        provide_context(self);
        self
    }

    pub(crate) fn set_available(&self, available: Option<Size<Points>>) {
        if let Some(shown) = self.shown {
            shown.available.set(available);
        }
    }

    fn shown(&self) -> Shown {
        self.shown
            .expect("a popup's shown parts are made where it is shown")
    }

    fn new(
        open: impl Fn() -> Option<bool> + 'static,
        default_open: bool,
        change: impl Fn(bool) + 'static,
        kind: Kind,
    ) -> Self {
        let own = signal(default_open);
        let open = computed(move || open().unwrap_or_else(|| own.get()));
        track_inner_popup(open);
        Popup {
            anchor: element_ref(),
            open,
            state: stored(State {
                request: Rc::new(move |v: bool| {
                    own.set(v);
                    change(v);
                }),
                closed_outside: false,
            }),
            shown: None,
            hover: matches!(kind, Kind::Hover | Kind::Sub).then(|| {
                stored(Hover {
                    delay: Duration::from_millis(600),
                    close_delay: Duration::from_millis(300),
                    over: (false, false),
                    opening: None,
                    closing: None,
                })
            }),
            sub_row: (kind == Kind::Sub).then(|| signal(None)),
        }
    }

    /// The Root around a part, if any.
    pub fn current() -> Option<Self> {
        use_context::<Self>()
    }

    /// Whether it is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Asks to open or close it (nothing when it already is).
    pub fn set_open(&self, open: bool) {
        self.stop();
        if self.open.get_untracked() != open {
            let request = self.state.with(|s| {
                if open {
                    s.closed_outside = false;
                }
                s.request.clone()
            });
            request(open);
        }
    }

    /// The delay before a hover opens it (zero for a press-opened popup).
    pub fn delay(&self) -> Duration {
        self.hover.map_or(Duration::ZERO, |h| h.with(|h| h.delay))
    }

    /// Sets the delay before a hover opens it (a Trigger's `delay`).
    pub fn set_delay(&self, delay: Duration) {
        if let Some(h) = self.hover {
            h.with(|h| h.delay = delay);
        }
    }

    /// Sets how long it stays once the pointer left the trigger and the
    /// card (a Trigger's `closeDelay`): time to move from one to the other.
    pub fn set_close_delay(&self, delay: Duration) {
        if let Some(h) = self.hover {
            h.with(|h| h.close_delay = delay);
        }
    }

    /// Its dialog's name (its Title's text).
    pub fn title(&self) -> Option<SharedString> {
        self.shown.and_then(|s| s.naming.with(|n| n.0.clone()))
    }

    /// Its dialog's description (its Description's text).
    pub fn description(&self) -> Option<SharedString> {
        self.shown.and_then(|s| s.naming.with(|n| n.1.clone()))
    }

    /// Whether the last close came from a press outside.
    pub fn closed_outside(&self) -> bool {
        self.state.with(|s| s.closed_outside)
    }

    /// Closes it after a press outside: the focus stays where it pressed.
    pub(crate) fn close_outside(&self) {
        if self.open.get_untracked() {
            self.state.with(|s| s.closed_outside = true);
            self.set_open(false);
        }
    }

    /// Whether the pointer is on the trigger or the card (a hover card's).
    fn pointer_over(&self) -> bool {
        self.hover.is_some_and(|h| h.with(|h| h.over_either()))
    }

    fn stop(&self) {
        if let Some(hover) = self.hover {
            let (opening, closing) = hover.with(|h| (h.opening.take(), h.closing.take()));
            if let Some(task) = opening {
                task.cancel();
            }
            if let Some(task) = closing {
                task.cancel();
            }
        }
    }

    /// A hover popup opens (closes) after its delay, unless something else
    /// happens first; closing waits for the pointer to be off both parts.
    fn after_delay(self, next: bool) {
        let Some(hover) = self.hover else {
            return;
        };
        self.stop();
        if self.open.get_untracked() == next {
            return;
        }
        let delay = hover.with(|h| if next { h.delay } else { h.close_delay });
        let fire = move || {
            hover.with(|h| {
                if next {
                    h.opening = None;
                } else {
                    h.closing = None;
                }
            });
            if !next && self.pointer_over() {
                return;
            }
            self.set_open(next);
        };
        if delay.is_zero() {
            fire();
            return;
        }
        let task = set_timeout(delay, fire);
        hover.with(|h| {
            if next {
                h.opening = Some(task);
            } else {
                h.closing = Some(task);
            }
        });
    }

    // A card dismissed under the pointer gets no mouse-leave event.
    fn clear_hover_on_unmount(self) {
        if let Some(hover) = self.hover {
            cleanup(move || Self::clear_card_hover(hover));
        }
    }

    fn clear_card_hover(hover: Stored<Hover>) {
        let _ = hover.try_with(|h| h.over.1 = false);
    }

    /// The pointer came onto (left) the trigger (`card` false) or the card.
    pub(crate) fn hover(self, card: bool, on: bool) {
        let Some(hover) = self.hover else {
            return;
        };
        hover.with(|h| {
            if card {
                h.over.1 = on;
            } else {
                h.over.0 = on;
            }
        });
        if on {
            // On the card in time: it stays open.
            if card {
                if self.open.get_untracked() {
                    self.stop();
                }
            } else {
                self.after_delay(true);
            }
        } else if !self.pointer_over() {
            self.after_delay(false);
        }
    }
}

/// No limit yet: the room is known once the overlay is placed.
const ROOM: f32 = 100_000.0;

/// The room on the side the current popup went on, across (base-ui's
/// `--available-width`): a popup's `max-w-(--available-width)`.
pub fn available_width() -> impl Fn() -> Points + Copy + 'static {
    let popup = Popup::current();
    move || {
        Points(
            popup
                .and_then(|p| p.shown.and_then(|s| s.available.get()))
                .map_or(ROOM, |s| s.width.0),
        )
    }
}

/// The room on the side the current popup went on, along (base-ui's
/// `--available-height`): a popup's `max-h-(--available-height)`.
pub fn available_height() -> impl Fn() -> Points + Copy + 'static {
    let popup = Popup::current();
    move || {
        Points(
            popup
                .and_then(|p| p.shown.and_then(|s| s.available.get()))
                .map_or(ROOM, |s| s.height.0),
        )
    }
}

/// Registers what a Title (Description) says as its popup's dialog name
/// (description) while it is shown.
pub fn naming(kind: Naming, text: impl Fn() -> Option<SharedString> + 'static) {
    let Some(popup) = Popup::current() else {
        return;
    };
    let Some(shown) = popup.shown else {
        return;
    };
    let naming = shown.naming;
    // The popup's cells may go first (its region): then there is nothing to set.
    let set = move |v: Option<SharedString>| {
        if let Some(mut n) = naming.try_get() {
            match kind {
                Naming::Title => n.0 = v,
                Naming::Description => n.1 = v,
            }
            naming.try_set(n);
        }
    };
    effect(move || set(text()));
    cleanup(move || set(None));
}

/// The parts of a popup an element can be.
pub trait PopupParts: Accessible {
    /// A Dialog's Popup: the element whose focus the dialog layer keeps
    /// (its name and description are the layer's, a dialog's).
    fn popup_modal(self) -> Self {
        match Popup::current().and_then(|p| p.shown) {
            Some(shown) => self.element_ref(&shown.popup),
            None => self,
        }
    }

    /// A Popover's Popup: a dialog named by its Title and described by its
    /// Description, the element whose focus goes back to the trigger.
    fn popup_dialog(self) -> Self {
        let el = self.role(AccessibilityRole::Dialog);
        let Some(popup) = Popup::current() else {
            return el;
        };
        let Some(shown) = popup.shown else {
            return el;
        };
        el.element_ref(&shown.popup)
            .optional_label(move || popup.title())
            .optional_accessibility_description(move || popup.description())
    }
}

impl<E: Accessible> PopupParts for E {}

/// Bound the initial Tab search to this popover. If it has no controls,
/// the last stop focuses the dialog itself.
pub(crate) fn popover_focus_end() -> View {
    let Some(popup) = Popup::current().filter(|_| is_desktop()) else {
        return view().hidden();
    };
    let root = popup.shown().popup;
    let pending = signal(true);
    root.on_focus_in(move || pending.set(false));
    // Run in the same commit as the Open listener. With no subtree to
    // skip, focus_past yields to a Rust listener's explicit focus command.
    // A JS listener's later answer can then move focus without a second
    // fallback overriding it.
    after_answer(move || {
        if root.node().is_some() && pending.get_untracked() {
            root.focus_past(element_ref(), true);
        }
    });
    // macOS requires nonempty bounds and a targetable view for keyboard
    // focus. BoxNone passes clicks through while keeping this stop eligible.
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .accessible(false)
        .focusable(move || pending.get())
        .on_focus(move || root.focus())
}

/// The Trigger: the `render` element (base-ui's render composition) or,
/// without one, a button holding `children`, carrying the anchor, the
/// expanded state and the toggle. A hover trigger (`hover`) opens its
/// popup once the pointer rested on it for its delay, and closes it its
/// close delay after the pointer left it and the card (on phones and
/// tablets, which have no pointer to rest, a press toggles it). Outside a
/// Root it is that element alone.
pub fn trigger(
    popup: Option<Popup>,
    render: Prop<Option<Slot>>,
    children: Prop<Children>,
    hover: bool,
) -> AnyElement {
    let Some(popup) = popup else {
        return when(
            move || render.with(Option::is_some),
            move || render.place(|e| e),
        )
        .otherwise(move || nsh_base::button().child(children))
        .into_element();
    };
    let (state, toggle, enter, leave) = trigger_parts(popup, hover, false);
    let pointer = hover && is_desktop();
    when(
        move || render.with(Option::is_some),
        move || place_trigger(popup, render, (state, toggle, enter, leave)),
    )
    .otherwise(move || {
        nsh_base::button()
            .element_ref(&popup.anchor)
            .expanded(move || (!pointer).then(|| popup.is_open()))
            .has_popup(!pointer)
            .on_press(toggle)
            .on_mouse_enter(enter)
            .on_mouse_leave(leave)
            .child(children)
    })
    .into_element()
}

/// The trigger a held popup places (the TSX library's `trigger`, api.json
/// `held: "popup"`): the app's element carrying the anchor, the expanded
/// state and the toggle (or, `hover`, the pointer's rest).
pub fn held_trigger(popup: Popup, render: Prop<Option<Slot>>, hover: bool) -> AnyElement {
    place_trigger(popup, render, trigger_parts(popup, hover, false))
}

/// The trigger of a held hover popup that a press toggles too (api.json
/// `hoverPress`, base-ui's NavigationMenu Trigger): on a desktop the
/// pointer's rest opens it after the popup's delay and leaving the trigger
/// and the popup closes it after its close delay; a press opens or closes
/// it at once; the trigger says whether it is expanded.
pub fn held_hover_trigger(popup: Popup, render: Prop<Option<Slot>>) -> AnyElement {
    place_trigger(popup, render, trigger_parts(popup, true, true))
}

fn place_trigger(
    popup: Popup,
    render: Prop<Option<Slot>>,
    (state, toggle, enter, leave): (
        impl Fn() -> AccessibilityState + Copy + 'static,
        impl Fn() + Copy + 'static,
        impl Fn(&MouseEvent) + Copy + 'static,
        impl Fn(&MouseEvent) + Copy + 'static,
    ),
) -> AnyElement {
    let anchor = popup.anchor;
    // Only a hover card's trigger hears the pointer.
    let pointer = popup.hover.is_some();
    render.place(move |e| {
        let e = e
            .element_ref(&anchor)
            .accessibility_state(state)
            .on_press(toggle);
        if pointer {
            e.on_mouse_enter(enter).on_mouse_leave(leave)
        } else {
            e
        }
    })
}

/// A trigger's accessibility state, press and pointer handlers; for a hover
/// popup on a desktop, the keyboard focus in the trigger opens it too
/// (base-ui's PreviewCard), until it leaves.
#[allow(clippy::type_complexity)]
fn trigger_parts(
    popup: Popup,
    hover: bool,
    press: bool,
) -> (
    impl Fn() -> AccessibilityState + Copy + 'static,
    impl Fn() + Copy + 'static,
    impl Fn(&MouseEvent) + Copy + 'static,
    impl Fn(&MouseEvent) + Copy + 'static,
) {
    let anchor = popup.anchor;
    // A hover popup on a desktop: the pointer decides, a press does not toggle it.
    let pointer = hover && is_desktop();
    let state = move || AccessibilityState {
        expanded: (!pointer || press).then(|| popup.is_open()),
        has_popup: !pointer || press,
        ..AccessibilityState::default()
    };
    let toggle = move || {
        if !pointer || press {
            popup.stop();
            popup.set_open(!popup.open.get_untracked());
        }
    };
    if pointer && !press {
        anchor.on_focus_in(move || {
            popup.stop();
            popup.set_open(true);
        });
        anchor.on_focus_out(move || {
            if !popup.pointer_over() {
                popup.stop();
                popup.set_open(false);
            }
        });
    }
    let enter = move |_: &MouseEvent| {
        if pointer {
            popup.hover(false, true);
        }
    };
    let leave = move |_: &MouseEvent| {
        if pointer {
            popup.hover(false, false);
        }
    };
    (state, toggle, enter, leave)
}

/// How a popup is on a phone: agentui's `sheet` (default true) and
/// `sheetTitle`, and the content the sheet holds.
pub struct PhoneSheet {
    /// Whether it opens as a sheet from the bottom on a phone.
    pub enabled: Prop<bool>,
    /// Its heading as a sheet.
    pub title: Prop<Option<Slot>>,
    /// What the sheet holds: the popup's children.
    pub children: Prop<Children>,
}

/// agentui's phone sheet's look (`phoneSheetPopup` over the popup's own
/// surface): across the screen, its top corners rounded, a hairline on top,
/// clear of the home indicator; the content scrolls under the handle.
const SHEET_CLASS: &str = "w-full rounded-t-xl border-t border-border bg-popover px-3 pb-3 text-sm text-popover-foreground";
/// agentui's `phoneSheetBackdrop`: the scrim behind a sheet.
const SCRIM_CLASS: &str = "bg-black/10";
/// The handle at a sheet's top (PhoneSheetHeader's).
const GRABBER_CLASS: &str = "mt-2 mb-2 h-1 w-9 self-center rounded-full bg-muted";

/// The overlay of a press-opened popup: shown while open, placed against
/// the trigger, closed by a press outside it and by Escape. `opened` runs
/// once it is shown and the app has made its content (lazy children: refs
/// in it name their views, so focusing one moves the keyboard focus in,
/// base-ui's `initialFocus`). On a phone with `sheet.enabled` it is
/// nsh-base's bottom Sheet instead. Closed, it keeps nothing but its region:
/// the focus is watched only while it is shown.
pub fn positioner(
    popup: Option<Popup>,
    sheet: Option<PhoneSheet>,
    opened: impl Fn() + 'static,
    build: impl Fn(Overlay) -> Overlay + 'static,
) -> AnyElement {
    let Some(popup) = popup else {
        return view().hidden().into_element();
    };
    let opened: Rc<dyn Fn()> = Rc::new(opened);
    if let Some(sheet) = sheet
        && matches!(idiom(), Idiom::Phone)
    {
        // The sheet is made once and opens and closes itself: its openings are followed.
        let was = stored(false);
        let on_open = opened.clone();
        effect(move || {
            let now = popup.is_open();
            if now && !was.replace(now) {
                let on_open = on_open.clone();
                after_answer(move || untracked(|| on_open()));
            } else if !now {
                was.replace(false);
            }
        });
        let build = Rc::new(build);
        return when(
            move || sheet.enabled.get(),
            move || phone_sheet(popup, sheet.title, sheet.children),
        )
        .otherwise(move || anchored(popup, build.clone(), None))
        .into_element();
    }
    anchored(popup, Rc::new(build), Some(opened))
}

fn anchored(
    popup: Popup,
    build: Rc<dyn Fn(Overlay) -> Overlay>,
    opened: Option<Rc<dyn Fn()>>,
) -> AnyElement {
    let desktop = is_desktop();
    // Keep the return target in the positioner's lifetime. The overlay's
    // focus watches and refs are disposed as its open region is removed.
    let return_from = stored(None::<ElementRef>);
    if desktop {
        effect(move || {
            if popup.is_open() {
                untracked(|| popup.anchor.focus_back_origin());
            } else if let Some(from) = return_from.replace(None)
                && !popup.closed_outside()
            {
                untracked(|| popup.anchor.focus_back(from));
            }
        });
    }
    when(
        move || popup.is_open(),
        move || {
            let popup = popup.showing();
            if desktop {
                let el = popup.shown().popup;
                el.on_focus_in(move || {
                    return_from.replace(Some(el));
                });
                el.on_focus_out(move || {
                    if popup.open.get_untracked() {
                        return_from.replace(None);
                    }
                });
            }
            if let Some(opened) = opened.clone() {
                after_answer(move || untracked(|| opened()));
            }
            // A hover popup (a held one a press toggles too): the pointer on it keeps it open.
            let card = desktop && popup.hover.is_some();
            build(
                overlay()
                    // Out of its trigger's flow, as a portal is: not its holder's `white-space`.
                    .whitespace_normal()
                    .when(card, |o| {
                        o.on_mouse_enter(move |_: &MouseEvent| popup.hover(true, true))
                            .on_mouse_leave(move |_: &MouseEvent| popup.hover(true, false))
                    })
                    .anchor(&popup.anchor)
                    .on_position(move |p: &OverlayPosition| {
                        popup.shown().available.set(Some(p.available))
                    })
                    .on_press_outside(move |_: &Point<Points>| popup.close_outside())
                    .on_cancel(move || {
                        // Escape can blur the popup before the close is committed.
                        // Keep its origin until a controlled owner accepts the close.
                        if desktop && !card {
                            return_from.replace(Some(popup.shown().popup));
                        }
                        popup.set_open(false);
                    }),
            )
        },
    )
    .into_element()
}

/// A popup as nsh-base's bottom Sheet (agentui's phone sheet): over a
/// scrim that closes it when tapped, a handle to swipe it down by, its
/// title under the handle; a dialog named by the popup's Title.
fn phone_sheet(popup: Popup, title: Prop<Option<Slot>>, children: Prop<Children>) -> AnyElement {
    phone_sheet_content(
        popup,
        |shown| shown.title(),
        title,
        scroll().gap_3().child(children),
    )
}

/// Phone popover surface shared with parts that provide their own scroll content.
pub(crate) fn phone_sheet_content(
    popup: Popup,
    label: impl Fn(Popup) -> Option<SharedString> + 'static,
    title: Prop<Option<Slot>>,
    content: impl IntoElement,
) -> AnyElement {
    let popup = popup.showing();
    nsh_base::sheet()
        .open(move || Some(popup.is_open()))
        .close_on_swipe(true)
        .grabber(true)
        .grabber_class(Some(SharedString::from(GRABBER_CLASS)))
        .grabber_accessibility_label(Some(SharedString::from("Resize sheet")))
        .popup_class(Some(SharedString::from(SHEET_CLASS)))
        .backdrop_class(Some(SharedString::from(SCRIM_CLASS)))
        .accessibility_label(move || label(popup))
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                popup.set_open(*open);
            }
        })
        .child(
            view()
                .element_ref(&popup.shown().popup)
                .gap_3()
                .child(when(
                    move || title.with(Option::is_some),
                    move || {
                        view()
                            .w_full()
                            .items_center()
                            .text_color(crate::theme::color::muted_foreground)
                            .font_weight(FontWeight::MEDIUM)
                            .child(title.place(|t| t.py_2()))
                    },
                ))
                .child(content),
        )
        .into_element()
}

/// The overlay of a hover-opened popup (base-ui's PreviewCard): shown once
/// the pointer rested on the trigger for its delay, or the keyboard focus
/// came to it, while open (controlled or its own); it stays while the
/// pointer is on the trigger or the card and closes its close delay after
/// the pointer left both; Escape and a press outside close it at once.
pub fn hint(popup: Option<Popup>, build: impl Fn(Overlay) -> Overlay + 'static) -> AnyElement {
    let Some(popup) = popup else {
        return view().hidden().into_element();
    };
    let build = Rc::new(build);
    let desktop = is_desktop();
    when(
        move || popup.is_open(),
        move || {
            let popup = popup.showing();
            popup.clear_hover_on_unmount();
            build(
                overlay()
                    // Out of its trigger's flow, as a portal is: not its holder's `white-space`.
                    .whitespace_normal()
                    .anchor(&popup.anchor)
                    .on_position(move |p: &OverlayPosition| {
                        popup.shown().available.set(Some(p.available))
                    })
                    .when(desktop, |card| {
                        card.on_mouse_enter(move |_: &MouseEvent| popup.hover(true, true))
                            .on_mouse_leave(move |_: &MouseEvent| popup.hover(true, false))
                    })
                    .on_press_outside(move |_: &Point<Points>| {
                        popup.stop();
                        popup.close_outside();
                    })
                    .on_cancel(move || {
                        popup.set_open(false);
                    }),
            )
        },
    )
    .into_element()
}

/// How a menu's popup is placed and looks (its Content's `side`, `align`,
/// `sideOffset` and its Popup's classes).
pub struct MenuLook {
    /// The side of the trigger it goes on.
    pub placement: Box<dyn Fn() -> Placement>,
    /// How it lines up with the trigger.
    pub align: Box<dyn Fn() -> Align>,
    /// The gap between the trigger and the popup.
    pub offset: Box<dyn Fn() -> Points>,
    /// The popup's classes.
    pub popup_class: Box<dyn Fn() -> Option<SharedString>>,
}

/// A submenu's Content (base-ui's Menu Positioner and Popup inside a
/// SubmenuRoot): nsh-base's submenu, its SubTrigger's row the trigger and
/// its children the items. Outside a submenu it has nothing to open.
pub fn menu_content(popup: Option<Popup>, children: Prop<Children>, look: MenuLook) -> AnyElement {
    match popup {
        Some(popup) if untracked(|| popup.sub_row.is_some_and(|r| r.with(Option::is_some))) => {
            submenu(popup, children, Rc::new(look))
        }
        _ => view().hidden().into_element(),
    }
}

/// A menu held by its trigger (the TSX library's DropdownMenu: rules.md,
/// section 10): the app's trigger in this component's own tree (a slot
/// cannot be handed on to nsh-base's menu), carrying the expanded state, the
/// press and the keys that open it; nsh-base's menu, made only while open,
/// placed against a view under the trigger that takes no presses. Its keys,
/// typeahead, submenus and the sheet on a phone are nsh-base's; opened from
/// the keyboard (Return, Space, Down or Up on the focused trigger) it is
/// nsh-base's context menu, which focuses its first item, and the trigger
/// takes the focus back as it closes. No Root context, no menu while closed.
pub struct HeldMenu {
    /// The element that opens it.
    pub trigger: Prop<Option<Slot>>,
    /// Open (controlled); its own state without it.
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    pub default_open: Prop<bool>,
    /// Its heading as a sheet on a phone (agentui's `sheetTitle`).
    pub title: Prop<Option<SharedString>>,
    /// Its items, made each time it opens.
    pub children: Prop<Children>,
    /// Hears each change asked for.
    pub change: Box<dyn Fn(bool)>,
}

#[derive(Clone)]
struct BarTrigger {
    disabled: Signal<bool>,
    submenu: Signal<Option<ElementRef>>,
}

pub(crate) fn menubar_trigger(disabled: Prop<bool>) {
    if let Some(trigger) = use_context::<BarTrigger>() {
        effect(move || trigger.disabled.set(disabled.get()));
    }
}

#[derive(Clone)]
struct BarEntry {
    disabled: Signal<bool>,
    anchor: ElementRef,
    open: Memo<bool>,
    keyed: Signal<bool>,
    restore_focus: Stored<bool>,
    set: Rc<dyn Fn(bool)>,
}

#[derive(Clone)]
struct MenuBar {
    entries: Rc<RefCell<Vec<BarEntry>>>,
    order: nsh_core::element::OrderWatch,
}

pub(crate) fn provide_menubar() {
    if !is_desktop() {
        return;
    }
    // Conditional and grouped triggers can mount after their later siblings.
    let entries = Rc::new(RefCell::new(Vec::<BarEntry>::new()));
    let listed = entries.clone();
    let ordered = entries.clone();
    let order = nsh_core::element::watch_order(
        move || listed.borrow().iter().map(|entry| entry.anchor).collect(),
        move |indices| {
            let mut items = ordered.borrow_mut();
            *items = indices.iter().map(|&index| items[index].clone()).collect();
        },
    );
    provide_context(MenuBar { entries, order });
}

impl MenuBar {
    fn join(
        &self,
        anchor: ElementRef,
        open: Memo<bool>,
        keyed: Signal<bool>,
        restore_focus: Stored<bool>,
        set: Rc<dyn Fn(bool)>,
    ) {
        let disabled = signal(false);
        let submenu = signal(None);
        provide_context(BarTrigger { disabled, submenu });
        self.entries.borrow_mut().push(BarEntry {
            disabled,
            anchor,
            open,
            keyed,
            restore_focus,
            set,
        });
        self.order.invalidate();
        let entries = self.entries.clone();
        cleanup(move || entries.borrow_mut().retain(|entry| entry.anchor != anchor));
        let bar = self.clone();
        effect(move || {
            if !open.get() || submenu.get().is_some() {
                return;
            }
            let rtl = crate::ui::use_direction() == crate::ui::Direction::Rtl;
            for (key, step) in [("left", -1isize), ("right", 1)] {
                let bar = bar.clone();
                crate::ui::direction::focused_key(key, false, move || {
                    let entries = bar.entries.borrow();
                    let Some(index) = entries.iter().position(|item| item.anchor == anchor) else {
                        return;
                    };
                    let step = if rtl { -step } else { step };
                    let Some(target) = (1..entries.len()).find_map(|distance| {
                        let next = (index as isize + step * distance as isize)
                            .rem_euclid(entries.len() as isize)
                            as usize;
                        (!entries[next].disabled.get_untracked()).then_some(entries[next].anchor)
                    }) else {
                        return;
                    };
                    drop(entries);
                    bar.switch(target, true);
                });
            }
        });
    }

    fn hover(&self, anchor: ElementRef) {
        self.switch(anchor, false);
    }

    fn switch(&self, anchor: ElementRef, keyboard: bool) {
        let entries = self.entries.borrow();
        let Some(current) = entries
            .iter()
            .find(|item| item.open.get_untracked())
            .cloned()
        else {
            return;
        };
        let Some(next) = entries.iter().find(|item| item.anchor == anchor).cloned() else {
            return;
        };
        drop(entries);
        if current.anchor != anchor && !next.disabled.get_untracked() {
            current.restore_focus.replace(false);
            (current.set)(false);
            next.keyed.set(keyboard);
            (next.set)(true);
        }
    }
}

thread_local! {
    static OPEN_MENUS: Cell<usize> = const { Cell::new(0) };
    static NEXT_MENU_LISTENER: Cell<u64> = const { Cell::new(1) };
    static MENU_LISTENERS: RefCell<Vec<(u64, Signal<bool>)>> = const { RefCell::new(Vec::new()) };
}

fn adjust_open_menus(delta: isize) {
    let (was, now) = OPEN_MENUS.with(|c| {
        let prev = c.get();
        let next = prev.saturating_add_signed(delta);
        c.set(next);
        (prev > 0, next > 0)
    });
    if was != now {
        let listeners: Vec<Signal<bool>> =
            MENU_LISTENERS.with(|l| l.borrow().iter().map(|(_, s)| *s).collect());
        for sig in listeners {
            sig.try_set(now);
        }
    }
}

// Each sheet owns its descendants' Escape priority, including controls
// whose overlays live outside the panel's focus subtree.
#[derive(Clone, Copy)]
struct InnerPopups(Signal<u32>);

fn track_inner_popup(open: Memo<bool>) {
    let Some(InnerPopups(count)) = use_context::<InnerPopups>() else {
        return;
    };
    effect(move || {
        if open.get() {
            count.update(|n| *n += 1);
            cleanup(move || {
                if let Some(n) = count.try_get() {
                    count.try_set(n.saturating_sub(1));
                }
            });
        }
    });
}

pub(crate) fn control_open(open: Prop<Option<bool>>, default_open: Prop<bool>) -> Signal<bool> {
    let own = signal(default_open.get_untracked());
    track_inner_popup(computed(move || open.get().unwrap_or_else(|| own.get())));
    own
}

fn track_menu_open(is_open: Memo<bool>) {
    track_inner_popup(is_open);
    let was = Rc::new(Cell::new(false));
    {
        let was = was.clone();
        effect(move || {
            let now = is_open.get();
            let prev = was.replace(now);
            if now && !prev {
                adjust_open_menus(1);
            } else if !now && prev {
                adjust_open_menus(-1);
            }
        });
    }
    cleanup(move || {
        if was.replace(false) {
            adjust_open_menus(-1);
        }
    });
}

/// Reactive signal that is `true` while any dropdown or context menu is open,
/// used by `Tooltip` to stay hidden so Escape cancels the menu first.
pub fn menu_open_signal() -> Signal<bool> {
    let open = OPEN_MENUS.with(|c| c.get() > 0);
    let sig = signal(open);
    let id = NEXT_MENU_LISTENER.with(|n| {
        let id = n.get();
        n.set(id + 1);
        id
    });
    MENU_LISTENERS.with(|l| l.borrow_mut().push((id, sig)));
    cleanup(move || {
        MENU_LISTENERS.with(|l| l.borrow_mut().retain(|(k, _)| *k != id));
    });
    sig
}

/// The menu of a [`HeldMenu`], placed and looking as `look` says.
pub fn held_menu(menu: HeldMenu, look: MenuLook) -> AnyElement {
    let HeldMenu {
        trigger,
        open,
        default_open,
        title,
        children,
        change,
    } = menu;
    let own = signal(untracked(|| default_open.get()));
    let is_open = computed(move || open.get().unwrap_or_else(|| own.get()));
    track_menu_open(is_open);
    let change = Rc::new(change);
    let set = move |next: bool| {
        if is_open.get_untracked() != next {
            own.set(next);
            change(next);
        }
    };
    let set = Rc::new(set);
    provide_context(MenuClose(set.clone()));
    let anchor = element_ref();
    // Opened while the trigger had the keyboard focus: the keys go on in the menu.
    let keyed = signal(false);
    let restore_focus = stored(false);
    let bar = use_context::<MenuBar>();
    let in_bar = bar.is_some();
    if let Some(bar) = &bar {
        bar.join(anchor, is_open, keyed, restore_focus, set.clone());
    }
    let menu_root = menu_tree(is_open, set.clone(), Some(restore_focus));
    let focused = signal(false);
    anchor.on_focus_in(move || focused.set(true));
    anchor.on_focus_out(move || focused.set(false));
    // Down and Up on the focused trigger open it too (WAI-ARIA's menu button); Return and Space
    // press it.
    {
        let set = set.clone();
        effect(move || {
            if !focused.get() || is_open.get() {
                return;
            }
            for key in ["down", "up"] {
                let set = set.clone();
                on_key_with(
                    key,
                    KeyOptions {
                        when: nsh_core::keymap::When::NotEditing,
                        repeat: false,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        keyed.set(true);
                        set(true);
                    },
                );
            }
        });
    }
    // A menubar also restores pointer-opened triggers for closed toolbar traversal.
    // Switching menus or moving focus away relinquishes that return target.
    let was = stored(false);
    effect(move || {
        let now = is_open.get();
        let before = was.replace(now);
        if now && !before {
            restore_focus.replace(in_bar || keyed.get_untracked());
        } else if before && !now {
            keyed.set(false);
            if restore_focus.replace(false) {
                untracked(|| anchor.focus());
            }
        }
    });
    // agentui's `--dropdown-menu-min-width`: at least its trigger (base-ui's `--anchor-width`)
    // and 8rem; the trigger's width is read as it is laid out.
    let width = signal(0.0_f32);
    // A press with the keyboard focus on the trigger (Return, Space: a pointer's press leaves the
    // focus where it is on the desktops) opens it from the keyboard.
    let toggle = {
        let set = set.clone();
        move || {
            let next = !is_open.get_untracked();
            if next {
                keyed.set(focused.get_untracked());
            }
            set(next);
        }
    };
    let look = Rc::new(look);
    let phone = matches!(idiom(), Idiom::Phone);
    let backdrop = move || phone.then(|| SharedString::from(SCRIM_CLASS));
    let class = move |l: &MenuLook| {
        if phone {
            return Some(phone_menu_class((l.popup_class)()));
        }
        let min = format!("min-w-[{}px]", width.get().max(128.0));
        Some(SharedString::from(match (l.popup_class)() {
            Some(c) => format!("{c} {min}"),
            None => min,
        }))
    };
    // The view the menu places itself against: the trigger's box, taking no presses.
    let under = || {
        view()
            .w_full()
            .h_full()
            .pointer_events(PointerEvents::None)
            .focusable(false)
            .accessible(false)
    };
    let pointer = {
        let (set, look) = (set.clone(), look.clone());
        move || {
            let (set, l1, l2, l3, l4) = (
                set.clone(),
                look.clone(),
                look.clone(),
                look.clone(),
                look.clone(),
            );
            nsh_base::menu()
                .backdrop_class(backdrop)
                .popup_class(move || class(&l1))
                .placement(move || (l2.placement)())
                .align(move || (l3.align)())
                .offset(move || (l4.offset)())
                .open(Some(true))
                .on_open_change(move |e: &nsh_base::MenuEvent| {
                    if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                        set(*next);
                    }
                })
                .trigger(under())
                .child(menu_heading(phone, title))
                .child(children)
        }
    };
    let keyboard = move || {
        let (set, l1) = (set.clone(), look.clone());
        nsh_base::context_menu()
            .backdrop_class(backdrop)
            .popup_class(move || class(&l1))
            .open(Some(true))
            .on_open_change(move |e: &nsh_base::ContextMenuEvents| {
                if let nsh_base::ContextMenuEvents::OpenChange(next, _) = e {
                    set(*next);
                }
            })
            .trigger(under())
            .child(menu_heading(phone, title))
            .child(children)
    };
    let state = move || AccessibilityState {
        expanded: Some(is_open.get()),
        has_popup: true,
        ..AccessibilityState::default()
    };
    view()
        .element_ref(&menu_root)
        .relative()
        .when_some(bar, move |root, bar| {
            root.on_mouse_enter(move |_: &MouseEvent| bar.hover(anchor))
        })
        .child(trigger.place(move |e| {
            e.element_ref(&anchor)
                .accessibility_state(state)
                .on_press(toggle.clone())
                .on_layout(move |b: &Bounds<Points>| {
                    if width.get_untracked() != b.size.width.0 {
                        width.set(b.size.width.0);
                    }
                })
        }))
        .child(
            view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .z_index(-1)
                .child(when(move || is_open.get() && !keyed.get(), pointer))
                .child(when(move || is_open.get() && keyed.get(), keyboard)),
        )
        .into_element()
}

fn phone_menu_class(class: Option<SharedString>) -> SharedString {
    let base = class.unwrap_or_default();
    SharedString::from(format!(
        "{base} w-full min-w-0 rounded-t-xl rounded-b-none border-t border-border shadow-none"
    ))
}

// Both base menu types already pan the bottom sheet from its contents.
// Keep the heading inside that surface so submenus share its drag gesture.
fn menu_heading(phone: bool, title: Prop<Option<SharedString>>) -> AnyElement {
    when(
        move || phone,
        move || {
            view()
                .test_id("menu-sheet-header")
                .w_full()
                .items_center()
                .px_3()
                .flex_none()
                .h(move || {
                    px(if title.with(Option::is_some) {
                        48.0
                    } else {
                        20.0
                    })
                })
                .child(
                    view()
                        .accessible(false)
                        .app_class(Some(SharedString::from(GRABBER_CLASS))),
                )
                .child(when(
                    move || title.with(Option::is_some),
                    move || {
                        text(move || title.get().unwrap_or_default())
                            .number_of_lines(1)
                            .text_size(px(crate::theme::number::text_sm()))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(crate::theme::color::muted_foreground)
                    },
                ))
        },
    )
    .into_element()
}

/// A context menu held by what it is about (the TSX library's ContextMenu,
/// agentui's ContextMenu parts:): nsh-base's ContextMenu
/// around the app's element (`trigger`, agentui's ContextMenuTrigger's
/// children), which a secondary click opens where the pointer is and a held
/// finger opens on a touch screen (a sheet on a phone, with agentui's
/// `sheetTitle` as its heading); Shift+F10, the Menu key and a screen
/// reader's "show menu" open it at the element with the first item
/// focused. Its keys, typeahead, submenus and closing are nsh-base's menu's;
/// its look is agentui's ContextMenuContent's popup (`look.popup_class`;
/// placed where it was asked for, so the Content's side and align have no
/// use). Its items are made each time it opens.
pub fn held_context_menu(menu: HeldMenu, look: MenuLook) -> AnyElement {
    let HeldMenu {
        trigger,
        open,
        default_open,
        title,
        children,
        change,
    } = menu;
    let own = signal(untracked(|| default_open.get()));
    let is_open = computed(move || open.get().unwrap_or_else(|| own.get()));
    track_menu_open(is_open);
    let set = Rc::new(move |next: bool| {
        own.set(next);
        change(next);
    });
    provide_context(MenuClose(set.clone()));
    let menu_root = menu_tree(is_open, set.clone(), None);
    let popup_class = look.popup_class;
    let phone = matches!(idiom(), Idiom::Phone);
    nsh_base::context_menu()
        .element_ref(&menu_root)
        .backdrop_class(move || phone.then(|| SharedString::from(SCRIM_CLASS)))
        .popup_class(move || {
            if phone {
                Some(phone_menu_class(popup_class()))
            } else {
                popup_class()
            }
        })
        .open(move || Some(is_open.get()))
        .on_open_change(move |e: &nsh_base::ContextMenuEvents| {
            if let nsh_base::ContextMenuEvents::OpenChange(next, _) = e {
                set(*next);
            }
        })
        .trigger(trigger.place(|e| e))
        .child(menu_heading(phone, title))
        .child(children)
        .into_element()
}

/// A submenu's Trigger (base-ui's Menu.SubmenuTrigger): its row, an item
/// of the menu around it, which the submenu's Content shows as nsh-base's
/// submenu's trigger (the submenu places itself against its trigger, and
/// its items are the Content's). It has no element of its own.
pub fn sub_trigger(popup: Option<Popup>, row: impl Fn() -> AnyElement + 'static) -> AnyElement {
    sub_trigger_row(popup, false.into(), move |_, _| row())
}

/// Generated rows expose the focus anchor and handle presses on a custom submenu.
pub(crate) fn sub_trigger_row(
    popup: Option<Popup>,
    disabled: Prop<bool>,
    row: impl Fn(ElementRef, Option<Popup>) -> AnyElement + 'static,
) -> AnyElement {
    let Some((anchor, sub_row)) = popup.and_then(|p| Some((p.anchor, p.sub_row?))) else {
        return row(element_ref(), None);
    };
    if let Some(bar) = use_context::<BarTrigger>() {
        let focused = signal(false);
        anchor.on_focus_in(move || focused.set(true));
        anchor.on_focus_out(move || focused.set(false));
        effect(move || {
            if focused.get() || popup.is_some_and(|p| p.is_open()) {
                bar.submenu.set(Some(anchor));
                cleanup(move || {
                    if bar.submenu.try_get() == Some(Some(anchor)) {
                        bar.submenu.try_set(None);
                    }
                });
            }
        });
    }
    sub_row.set(Some(SubRow(
        Rc::new(move |submenu| row(anchor, submenu)),
        disabled,
    )));
    cleanup(move || {
        sub_row.try_set(None);
    });
    view().hidden().into_element()
}

/// A submenu's row (its Trigger's), made where its Content shows it.
#[derive(Clone)]
struct SubRow(Rc<dyn Fn(Option<Popup>) -> AnyElement>, Prop<bool>);

impl PartialEq for SubRow {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// A submenu's Content: nsh-base's submenu, its Trigger's row the trigger
/// and the Content's children its items; beside that row in a popup, in
/// place of the items around it in a sheet.
fn submenu(popup: Popup, children: Prop<Children>, look: Rc<MenuLook>) -> AnyElement {
    if !is_desktop() {
        return native_submenu(popup, children, look);
    }
    dynamic(move || {
        if crate::ui::use_direction() == crate::ui::Direction::Rtl {
            rtl_submenu(popup, children, look.clone())
        } else {
            native_submenu(popup, children, look.clone())
        }
    })
    .into_element()
}

fn native_submenu(popup: Popup, children: Prop<Children>, look: Rc<MenuLook>) -> AnyElement {
    nsh_base::submenu()
        .open(move || Some(popup.is_open()))
        .offset(move || (look.offset)())
        .on_open_change(move |e: &nsh_base::SubmenuEvent| {
            let nsh_base::SubmenuEvent::OpenChange(open, _) = e;
            popup.set_open(*open);
        })
        .trigger(dynamic(move || {
            popup.sub_row.and_then(|r| r.get()).map(|r| (r.0)(None))
        }))
        .child(children)
        .into_element()
}

#[derive(Clone)]
struct MenuClose(Rc<dyn Fn(bool)>);

fn menu_tree(
    is_open: Memo<bool>,
    close: Rc<dyn Fn(bool)>,
    restore_focus: Option<Stored<bool>>,
) -> ElementRef {
    let root = element_ref();
    if !is_desktop() {
        return root;
    }
    MenuRows::provide();
    let Some(scope) = use_context::<crate::ui::direction::DirectionFocus>() else {
        return root;
    };
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    let entered = stored(false);
    effect(move || {
        if !is_open.get() || crate::ui::use_direction() != crate::ui::Direction::Rtl {
            entered.replace(false);
        } else if within.get() {
            entered.replace(true);
        } else if scope.0.get() && entered.with(|entered| *entered) {
            let close = close.clone();
            after_answer(move || {
                if is_open.get_untracked()
                    && scope.0.get_untracked()
                    && !within.get_untracked()
                    && entered.replace(false)
                {
                    if let Some(restore_focus) = restore_focus {
                        restore_focus.replace(false);
                    }
                    close(false);
                }
            });
        }
    });
    root
}

#[derive(Clone, Copy)]
struct MenuRow {
    node: ElementRef,
    disabled: Prop<bool>,
}

#[derive(Clone)]
struct MenuRows {
    active: Stored<Option<Popup>>,
    items: Rc<RefCell<Vec<MenuRow>>>,
    order: nsh_core::element::OrderWatch,
}

impl MenuRows {
    fn provide() -> Self {
        let items = Rc::new(RefCell::new(Vec::<MenuRow>::new()));
        let listed = items.clone();
        let ordered = items.clone();
        let order = nsh_core::element::watch_order(
            move || listed.borrow().iter().map(|item| item.node).collect(),
            move |indices| {
                let mut rows = ordered.borrow_mut();
                *rows = indices.iter().map(|&index| rows[index]).collect();
            },
        );
        let rows = Self {
            items,
            order,
            active: stored(None),
        };
        provide_context(rows.clone());
        rows
    }

    fn move_from(&self, trigger: ElementRef, key: &str) {
        let items = self.items.borrow();
        let enabled: Vec<_> = items
            .iter()
            .filter(|row| !row.disabled.get_untracked())
            .map(|row| row.node)
            .collect();
        let Some(index) = enabled.iter().position(|node| *node == trigger) else {
            return;
        };
        let count = enabled.len();
        let next = match key {
            "home" => 0,
            "end" => count - 1,
            "up" => (index + count - 1) % count,
            _ => (index + 1) % count,
        };
        enabled[next].focus();
    }

    fn activate(active: Stored<Option<Popup>>, next: Option<Popup>) {
        if let Some(previous) = active.replace(next)
            && Some(previous.anchor) != next.map(|popup| popup.anchor)
        {
            previous.set_open(false);
        }
    }

    fn register(&self, node: ElementRef, disabled: Prop<bool>, submenu: Option<Popup>) {
        let active = self.active;
        node.on_focus_in(move || Self::activate(active, submenu));
        if let Some(popup) = submenu {
            effect(move || {
                if popup.is_open() {
                    Self::activate(active, Some(popup));
                }
            });
            cleanup(move || {
                active.try_with(|current| {
                    if current.is_some_and(|popup| popup.anchor == node) {
                        *current = None;
                    }
                });
            });
        }
        self.items.borrow_mut().push(MenuRow { node, disabled });
        self.order.invalidate();
        let items = self.items.clone();
        cleanup(move || items.borrow_mut().retain(|item| item.node != node));
    }
}

pub(crate) fn menu_item_ref(disabled: Prop<bool>) -> Option<ElementRef> {
    let focus = use_context::<MenuRows>()?;
    let node = element_ref();
    focus.register(node, disabled, None);
    Some(node)
}

// Menubar delegates its radio group to DropdownMenu and renders its own items.
#[derive(Clone, Copy)]
pub(crate) struct MenuRadioValue {
    pub(crate) value: Memo<SharedString>,
    pub(crate) disabled: Option<Prop<bool>>,
    pub(crate) select: Stored<Rc<dyn Fn(SharedString)>>,
}

// Apply the popup state to the MenuItem root through its slot, as native
// Submenu does. The non-focusable positioning anchor has no item role.
#[derive(Debug, Clone, PartialEq, Props)]
struct SubmenuRowProps {
    open: Prop<bool>,
    row: Prop<Option<Slot>>,
}

#[component]
fn SubmenuRow(props: SubmenuRowProps) -> impl IntoElement {
    props.row.place(move |row| {
        row.accessibility_state(move || AccessibilityState {
            expanded: Some(props.open.get()),
            has_popup: true,
            ..Default::default()
        })
    })
}

fn rtl_submenu(popup: Popup, children: Prop<Children>, look: Rc<MenuLook>) -> AnyElement {
    use crate::ui::direction::focused_key;
    let close = use_context::<MenuClose>();
    let trigger = popup.anchor;
    let parent = use_context::<MenuRows>();
    if let Some(parent) = &parent
        && let Some(row) = popup.sub_row.and_then(|row| row.get_untracked())
    {
        parent.register(trigger, row.1, Some(popup));
    }
    let pending = signal(false);
    let rows = MenuRows::provide();
    // Layout runs after tree ordering, including when the rows were already in order.
    let focus_first = Rc::new(move || {
        if pending.get_untracked()
            && popup.open.get_untracked()
            && let Some(row) = rows
                .items
                .borrow()
                .iter()
                .find(|row| !row.disabled.get_untracked())
        {
            pending.set(false);
            row.node.focus();
        }
    });
    let laid_out = focus_first.clone();
    let root = element_ref();
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    effect(move || {
        if !popup.is_open() {
            pending.set(false);
        }
    });
    popup.set_delay(Duration::from_millis(120));
    let focused = signal(false);
    trigger.on_focus_in(move || focused.set(true));
    trigger.on_focus_out(move || focused.set(false));
    let enabled = move || {
        popup
            .sub_row
            .and_then(|row| row.get_untracked())
            .is_some_and(|row| !row.1.get_untracked())
    };
    let enter = move || {
        if enabled() {
            pending.set(true);
            popup.set_open(true);
            // Hover may already have laid out the children.
            focus_first();
        }
    };
    let leave = move || {
        pending.set(false);
        popup.set_open(false);
        trigger.focus();
    };
    effect(move || {
        if focused.get() {
            for key in ["left", "enter", "space"] {
                focused_key(key, false, enter.clone());
            }
            // The hover popup's own entry keys would otherwise take the first
            // Up or Down while focus is still on the row in the parent menu.
            if popup.is_open()
                && let Some(parent) = &parent
            {
                for key in ["up", "down", "home", "end"] {
                    let parent = parent.clone();
                    focused_key(key, true, move || {
                        popup.set_open(false);
                        parent.move_from(trigger, key);
                    });
                }
            }
        }
        if within.get() && popup.is_open() {
            focused_key("right", false, leave);
        }
    });
    let style = look.clone();
    let align = look.clone();
    nsh_base::menu()
        .element_ref(&root)
        .on_mouse_enter(move |_: &MouseEvent| {
            if enabled() {
                trigger.focus();
                popup.hover(false, true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| popup.hover(false, false))
        .open(move || Some(popup.is_open()))
        .placement(Placement::Left)
        .align(move || (align.align)())
        .offset(move || (look.offset)())
        .popup_class(move || (style.popup_class)())
        .on_open_change(move |event: &nsh_base::MenuEvent| {
            let nsh_base::MenuEvent::OpenChange(open, reason) = event else {
                return;
            };
            popup.set_open(*open);
            if !open {
                pending.set(false);
                if matches!(
                    reason,
                    nsh_base::OpenChangeReason::Select | nsh_base::OpenChangeReason::Focus
                ) {
                    if let Some(close) = &close {
                        (close.0)(false);
                    }
                } else if *reason == nsh_base::OpenChangeReason::Cancel {
                    trigger.focus();
                }
            }
        })
        // The menu button binds Up and Down on focus. Keep those bindings on
        // a non-focusable anchor so the row stays in the parent menu's walk.
        .trigger(
            view()
                .focusable(false)
                .child(
                    submenu_row()
                        .open(move || popup.is_open())
                        .row(dynamic(move || {
                            popup
                                .sub_row
                                .and_then(|row| row.get())
                                .map(|row| (row.0)(Some(popup)))
                        })),
                ),
        )
        .child(dynamic(move || {
            popup.clear_hover_on_unmount();
            let laid_out = laid_out.clone();
            view()
                .on_layout(move |_: &Bounds<Points>| laid_out())
                .on_mouse_enter(move |_: &MouseEvent| popup.hover(true, true))
                .on_mouse_leave(move |_: &MouseEvent| popup.hover(true, false))
                .child(children)
        }))
        .into_element()
}

/// The classes of a menu item's indicator (base-ui's ItemIndicator, which
/// renders only while the item is checked): `class`, shown while checked.
pub fn indicator_class(class: &str) -> Option<SharedString> {
    Some(SharedString::from(format!(
        "{class} opacity-0 checked:opacity-100"
    )))
}

/// Where a modal popup stands in its window (agentui's DialogContent's
/// placing classes, read by the compiler).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModalPlace {
    /// In the middle, at least `x` points from the window's sides and `y`
    /// from its top and bottom (`max-w-[calc(100%-2rem)]`, agentui's
    /// `max-height: calc(100% - 2rem)`).
    Center {
        /// From the sides.
        x: f32,
        /// From the top and the bottom.
        y: f32,
    },
    /// The window but for this many points round it (`inset-8`).
    Fill(f32),
    /// Across the bottom of the screen, 90% of it at most, clear of the
    /// home indicator (agentui's phone sheet, `dialogPhoneSheet`); on the
    /// on-screen keyboard while it is up, no taller than what it leaves.
    Bottom,
    /// The whole screen, its content clear of the status band and the home
    /// indicator.
    Screen,
    /// A page over the window (agentui's CoverPage): the window clear of
    /// its safe area, its content ending at the on-screen keyboard.
    Cover,
}

impl ModalPlace {
    /// In the middle, 1rem from the window's edges.
    pub const CENTER: ModalPlace = ModalPlace::Center { x: 16.0, y: 16.0 };
}

/// How a modal popup's layer looks and closes.
#[derive(Clone, Copy)]
pub struct ModalLook {
    /// The backdrop's test id (the popup's `testID` with `:backdrop`).
    pub backdrop_id: Prop<Option<SharedString>>,
    /// An alert dialog (base-ui's AlertDialog): a press on its backdrop
    /// does not close it, and screen readers hear an alert dialog.
    pub alert: bool,
    /// The backdrop's classes.
    pub backdrop: &'static str,
}

/// The popup's size and place in its layer (after its own classes).
pub fn place_popup(s: StyleRefinement, place: ModalPlace) -> StyleRefinement {
    match place {
        ModalPlace::Center { .. } => s.w_full().max_h(relative(1.0)),
        ModalPlace::Fill(_) => s.w_full().h_full(),
        // Standing on the keyboard it has all its layer leaves it ([`modal`]),
        // and the home indicator is under the keys: its own padding is enough,
        // none where its footer has it.
        ModalPlace::Bottom if keyboard_height().0 > 0.0 => s.w_full().max_h(relative(1.0)),
        ModalPlace::Bottom => s
            .w_full()
            .max_h(relative(0.9))
            .pb(px(safe_area().bottom.0.max(16.0))),
        ModalPlace::Cover => {
            let safe = safe_area();
            let keyboard = keyboard_height().0;
            s.flex_1()
                .self_stretch()
                .pt(px(safe.top.0))
                .pl(px(safe.left.0))
                .pr(px(safe.right.0))
                .pb(px(if keyboard > 0.0 {
                    keyboard
                } else {
                    safe.bottom.0
                }))
        }
        ModalPlace::Screen => s
            .flex_1()
            .self_stretch()
            .pt(px(safe_area().top.0 + 16.0))
            .pb(px(safe_area().bottom.0)),
    }
}

/// The dialogs, sheets and drawers open under the one who provides it
/// (agentui's `dialogOpen()`, a query of the document: AgentApp's, for a
/// panel that waits for a dialog over it to close before it covers it).
#[derive(Clone, Copy)]
pub struct OpenModals(pub Signal<u32>);

impl OpenModals {
    /// Whether any is open (reading it subscribes).
    pub fn any(self) -> bool {
        self.0.get() > 0
    }
}

/// Counts `popup` among the provider's open modals while it is open.
fn count_open(popup: Popup) {
    let Some(OpenModals(count)) = use_context::<OpenModals>() else {
        return;
    };
    track_open_count(popup, count);
}

fn track_open_count(popup: Popup, count: Signal<u32>) {
    let was = Rc::new(std::cell::Cell::new(false));
    {
        let was = was.clone();
        effect(move || {
            let open = popup.is_open();
            if was.replace(open) != open {
                untracked(|| {
                    count.update(|n| *n = if open { *n + 1 } else { n.saturating_sub(1) })
                });
            }
        });
    }
    cleanup(move || {
        if was.get()
            && let Some(n) = count.try_get()
        {
            let _ = count.try_set(n.saturating_sub(1));
        }
    });
}

/// base-ui's Dialog (AlertDialog) Portal on nsh-base's dialog layer:
/// presented while the popup is open, the backdrop under the popup `content`
/// makes (given where it stands). The layer is named by the popup's Title
/// and described by its Description; Escape closes it, and so does a press
/// on the backdrop unless it is an alert dialog. `opened` runs once it is
/// shown and the app has made its content (base-ui's `initialFocus`).
/// Closed, it keeps nothing but its region.
pub fn modal(
    popup: Option<Popup>,
    look: ModalLook,
    place: impl Fn() -> ModalPlace + Copy + 'static,
    opened: impl Fn() + 'static,
    content: impl Fn(Memo<ModalPlace>) -> AnyElement + 'static,
) -> AnyElement {
    let Some(popup) = popup else {
        return view().hidden().into_element();
    };
    count_open(popup);
    let opened: Rc<dyn Fn()> = Rc::new(opened);
    let content = Rc::new(content);
    when(
        move || popup.is_open(),
        move || {
            let popup = popup.showing();
            let opened = opened.clone();
            after_answer(move || untracked(|| opened()));
            let place = computed(place);
            let keyboard = use_context::<KeyboardInset>();
            provide_context(OnKeyboard(computed(move || {
                matches!(place.get(), ModalPlace::Bottom) && keyboard_height().0 > 0.0
            })));
            nsh_base::dialog()
                .role(if look.alert {
                    AccessibilityRole::AlertDialog
                } else {
                    AccessibilityRole::Dialog
                })
                .optional_label(move || popup.title())
                .optional_accessibility_description(move || popup.description())
                .animation(if reduce_motion() {
                    ModalAnimation::None
                } else {
                    ModalAnimation::Fade
                })
                .close_on_escape(false)
                .close_on_backdrop_press(false)
                .close_on_swipe(false)
                .on_cancel(move || popup.set_open(false))
                .w_full()
                .h_full()
                .style_with(move |s| match place.get() {
                    // Centred in what an on-screen keyboard leaves (where a
                    // part says how tall it is, [`KeyboardInset`]).
                    ModalPlace::Center { x, y } => s
                        .items_center()
                        .justify_center()
                        .px(px(x))
                        .pt(px(y))
                        .pb(px(y + keyboard.map_or(0.0, |k| k.0.get()))),
                    ModalPlace::Fill(inset) => s.items_center().justify_center().p(px(inset)),
                    // On the on-screen keyboard, 1rem below the status band
                    // at most (agentui's `bottom-(--dialog-keyboard)`).
                    ModalPlace::Bottom => {
                        let keyboard = keyboard_height().0;
                        let s = s.justify_end();
                        if keyboard > 0.0 {
                            s.pt(px(safe_area().top.0 + 16.0)).pb(px(keyboard))
                        } else {
                            s
                        }
                    }
                    ModalPlace::Screen | ModalPlace::Cover => s,
                })
                .child({
                    let backdrop_class = if look.backdrop == "bg-overlay"
                        && !matches!(os(), nsh_core::platform::Os::MacOs)
                    {
                        "bg-overlay backdrop-blur-xs"
                    } else {
                        look.backdrop
                    };
                    let backdrop = view()
                        .absolute()
                        .inset_0()
                        .focusable(false)
                        .app_class(Some(SharedString::from(backdrop_class)))
                        .on_press(move || {
                            if !look.alert {
                                popup.close_outside();
                            }
                        });
                    match untracked(|| look.backdrop_id.get()) {
                        Some(id) => backdrop.test_id(&format!("{id}:backdrop")),
                        None => backdrop,
                    }
                })
                .child(content(place))
        },
    )
    .into_element()
}

/// base-ui's Close as a part: the `render` element (base-ui's render
/// composition) or, without one, a button holding `children`, a press on
/// which closes the popup it is in.
pub fn close(
    popup: Option<Popup>,
    render: Prop<Option<Slot>>,
    children: Prop<Children>,
) -> AnyElement {
    let press = move || {
        if let Some(p) = popup {
            p.set_open(false)
        }
    };
    when(
        move || render.with(Option::is_some),
        move || render.place(move |e| e.on_press(press)),
    )
    .otherwise(move || nsh_base::button().on_press(press).child(children))
    .into_element()
}

/// A Sheet's look: the backdrop's classes, test id, and caller classes split
/// between the positioned panel and its content.
#[derive(Clone, Copy)]
pub struct SheetLook {
    /// The backdrop's classes.
    pub backdrop: &'static str,
    /// The backdrop's test id (the popup's `testID` with `:backdrop`).
    pub backdrop_id: Prop<Option<SharedString>>,
    /// How far the panel comes from its side, in points (agentui's
    /// `data-starting-style:translate-x-[2.5rem]`).
    pub slide: f32,
    /// The caller's `class` prop: positioning and outer sizing reach the
    /// positioned panel; surface and padding classes stay on the content.
    pub class: Prop<Option<SharedString>>,
}

fn is_sheet_panel_token(tok: &str) -> bool {
    let base = tok.rsplit(':').next().unwrap_or(tok);
    let u = base.strip_prefix('-').unwrap_or(base);
    matches!(
        u.split_once('-').map(|(p, _)| p),
        Some(
            "inset"
                | "top"
                | "bottom"
                | "left"
                | "right"
                | "start"
                | "end"
                | "w"
                | "h"
                | "m"
                | "mx"
                | "my"
                | "mt"
                | "mb"
                | "ml"
                | "mr"
                | "ms"
                | "me"
        )
    ) || u.starts_with("min-w-")
        || u.starts_with("max-w-")
        || u.starts_with("min-h-")
        || u.starts_with("max-h-")
}

/// Positioning and outer sizing tokens from a Sheet's `class` prop, applied
/// to the sheet's positioned panel.
pub fn sheet_panel_class(class: Option<SharedString>) -> Option<SharedString> {
    let class = class?;
    let tokens: Vec<&str> = class
        .split_whitespace()
        .filter(|t| is_sheet_panel_token(t))
        .collect();
    (!tokens.is_empty()).then(|| SharedString::from(tokens.join(" ")))
}

/// Surface and layout-inside tokens from a Sheet's `class` prop, applied to
/// the sheet's content element.
pub fn sheet_content_class(class: Option<SharedString>) -> Option<SharedString> {
    let class = class?;
    let tokens: Vec<&str> = class
        .split_whitespace()
        .filter(|t| !is_sheet_panel_token(t))
        .collect();
    (!tokens.is_empty()).then(|| SharedString::from(tokens.join(" ")))
}

/// agentui's `motion-slide`: `--motion-slide`, 400ms.
const SHEET_MS: f32 = crate::theme::motion::SLIDE;
/// agentui's `--ease-slide`: `cubic-bezier(0.32, 0.72, 0, 1)`.
const SHEET_EASE: Easing = {
    let [a, b, c, d] = crate::theme::ease::SLIDE;
    Easing::Bezier(a, b, c, d)
};

/// base-ui's Dialog Portal as agentui's Sheet (a Dialog Popup with
/// `data-side`): nsh-base's dialog layer (as [`modal`]'s) holding the
/// backdrop and the panel at `side`, `panel` its size, `content` its
/// content (agentui's popup). agentui's motion, natively: the panel comes
/// 2.5rem from its side and fades in as the backdrop does, over
/// `motion-slide` on `ease-slide`, and goes the same way (at once when the
/// user asked for less motion); nsh-base's sheet slides a panel from past
/// the edge, which is not agentui's. A dialog named by the popup's Title;
/// Escape and a press on the backdrop close it, and the keyboard focus
/// goes back where it was as it goes. Its content is made each time it
/// opens and kept until it is gone; closed, it keeps its region alone.
pub fn sheet_modal(
    popup: Option<Popup>,
    look: SheetLook,
    side: impl Fn() -> Placement + Copy + 'static,
    panel: impl Fn() -> Option<SharedString> + Copy + 'static,
    opened: impl Fn() + 'static,
    content: impl Fn() -> AnyElement + 'static,
) -> AnyElement {
    let Some(popup) = popup else {
        return view().hidden().into_element();
    };
    count_open(popup);
    let opened: Rc<dyn Fn()> = Rc::new(opened);
    let content = Rc::new(content);
    // Shown from the request to open until its exit is over.
    let shown = signal(false);
    let fade = animated_value(0.0);
    let generation = stored(0u64);
    effect(move || {
        let open = popup.is_open();
        untracked(|| {
            let now = generation.get().wrapping_add(1);
            generation.replace(now);
            if open {
                shown.set(true);
                if reduce_motion() {
                    fade.set(1.0);
                } else {
                    let _ = fade.timing(1.0, SHEET_MS, SHEET_EASE);
                }
            } else if shown.get() {
                if reduce_motion() {
                    fade.set(0.0);
                    shown.set(false);
                    return;
                }
                let end = fade.timing(0.0, SHEET_MS, SHEET_EASE);
                let gone = move || {
                    if generation.get() == now {
                        shown.set(false);
                    }
                };
                spawn(async move {
                    end.await;
                    gone();
                });
                // A platform that reports no end: at the latest after the cap.
                set_timeout(Duration::from_millis(SHEET_MS as u64 + 600), gone);
            }
        });
    });
    when(
        move || shown.get(),
        move || {
            let popup = popup.showing();
            let opened = opened.clone();
            let within = signal(false);
            let panel_ref = popup.shown().popup;
            panel_ref.on_focus_in(move || within.set(true));
            panel_ref.on_focus_out(move || within.set(false));
            let inner = signal(0);
            provide_context(InnerPopups(inner));
            effect(move || {
                if within.get() && popup.is_open() && inner.get() == 0 {
                    on_key_with(
                        "escape",
                        KeyOptions {
                            when: When::Always,
                            over_focused: OverFocused::Always,
                            repeat: false,
                            ..Default::default()
                        },
                        move |_| popup.set_open(false),
                    );
                }
            });
            after_answer(move || untracked(|| opened()));
            let away = fade.interpolate(&[0.0, 1.0], &[look.slide, 0.0]);
            let backdrop = view()
                .absolute()
                .inset_0()
                .focusable(false)
                .app_class(Some(SharedString::from(look.backdrop)))
                .bind_opacity(&fade)
                .on_press(move || popup.close_outside());
            let backdrop = match untracked(|| look.backdrop_id.get()) {
                Some(id) => backdrop.test_id(&format!("{id}:backdrop")),
                None => backdrop,
            };
            // A grid of one cell anchored to its side: the content fills the panel both ways.
            let panel_classes = move || {
                let anchor = match side() {
                    Placement::Left => "top-0 bottom-0 left-0",
                    Placement::Right => "top-0 bottom-0 right-0",
                    Placement::Top => "top-0 left-0 right-0",
                    Placement::Bottom => "bottom-0 left-0 right-0",
                };
                let mut out = String::from(anchor);
                if let Some(base) = panel()
                    && !base.is_empty()
                {
                    out.push(' ');
                    out.push_str(&base);
                }
                if let Some(extra) = sheet_panel_class(look.class.get())
                    && !extra.is_empty()
                {
                    out.push(' ');
                    out.push_str(&extra);
                }
                Some(SharedString::from(out))
            };
            let panel = view()
                .absolute()
                .grid()
                .app_class(panel_classes)
                .bind_opacity(&fade)
                .child(content());
            let panel = match untracked(side) {
                Placement::Left => panel.bind_translate_x(&away.mul(-1.0)),
                Placement::Right => panel.bind_translate_x(&away),
                Placement::Top => panel.bind_translate_y(&away.mul(-1.0)),
                Placement::Bottom => panel.bind_translate_y(&away),
            };
            nsh_base::dialog()
                .role(AccessibilityRole::Dialog)
                .optional_label(move || popup.title())
                .optional_accessibility_description(move || popup.description())
                .animation(ModalAnimation::None)
                .close_on_escape(false)
                .close_on_backdrop_press(false)
                .close_on_swipe(false)
                .on_cancel(move || popup.set_open(false))
                .w_full()
                .h_full()
                .style_with(move |s| match side() {
                    Placement::Left => s.flex_row().justify_start(),
                    Placement::Right => s.flex_row().justify_end(),
                    Placement::Top => s.justify_start(),
                    Placement::Bottom => s.justify_end(),
                })
                .child(backdrop)
                .child(panel)
                .into_element()
        },
    )
    .into_element()
}

/// Where a drawer's panel is (base-ui's `data-swipe-direction` on its
/// Popup, agentui's `data-swipe-axis` from it), for its parts' classes
/// (`group-data-[swipe-direction=down]/drawer-popup:`): the Drawer gives
/// it to what it holds.
#[derive(Clone, Copy)]
pub struct DrawerPlace {
    side: Memo<Placement>,
    stack: Stored<Vec<Signal<u32>>>,
}

impl DrawerPlace {
    /// The drawer around the caller, if any.
    pub fn current() -> Option<Self> {
        use_context::<Self>()
    }

    /// It swipes up and down (agentui's `data-swipe-axis=y`).
    pub fn vertical(self) -> bool {
        matches!(self.side.get(), Placement::Top | Placement::Bottom)
    }

    /// It is at `side` (`data-swipe-direction`: down is the bottom).
    pub fn at(self, side: Placement) -> bool {
        self.side.get() == side
    }
}

/// How tall a drawer from the top or the bottom may be (agentui's
/// DrawerContent `size`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DrawerHeight {
    /// Its content's height, up to `short_by` less than the window.
    Content,
    /// Its content's height, up to the status bar's edge.
    Tall,
    /// To the status bar's edge always.
    Full,
}

/// A Drawer's look, from agentui's DrawerContent.
#[derive(Clone, Copy)]
pub struct DrawerLook {
    /// The panel's classes at each side: its fill, its text, its rounded
    /// corners and its border on the inner edge.
    pub panel: fn(Placement) -> &'static str,
    /// Its width at the left and right: on a phone, and elsewhere.
    pub width: (&'static str, &'static str),
    /// How much shorter than the window a default one may be (`6rem`).
    pub short_by: f32,
    /// The least room it leaves at the top when tall or full (`1rem`, or
    /// the status bar's).
    pub top_room: f32,
    /// The backdrop's classes, when it has one (agentui's `modal`).
    pub backdrop: Option<&'static str>,
    /// The grabber's classes (DrawerSwipeHandle's bar).
    pub grabber: &'static str,
    /// At the left or right: the handle's strip along the inner edge and
    /// its bar's classes (DrawerSwipeHandle's on the x axis).
    pub side_grabber: (&'static str, &'static str),
}

/// agentui's Drawer (base-ui's Drawer) on nsh-base's sheet: the panel at
/// `side`, sliding in from its edge and following a swipe that closes it
/// (base-ui's swipe to dismiss), resting at `detents` (base-ui's
/// `snapPoints`) with the grabber (`showSwipeHandle`) at the top of a
/// bottom drawer. A dialog named by the popup's Title; Escape and a press
/// on the backdrop close it, and the keyboard focus goes back where it was
/// as it goes. Made the first time it opens, then kept (it slides out as it
/// closes); its content is made each time it opens. Its parts read
/// [`DrawerPlace`]. `class` is the caller's, after the panel's own.
#[allow(clippy::too_many_arguments)]
pub fn drawer_modal(
    popup: Option<Popup>,
    look: DrawerLook,
    side: impl Fn() -> Placement + Copy + 'static,
    height: impl Fn() -> DrawerHeight + Copy + 'static,
    detents: impl Fn() -> Vec<nsh_core::SheetDetent> + 'static,
    grabber: impl Fn() -> bool + 'static,
    class: Prop<Option<SharedString>>,
    opened: impl Fn() + 'static,
    content: impl Fn() -> AnyElement + 'static,
) -> AnyElement {
    let Some(popup) = popup else {
        return view().hidden().into_element();
    };
    count_open(popup);
    let opened: Rc<dyn Fn()> = Rc::new(opened);
    let content = Rc::new(content);
    let detents = Rc::new(detents);
    let mut parents = DrawerPlace::current()
        .map(|place| place.stack.get())
        .unwrap_or_default();
    for &count in &parents {
        track_open_count(popup, count);
    }
    let nested = signal(0u32);
    parents.push(nested);
    let stack = stored(parents);
    let grabber = Rc::new(grabber);
    let made = computed({
        let was = stored(false);
        move || {
            if popup.is_open() {
                was.replace(true);
            }
            was.get()
        }
    });
    when(
        move || made.get(),
        move || {
            let popup = popup.showing();
            let opened = opened.clone();
            let content = content.clone();
            let (detents, grabber) = (detents.clone(), grabber.clone());
            provide_context(DrawerPlace {
                side: computed(side),
                stack,
            });
            let panel = move || {
                let s = side();
                let size = match s {
                    Placement::Left | Placement::Right => {
                        let (phone, other) = look.width;
                        if matches!(idiom(), Idiom::Phone) {
                            phone
                        } else {
                            other
                        }
                        .to_owned()
                    }
                    _ => {
                        let screen = window().height.0;
                        let room = screen - safe_area().top.0.max(look.top_room);
                        match height() {
                            DrawerHeight::Content => {
                                format!("max-h-[{}px]", screen - look.short_by)
                            }
                            DrawerHeight::Tall => format!("max-h-[{room}px]"),
                            DrawerHeight::Full => format!("h-[{room}px] max-h-[{room}px]"),
                        }
                    }
                };
                let extra = class.get().unwrap_or_default();
                let transition = drawer_transform(s, nested.get(), reduce_motion());
                Some(SharedString::from(format!(
                    "{} {size} {transition} {extra}",
                    (look.panel)(s)
                )))
            };
            nsh_base::sheet()
                .open(move || Some(popup.is_open()))
                .side(side)
                .detents(move || detents())
                .grabber({
                    let grabber = grabber.clone();
                    move || grabber() && side() == Placement::Bottom
                })
                .grabber_class(Some(SharedString::from(look.grabber)))
                .close_on_swipe(true)
                .popup_class(panel)
                .backdrop_class(look.backdrop.map(SharedString::from))
                .accessibility_label(move || popup.title())
                .on_open(move || {
                    let opened = opened.clone();
                    after_answer(move || untracked(|| opened()));
                })
                .on_open_change(move |e: &nsh_base::SheetEvent| {
                    if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                        popup.set_open(*open);
                    }
                })
                .child({
                    // At the left or right, agentui's handle on the inner edge: a strip
                    // with its bar (nsh-base's grabber is at the top only). The sheet's
                    // swipe is the panel's, so it is drawn, not a control.
                    let (strip, bar) = look.side_grabber;
                    let handle = move |justify_end: bool| {
                        view()
                            .accessible(false)
                            .app_class(Some(SharedString::from(strip)))
                            .style_with(move |s| {
                                if justify_end {
                                    s.flex_row().justify_end()
                                } else {
                                    s.flex_row().justify_start()
                                }
                            })
                            .child(view().app_class(Some(SharedString::from(bar))))
                    };
                    let g = grabber.clone();
                    let top_handle = grabber.clone();
                    view()
                        .style_with(move |style| match side() {
                            Placement::Left | Placement::Right => style.flex_row(),
                            _ => style.flex_col(),
                        })
                        .flex_1()
                        .min_h_0()
                        .child(when(
                            {
                                let g = g.clone();
                                move || g() && side() == Placement::Right
                            },
                            move || handle(true),
                        ))
                        .child(view().flex_1().min_w_0().flex_col().child(content()))
                        .child(when(
                            move || g() && side() == Placement::Left,
                            move || handle(false),
                        ))
                        .child(when(
                            move || top_handle() && side() == Placement::Top,
                            move || {
                                view()
                                    .test_id("drawer-top-handle")
                                    .accessible(false)
                                    .app_class(Some(SharedString::from(
                                        look.grabber.replacen("mt-", "mb-", 1),
                                    )))
                            },
                        ))
                })
                .into_element()
        },
    )
    .into_element()
}

/// agentui's input group as the popups of its toolbar see it
/// (`[data-slot=input-group]`, read by `inputGroupPopupOffset`): the frame
/// such a popup stands 8 points clear of, rather than over the text,
/// unless the group keeps its popups by their triggers
/// (`data-popups="trigger"`). A composer provides it to its parts.
#[derive(Clone, Copy)]
pub struct PopupGroup {
    /// The group's frame.
    pub frame: ElementRef,
    /// Its popups stand by their triggers (agentui's `popups="trigger"`).
    pub by_trigger: Memo<bool>,
    /// Its end column (agentui's `data-input-group-end`: a composer's stop
    /// and send), where a popup aligned to its trigger's end ends.
    pub end: ElementRef,
}

impl PopupGroup {
    /// The group around the caller, if any.
    pub fn current() -> Option<Self> {
        use_context::<Self>()
    }

    /// Gives the group to what is made after it, below the caller.
    pub fn provide(self) {
        provide_context(self);
    }
}

/// Where a toolbar's popup goes ([`toolbar_place`]).
#[derive(Clone, Copy)]
pub struct ToolbarPlace {
    /// Above its trigger, or below where there is more room below.
    pub side: Signal<Placement>,
    /// The gap to its trigger.
    pub offset: Signal<f32>,
    /// With `ends_at_end`, in a group with an end column after the
    /// trigger: the box from the trigger's start to the column's start, to
    /// place it against with its end aligned (agentui's
    /// `inputGroupPopupEndOffset`).
    pub anchor: Signal<Option<Bounds<Points>>>,
}

/// Where a toolbar's popup goes (agentui's `side="top"` with base-ui's
/// flip, and `inputGroupPopupOffset(trigger, side)`): above `trigger`,
/// or below it where there is more room below; the gap `outside` a group
/// (or in one that keeps its popups by their triggers), else what puts
/// the popup 8 points past the group's frame. With `ends_at_end`, its end
/// where the group's end column starts. Measured each time `open` turns
/// true (the frame and the trigger are laid out by then).
pub fn toolbar_place(
    trigger: ElementRef,
    outside: f32,
    ends_at_end: bool,
    open: impl Fn() -> bool + 'static,
) -> ToolbarPlace {
    let place = ToolbarPlace {
        side: signal(Placement::Top),
        offset: signal(outside),
        anchor: signal(None),
    };
    let group = PopupGroup::current();
    effect(move || {
        if !open() {
            return;
        }
        let by_trigger = group.is_none_or(|g| g.by_trigger.get());
        spawn(async move {
            let trigger_at = trigger.measure();
            let target = group.filter(|_| !by_trigger);
            let frame_at = target.map(|g| g.frame.measure());
            let end_at = target.filter(|_| ends_at_end).map(|g| g.end.measure());
            let Some(from) = trigger_at.await else {
                return;
            };
            let to = match frame_at {
                Some(frame) => frame.await,
                None => None,
            };
            let end = match end_at {
                Some(end) => end.await,
                None => None,
            };
            let top = from.page.y.0;
            let bottom = top + from.frame.size.height.0;
            let above = to.map_or(top, |t| t.page.y.0);
            let below = to.map_or(bottom, |t| t.page.y.0 + t.frame.size.height.0);
            let at = if above >= window().height.0 - below {
                Placement::Top
            } else {
                Placement::Bottom
            };
            let by = match (to, at) {
                (None, _) => outside,
                (Some(_), Placement::Top) => top - above + 8.0,
                (Some(_), _) => below - bottom + 8.0,
            };
            let start = from.page.x.0;
            let anchor = end
                .map(|e| e.page.x.0)
                .filter(|x| *x > start + from.frame.size.width.0)
                .map(|x| Bounds {
                    origin: Point::new(px(start), px(top)),
                    size: Size::new(px(x - start), from.frame.size.height),
                });
            place.side.try_set(at);
            place.offset.try_set(by);
            place.anchor.try_set(anchor);
        });
    });
    place
}

/// How tall the on-screen keyboard is, as a part knows it better than
/// nsh's [`keyboard_height`] (port-only: the gallery's tests give the
/// keyboard to JS alone, through module stand-ins, so a face passes it on).
/// Provided by the part; read by the modal places.
#[derive(Clone, Copy)]
pub struct KeyboardInset(pub Memo<f32>);

impl KeyboardInset {
    /// Gives `height` (points) to the modals made below the caller.
    pub fn provide(height: impl Fn() -> f32 + 'static) {
        provide_context(KeyboardInset(computed(height)));
    }
}

/// Whether the modal a part is in stands on the on-screen keyboard, the home
/// indicator under the keys. Provided by [`modal`]; read by
/// [`crate::style::pb_safe_or`].
#[derive(Clone, Copy)]
pub(crate) struct OnKeyboard(pub(crate) Memo<bool>);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn HoverContent() -> impl IntoElement {
        let popup = Popup::current().unwrap();
        let overlay = use_context::<Stored<Option<Popup>>>().unwrap();
        overlay.replace(Some(popup));
        // Deliver enter without leave, as when the card disappears under the pointer.
        on_key("cmd+shift+h", move |_| popup.hover(true, true));
        on_key("cmd+shift+l", move |_| popup.hover(false, false));
        on_key("cmd+shift+g", move |_| {
            popup.hover(false, false);
            popup.anchor.blur();
        });
        on_key("cmd+shift+x", move |_| popup.hover(true, false));
        on_key("cmd+shift+b", move |_| {
            popup.hover(false, false);
            popup.hover(true, true);
            popup.anchor.blur();
        });
        ui::dropdown_menu_sub_content().child(ui::dropdown_menu_item().child("Research"))
    }

    #[component]
    fn HoverMenu() -> impl IntoElement {
        let open = signal(false);
        let overlay = stored(None::<Popup>);
        let cleaned = signal(false);
        let outside = element_ref();
        on_key("cmd+shift+o", move |_| outside.focus());
        provide_context(overlay);
        on_key("cmd+shift+c", move |_| open.set(false));
        // Run a late detach directly because nsh catches and logs cleanup panics.
        on_key("cmd+shift+d", move |_| {
            let hover = overlay.replace(None).unwrap().hover.unwrap();
            assert!(hover.try_with(|_| ()).is_none());
            Popup::clear_card_hover(hover);
            cleaned.set(true);
        });
        ui::direction_provider()
            .direction(ui::Direction::Rtl)
            .child(dynamic(move || cleaned.get().then_some("Cleanup complete")))
            .p_8()
            .items_center()
            .child(
                ui::dropdown_menu()
                    .open(move || Some(open.get()))
                    .on_open_change(move |v: &bool| open.set(*v))
                    .trigger(ui::button().child("Actions"))
                    .child(
                        ui::dropdown_menu_sub()
                            .child(ui::dropdown_menu_sub_trigger().text(Some("Move to".into())))
                            .child(hover_content()),
                    )
                    .child(
                        ui::dropdown_menu_sub()
                            .child(ui::dropdown_menu_sub_trigger().text(Some("Copy to".into())))
                            .child(
                                ui::dropdown_menu_sub_content()
                                    .child(ui::dropdown_menu_item().child("Archive")),
                            ),
                    ),
            )
            .child(ui::button().element_ref(&outside).child("Outside"))
    }

    fn hover_app() -> Headless {
        let root =
            nsh_testing::windowed_root::<HoverMenu>().tokens(crate::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.environment.idiom = nsh_core::platform::Idiom::Desktop;
        config.environment.os = nsh_core::platform::Os::MacOs;
        let mut app = Headless::start(config).unwrap();
        app.wait_for("role:button[Actions]").unwrap();
        app
    }

    fn open_hover_menu() -> Headless {
        let mut app = hover_app();
        let child = "role:menuitem[Research]";
        for key in ["tab", "down", "left"] {
            app.press_key(key).unwrap();
        }
        app.wait_for(child).unwrap();
        app
    }

    #[test]
    fn closing_parent_with_open_rtl_submenu_cleans_up_without_error() {
        let mut app = open_hover_menu();
        app.press_key("cmd+shift+c").unwrap();
        for row in ["role:menuitem[Research]", "role:menuitem[Move to]"] {
            app.wait_for_gone(row, Duration::from_secs(1)).unwrap();
        }
        app.press_key("cmd+shift+d")
            .expect("overlay cleanup failed");
        app.wait_for("text:Cleanup complete").unwrap();
    }

    fn hover_trigger() -> Headless {
        let mut app = hover_app();
        let child = "role:menuitem[Research]";
        app.press("role:button[Actions]").unwrap();
        app.wait_for("role:menuitem[Move to]").unwrap();
        app.hover("role:menuitem[Move to]").unwrap();
        app.wait_for(child).unwrap();
        app
    }

    #[test]
    fn rtl_submenu_survives_trigger_blur_after_card_entry() {
        let mut app = hover_trigger();
        let child = "role:menuitem[Research]";
        app.press_key("cmd+shift+b").unwrap();
        app.wait(Duration::from_millis(550)).unwrap();
        app.wait_for_within(child, Duration::from_millis(100))
            .unwrap();
        app.press_key("cmd+shift+x").unwrap();
        app.wait_for_gone(child, Duration::from_secs(1)).unwrap();
    }

    #[test]
    fn rtl_submenu_card_entry_cancels_gap_close_after_blur() {
        let mut app = hover_trigger();
        app.press_key("cmd+shift+g").unwrap();
        app.wait(Duration::from_millis(60)).unwrap();
        app.press_key("cmd+shift+h").unwrap();
        app.wait(Duration::from_millis(450)).unwrap();
        app.wait_for("role:menuitem[Research]").unwrap();
    }

    #[test]
    fn rtl_focus_reenters_card_after_settled_blur() {
        let mut app = hover_trigger();
        app.press_key("cmd+shift+g").unwrap();
        app.wait(Duration::from_millis(60)).unwrap();
        app.hover("role:menuitem[Research]").unwrap();
        app.wait(Duration::from_millis(450)).unwrap();
        app.wait_for("role:menuitem[Research]").unwrap();
    }

    #[test]
    fn rtl_focus_reenters_sibling_after_settled_blur() {
        let mut app = hover_trigger();
        app.press_key("cmd+shift+g").unwrap();
        app.wait(Duration::from_millis(60)).unwrap();
        app.hover("role:menuitem[Copy to]").unwrap();
        app.wait_for("role:menuitem[Archive]").unwrap();
    }

    #[test]
    fn rtl_sibling_replaces_open_submenu_before_close_delay() {
        let mut app = hover_trigger();
        app.press_key("cmd+shift+g").unwrap();
        app.hover("role:menuitem[Copy to]").unwrap();
        app.wait_for_gone("role:menuitem[Research]", Duration::from_millis(200))
            .unwrap();
        app.wait_for("role:menuitem[Archive]").unwrap();
    }

    #[test]
    fn rtl_focus_outside_dismisses_menu_even_over_card() {
        let mut app = hover_trigger();
        app.press_key("cmd+shift+b").unwrap();
        app.press_key("cmd+shift+o").unwrap();
        for row in ["role:menuitem[Research]", "role:menuitem[Move to]"] {
            app.wait_for_gone(row, Duration::from_secs(1)).unwrap();
        }
    }

    #[test]
    fn dismissed_card_clears_hover_without_mouse_leave() {
        let mut app = open_hover_menu();
        let child = "role:menuitem[Research]";
        app.press_key("cmd+shift+h").unwrap();
        app.press_key("right").unwrap();
        app.wait_for_gone(child, Duration::from_secs(1)).unwrap();
        app.press_key("left").unwrap();
        app.wait_for(child).unwrap();
        app.press_key("cmd+shift+l").unwrap();
        app.wait_for_gone(child, Duration::from_secs(1)).unwrap();
    }
}

fn drawer_transform(side: Placement, depth: u32, reduced: bool) -> String {
    let origin = match side {
        Placement::Left => "origin-left",
        Placement::Right => "origin-right",
        Placement::Top => "origin-top",
        Placement::Bottom => "origin-bottom",
    };
    let scale = 100u32.saturating_sub(depth.saturating_mul(5));
    let mut classes = format!("{origin} scale-{scale}");
    if !reduced {
        classes.push_str(&format!(
            " transition-transform duration-{}",
            crate::theme::motion::SLIDE
        ));
    }
    classes
}

#[test]
fn drawer_transform_classes_resolve() {
    let theme = nsh_core::tailwind::Theme::default();
    for side in [
        Placement::Left,
        Placement::Right,
        Placement::Top,
        Placement::Bottom,
    ] {
        for depth in 0..=20 {
            let classes = drawer_transform(side, depth, false);
            assert!(
                nsh_core::tailwind::parse(&theme, &classes)
                    .unknown()
                    .is_empty(),
                "{classes}"
            );
        }
    }
}

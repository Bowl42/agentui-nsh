//! MessageScroller, MessageScrollerPart and MessageScrollerNear: agentui's
//! `src/components/ui/message-scroller.tsx` (over
//! `src/lib/message-scroller-primitive.tsx`), written by hand
//!. agentui keeps
//! the reader's place by hand: a pin holding the end, windowing, scroll
//! compensation, a sent message's anchor and the space kept under it for
//! its reply. Here nsh's virtualized List does what it can natively (rows
//! near the viewport only, keys keeping rows' sizes and places when history
//! comes above, following the end), and the component adds agentui's
//! decisions on top, as the TSX library's scroller does:
//!
//! - the end is held (followed) until the reader moves away from it (a drag
//!   up, the wheel up, ArrowUp/PageUp/Home, a jump), and held again when
//!   they come back to it;
//! - a newly sent message (`scroll_anchor`) goes to the top, with space kept
//!   under it that its reply takes as it grows;
//! - `scroll_to_message` takes the reader to a message, a part of it 16pt
//!   below the viewport's start (agentui's `partMargin`), or marks it a
//!   moment (the accent fading out over `--motion-mark`);
//! - `MessageScrollerNear` tells when a view comes within a margin of the
//!   viewport (agentui's lazy media).
//!
//! A row is the app's renderer's content for its message's key, made again
//! only when a recycled cell shows another message: a prepend or an append
//! renders nothing again.
// tsx2rs-override: src/components/ui/message-scroller.tsx#MessageScroller
// source-sha256: f78f91435036eca67f3981b858bf1e8a56e84ead5025dd8a561693957956b3cd
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/message-scroller.tsx#MessageScrollerItem
// source-sha256: 2d05482448adb1468b8b04c2eab3b289cb3f068398b9a6583c568424af52a57b
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/message-scroller.tsx#useMessageScroller
// source-sha256: e44a2f94856e5968b2ceb6953db4b6209ce2dd5b8713540cf8f600fb666192ea
// source-rev: 00d0a93

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};
use std::time::Duration;

use nsh_core::prelude::*;

use crate::theme::{color, ease, motion, number};

/// agentui's `partMargin`: a part scrolled to is this far below the
/// viewport's start.
const PART_MARGIN: f32 = 16.0;
/// Within this of the end, the reader is at it (`atEnd`).
const AT_END: f64 = 24.0;
/// agentui's `highlightTime`: how long a message is marked.
const HIGHLIGHT_MS: u64 = 1200;

/// Where the reader is in a conversation: the message at the viewport's
/// start and how far into it (agentui's `MessageScrollerPosition`). Kept
/// to put them back there (`restore`, `initial_position`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerPosition {
    /// The message's key.
    pub id: SharedString,
    /// How far into it the viewport starts, in points.
    pub offset: f64,
}

/// What the scroller tells of the reader's place (`onPositionChange`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerState {
    /// The message at the viewport's start.
    pub position: Option<MessageScrollerPosition>,
    /// Within 24pt of the end.
    pub at_end: bool,
    /// At the start.
    pub at_start: bool,
    /// How far the end is, in points.
    pub distance: f64,
    /// How far it is scrolled, in points.
    pub scroll_offset: f64,
    /// The content's height, in points.
    pub content_height: f64,
}

/// What a [`MessageScroller`] asks its renderer for: a message's key.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerRow {
    /// The message's key.
    pub key: SharedString,
}

/// How `scroll_to_message` goes.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MessageScrollerJump {
    /// How far into the message (the part) the viewport starts, in points.
    pub offset: Option<f64>,
    /// Scrolls there rather than jumping.
    pub animated: Option<bool>,
    /// A part of the message (a `MessageScrollerPart`) to put 16pt below the
    /// viewport's start.
    pub part: Option<SharedString>,
    /// Marks the message a moment, the accent fading out.
    pub highlight: Option<bool>,
}

/// Where a scroller opens without a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MessageScrollerEdge {
    /// At the end, following it.
    #[default]
    End,
    /// At the start.
    Start,
}

/// A view watched for coming near the viewport.
struct Watcher {
    node: ElementRef,
    margin: f32,
    near: Cell<bool>,
    change: Box<dyn Fn(bool)>,
}

/// A jump to a part, done once the part and its row are laid out.
#[derive(Clone)]
struct PendingPart {
    id: SharedString,
    part: SharedString,
    offset: f32,
    version: u32,
}

#[derive(Default)]
struct Places {
    disposed: bool,
    restored: bool,
    viewport_height: f32,
    footer_height: f32,
    pending_anchor: bool,
    dragging: bool,
    last_offset: f32,
    jump_version: u32,
    mark_version: u32,
    serial: u32,
    pending_part: Option<PendingPart>,
    rows: HashMap<SharedString, ElementRef>,
    parts: HashMap<SharedString, HashMap<SharedString, ElementRef>>,
    heights: HashMap<SharedString, f32>,
    seen: HashSet<SharedString>,
    previous: Vec<SharedString>,
    watchers: Vec<Rc<Watcher>>,
    checking: bool,
    recheck: bool,
}

/// A scroller's state, shared by its rows, parts and near watchers.
struct Scroller {
    list: ElementRef,
    keys: Memo<Vec<SharedString>>,
    estimate: Prop<f64>,
    auto_scroll: Prop<bool>,
    holding_end: Signal<bool>,
    active_anchor: Signal<Option<SharedString>>,
    spacer: Signal<f32>,
    highlighted: Signal<Option<SharedString>>,
    mark: AnimatedValue,
    state: Signal<MessageScrollerState>,
    reports: Prop<bool>,
    emit: Box<dyn Fn(MessageScrollerEvent)>,
    places: RefCell<Places>,
}

thread_local! {
    /// The scrollers by their `instance`, for parts a TSX row makes (TSX
    /// rows cannot read a Rust context).
    static SCROLLERS: RefCell<HashMap<u64, Weak<Scroller>>> = RefCell::new(HashMap::new());
    static NEXT: Cell<u64> = const { Cell::new(1 << 40) };
    /// Who waits on the scroller an `instance` names (`ScrollerLink::watch`).
    static WATCHERS: RefCell<Vec<LinkWatcher>> = const { RefCell::new(Vec::new()) };
}

/// One who waits on a scroller: its `instance` and what it calls.
type LinkWatcher = (u64, Weak<dyn Fn()>);

/// The scroller `instance` names was made, replaced or dropped: its
/// watchers look again.
fn notify(instance: u64) {
    let due: Vec<Rc<dyn Fn()>> = WATCHERS.with(|w| {
        let mut w = w.borrow_mut();
        w.retain(|(_, f)| f.strong_count() > 0);
        w.iter()
            .filter(|(id, _)| *id == instance)
            .filter_map(|(_, f)| f.upgrade())
            .collect()
    });
    for changed in due {
        changed();
    }
}

/// The scroller a part or a watcher means: `instance`, else the one around.
fn scroller_of(instance: Option<f64>) -> Option<Rc<Scroller>> {
    match instance {
        Some(id) => SCROLLERS.with(|s| s.borrow().get(&(id as u64)).and_then(Weak::upgrade)),
        None => use_context::<ScrollerContext>().and_then(|c| c.0.upgrade()),
    }
}

/// A scroller seen from a control floating over it (`MessageScrollerLoadEarlier`):
/// agentui's `useMessageScrollerScrollable()` and its viewport to focus.
#[derive(Clone)]
pub(crate) struct ScrollerLink(Weak<Scroller>);

impl PartialEq for ScrollerLink {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}

impl ScrollerLink {
    /// The scroller `instance` names, else the one around.
    pub(crate) fn of(instance: Option<f64>) -> Option<Self> {
        scroller_of(instance).map(|s| Self(Rc::downgrade(&s)))
    }

    /// The reader is at its start (tracked).
    pub(crate) fn at_start(&self) -> bool {
        self.0
            .upgrade()
            .is_some_and(|s| s.state.with(|st| st.at_start))
    }

    /// Calls `changed` whenever the scroller `instance` names is made,
    /// replaced under it or dropped, while the caller holds `changed`.
    pub(crate) fn watch(instance: f64, changed: &Rc<dyn Fn()>) {
        WATCHERS.with(|w| {
            w.borrow_mut()
                .push((instance as u64, Rc::downgrade(changed)))
        });
    }

    /// Stops following its end and drops its pending jumps: the reader's
    /// own jump comes next.
    pub(crate) fn release(&self) {
        if let Some(s) = self.0.upgrade()
            && !s.places.borrow().disposed
        {
            s.release_end();
        }
    }

    /// Scrolls its viewport to `y` as a reader's jump: it stops following
    /// the end and drops pending jumps first, so a reply still streaming
    /// does not pull the reader back down.
    pub(crate) fn jump_to(&self, y: f64) {
        if let Some(s) = self.0.upgrade() {
            if s.places.borrow().disposed {
                return;
            }
            s.release_end();
            s.list
                .scroll_to(Point::new(px(0.0), px(y.max(0.0) as f32)), false);
        }
    }

    /// Focuses its viewport, where the keys scroll on.
    pub(crate) fn focus(&self) {
        if let Some(s) = self.0.upgrade()
            && !s.places.borrow().disposed
        {
            s.list.focus();
        }
    }
}

/// Context holding the enclosing [`MessageScroller`]'s viewport width in points,
/// used by `Markdown` to break wide tables out past the reading column (up to `72rem`).
#[derive(Clone, Copy)]
pub(crate) struct MessageScrollerWidth(pub Signal<f32>);

/// The scroller around a Rust row.
#[derive(Clone)]
struct ScrollerContext(Weak<Scroller>);

impl Scroller {
    fn index_of(&self, id: &str) -> Option<usize> {
        self.keys.with_untracked(|k| k.iter().position(|k| k == id))
    }

    fn release_end(&self) {
        let mut p = self.places.borrow_mut();
        p.jump_version += 1;
        p.pending_part = None;
        p.pending_anchor = false;
        drop(p);
        self.holding_end.set(false);
    }

    fn update_spacer(&self) {
        let id = self.active_anchor.get_untracked();
        let index = id.as_deref().and_then(|id| self.index_of(id));
        let Some(index) = index else {
            if self.spacer.get_untracked() != 0.0 {
                self.spacer.set(0.0);
            }
            return;
        };
        let p = self.places.borrow();
        let estimate = self.estimate.get_untracked() as f32;
        let viewport = p.viewport_height;
        let mut occupied = p.footer_height;
        self.keys.with_untracked(|keys| {
            for key in &keys[index..] {
                occupied += p.heights.get(key).copied().unwrap_or(estimate);
                if occupied >= viewport {
                    break;
                }
            }
        });
        drop(p);
        let next = (viewport - occupied).max(0.0);
        if self.spacer.get_untracked() != next {
            self.spacer.set(next);
        }
    }

    fn align_anchor(&self) {
        let p = self.places.borrow();
        if !p.pending_anchor || p.disposed || p.viewport_height <= 0.0 {
            return;
        }
        drop(p);
        let Some(id) = self.active_anchor.get_untracked() else {
            return;
        };
        if let Some(index) = self.index_of(&id) {
            self.list
                .scroll_to_index(index as u32, Percentage(0.0), px(0.0), false);
        }
    }

    /// A newly inserted `anchor` goes to the top (agentui's `scrollAnchor`).
    fn keys_changed(&self, anchor: Option<SharedString>) {
        let keys = self.keys.get_untracked();
        let previous = std::mem::replace(&mut self.places.borrow_mut().previous, keys.clone());
        let Some(id) = anchor else {
            return;
        };
        let fresh = {
            let p = self.places.borrow();
            keys.contains(&id) && !p.seen.contains(&id) && !previous.contains(&id)
        };
        if fresh {
            self.places.borrow_mut().pending_anchor = true;
            self.active_anchor.set(Some(id));
            self.update_spacer();
        }
        self.places.borrow_mut().seen.extend(keys);
        self.align_anchor();
    }

    fn scroll_to_end(&self) {
        let mut p = self.places.borrow_mut();
        if p.disposed {
            return;
        }
        p.jump_version += 1;
        p.pending_part = None;
        p.pending_anchor = false;
        drop(p);
        self.holding_end.set(true);
        self.active_anchor.set(None);
        self.spacer.set(0.0);
        let list = self.list;
        set_timeout(Duration::ZERO, move || list.scroll_to_end(false));
    }

    fn scroll_to_start(&self) {
        if self.places.borrow().disposed {
            return;
        }
        self.release_end();
        self.list.scroll_to_offset(px(0.0), false);
    }

    fn scroll_to_message(self: &Rc<Self>, id: &str, jump: MessageScrollerJump) -> bool {
        if self.places.borrow().disposed {
            return false;
        }
        let Some(index) = self.index_of(id) else {
            return false;
        };
        self.release_end();
        let offset = jump.offset.unwrap_or(0.0) as f32;
        {
            let mut p = self.places.borrow_mut();
            if let Some(part) = jump.part.clone() {
                p.pending_part = Some(PendingPart {
                    id: SharedString::from(id.to_owned()),
                    part,
                    offset,
                    version: p.jump_version,
                });
            }
            p.mark_version += 1;
        }
        if jump.highlight.unwrap_or(false) {
            self.highlight(SharedString::from(id.to_owned()));
        }
        self.list.scroll_to_index(
            index as u32,
            Percentage(0.0),
            px(-offset),
            jump.animated.unwrap_or(false),
        );
        self.align_part();
        true
    }

    /// Marks a message: the accent fading out over `--motion-mark`; with
    /// less motion, held while marked (agentui's `animate-highlight`).
    fn highlight(self: &Rc<Self>, id: SharedString) {
        let version = self.places.borrow().mark_version;
        self.mark.set(1.0);
        self.highlighted.set(Some(id));
        let ms = if reduce_motion() {
            HIGHLIGHT_MS as f32
        } else {
            let [a, b, c, d] = ease::UI;
            let _ = self
                .mark
                .timing(0.0, motion::MARK, Easing::Bezier(a, b, c, d));
            motion::MARK
        };
        let me = Rc::downgrade(self);
        set_timeout(Duration::from_millis(ms as u64), move || {
            if let Some(me) = me.upgrade() {
                let p = me.places.borrow();
                if !p.disposed && p.mark_version == version {
                    drop(p);
                    me.highlighted.set(None);
                }
            }
        });
    }

    /// Puts a pending part 16pt below the viewport's start, once it and its
    /// row are laid out.
    fn align_part(self: &Rc<Self>) {
        let p = self.places.borrow();
        let Some(request) = p.pending_part.clone() else {
            return;
        };
        if p.disposed {
            return;
        }
        let (Some(row), Some(part)) = (
            p.rows.get(&request.id).copied(),
            p.parts
                .get(&request.id)
                .and_then(|m| m.get(&request.part))
                .copied(),
        ) else {
            return;
        };
        drop(p);
        let me = Rc::downgrade(self);
        spawn(async move {
            let row_at = row.measure();
            let part_at = part.measure();
            let (Some(row_at), Some(part_at)) = (row_at.await, part_at.await) else {
                return;
            };
            let Some(me) = me.upgrade() else { return };
            let p = me.places.borrow_mut();
            let current = p.pending_part.as_ref().is_some_and(|r| {
                r.id == request.id && r.part == request.part && r.version == p.jump_version
            });
            if p.disposed || !current {
                return;
            }
            drop(p);
            let Some(index) = me.index_of(&request.id) else {
                return;
            };
            me.places.borrow_mut().pending_part = None;
            let into = part_at.page.y.0 - row_at.page.y.0;
            me.list.scroll_to_index(
                index as u32,
                Percentage(0.0),
                px(PART_MARGIN - into - request.offset),
                false,
            );
        });
    }

    /// Measures where the reader is; tells the app when it listens.
    fn measure(self: &Rc<Self>, then: Option<Box<dyn FnOnce(Option<MessageScrollerPosition>)>>) {
        let serial = {
            let mut p = self.places.borrow_mut();
            p.serial += 1;
            p.serial
        };
        let me = Rc::downgrade(self);
        let list = self.list;
        spawn(async move {
            let at = list.measure_scroll_position().await;
            let Some(me) = me.upgrade() else { return };
            if me.places.borrow().disposed {
                return;
            }
            let position = at.and_then(|at| {
                me.keys
                    .with_untracked(|k| k.get(at.index as usize).cloned())
                    .map(|id| MessageScrollerPosition {
                        id,
                        offset: at.offset.0 as f64,
                    })
            });
            if me.places.borrow().serial == serial {
                me.state.update(|s| s.position = position.clone());
                if me.reports.get_untracked() {
                    (me.emit)(MessageScrollerEvent::PositionChange(
                        me.state.get_untracked(),
                    ));
                }
            }
            if let Some(then) = then {
                then(position);
            }
        });
    }

    /// Measures the watched views against the viewport, one pass at a time;
    /// a request during a pass runs one more.
    fn check_near(self: &Rc<Self>) {
        {
            let mut p = self.places.borrow_mut();
            if p.checking {
                p.recheck = true;
                return;
            }
            if p.disposed || p.watchers.is_empty() {
                return;
            }
            p.checking = true;
        }
        let me = Rc::downgrade(self);
        let list = self.list;
        spawn(async move {
            // Capture viewport and watched nodes together, before scroll or layout can move them.
            let Some(this) = me.upgrade() else { return };
            let viewport = list.measure();
            let watchers: Vec<_> = this
                .places
                .borrow()
                .watchers
                .iter()
                .map(|watcher| (watcher.clone(), watcher.node.measure()))
                .collect();
            drop(this);
            if let Some(viewport) = viewport.await {
                let top = viewport.page.y.0;
                let bottom = top + viewport.frame.size.height.0;
                for (watcher, bounds) in watchers {
                    let at = bounds.await;
                    let Some(this) = me.upgrade() else { return };
                    let live = {
                        let p = this.places.borrow();
                        !p.disposed && p.watchers.iter().any(|w| Rc::ptr_eq(w, &watcher))
                    };
                    let Some(at) = at.filter(|_| live) else {
                        continue;
                    };
                    let near = at.page.y.0 + at.frame.size.height.0 >= top - watcher.margin
                        && at.page.y.0 <= bottom + watcher.margin;
                    if near != watcher.near.get() {
                        watcher.near.set(near);
                        (watcher.change)(near);
                    }
                }
            }
            let Some(this) = me.upgrade() else { return };
            let again = {
                let mut p = this.places.borrow_mut();
                p.checking = false;
                std::mem::take(&mut p.recheck) && !p.disposed
            };
            if again {
                this.check_near();
            }
        });
    }

    fn on_scroll(self: &Rc<Self>, e: &ScrollEvent) {
        if self.places.borrow().disposed {
            return;
        }
        let distance = e.content_size.height.0 - e.size.height.0 - e.offset.y.0;
        let (down, dragging) = {
            let mut p = self.places.borrow_mut();
            let down = e.offset.y.0 >= p.last_offset;
            p.last_offset = e.offset.y.0;
            (down, p.dragging)
        };
        if dragging && !down {
            self.release_end();
        } else if down && distance <= 1.0 && self.auto_scroll.get_untracked() {
            self.holding_end.set(true);
        }
        let distance = distance as f64;
        self.state.update(|s| {
            s.distance = distance;
            s.scroll_offset = e.offset.y.0 as f64;
            s.content_height = e.content_size.height.0 as f64;
            s.at_end = distance <= AT_END;
            s.at_start = e.offset.y.0 <= 1.0;
        });
        if self.reports.get_untracked() {
            self.measure(None);
        }
        self.check_near();
    }

    fn on_layout(self: &Rc<Self>, height: f32, initial: Option<MessageScrollerPosition>) {
        let resized = {
            let mut p = self.places.borrow_mut();
            let resized = p.viewport_height != height;
            p.viewport_height = height;
            resized
        };
        let free = || {
            let p = self.places.borrow();
            self.holding_end.get_untracked()
                && !p.pending_anchor
                && self.active_anchor.get_untracked().is_none()
        };
        if resized && free() {
            let me = Rc::downgrade(self);
            set_timeout(Duration::ZERO, move || {
                if let Some(me) = me.upgrade() {
                    let p = me.places.borrow();
                    let free = !p.disposed
                        && me.holding_end.get_untracked()
                        && !p.pending_anchor
                        && me.active_anchor.get_untracked().is_none();
                    drop(p);
                    if free {
                        me.list.scroll_to_end(false);
                    }
                }
            });
        }
        self.update_spacer();
        let restore = {
            let mut p = self.places.borrow_mut();
            if p.disposed {
                return;
            }
            !std::mem::replace(&mut p.restored, true)
        };
        if restore && let Some(at) = initial {
            self.scroll_to_message(
                &at.id,
                MessageScrollerJump {
                    offset: Some(at.offset),
                    ..Default::default()
                },
            );
        }
        if self.reports.get_untracked() {
            self.measure(None);
        }
        self.check_near();
    }
}

/// The props of [`MessageScroller`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerProps {
    /// The messages' keys, in order: rows, their sizes and the reader's
    /// place follow them.
    #[prop(default = vec![])]
    pub keys: Prop<Vec<SharedString>>,
    /// Renders a message.
    pub render_item: Prop<Option<Renderer<MessageScrollerRow>>>,
    /// A message's height before it is measured, in points (default 120).
    #[prop(default = 120.0)]
    pub estimated_item_size: Prop<f64>,
    /// Where it opens without `initial_position` (default the end).
    #[prop(default)]
    pub initial_edge: Prop<MessageScrollerEdge>,
    /// Where it opens: a place kept from before (`measure_scroll_position`).
    pub initial_position: Prop<Option<MessageScrollerPosition>>,
    /// Holds the end again when the reader comes back to it (default yes).
    #[prop(default = true)]
    pub auto_scroll: Prop<bool>,
    /// A newly inserted message to put at the top, with room kept under it
    /// for its reply.
    pub scroll_anchor: Prop<Option<SharedString>>,
    /// What screen readers call it (default "Messages").
    pub label: Prop<Option<SharedString>>,
    /// Earlier messages are loading: no second `LoadMoreAtStart`.
    #[prop(default)]
    pub loading_earlier: Prop<bool>,
    /// Tells `PositionChange` (the app listens).
    #[prop(default)]
    pub reports_position: Prop<bool>,
    /// Optional content rendered before the first message.
    pub header: Prop<Option<Slot>>,
    /// Optional content rendered after the last message (above the anchor spacer).
    pub footer: Prop<Option<Slot>>,
    /// Optional content rendered when `keys` is empty.
    pub empty: Prop<Option<Slot>>,
    /// Which scroller this is, for the parts a TSX row makes (TSX's
    /// `MessageScrollerPart` `scroller`); made up when not given.
    pub instance: Prop<Option<f64>>,
    /// Its test id; a message's row is `<testID>:message:<key>`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`MessageScroller`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerEvent {
    /// The reader came near the start (`onLoadMoreAtStart`).
    LoadMoreAtStart,
    /// The reader's place changed (`onPositionChange`; with
    /// `reports_position`).
    #[args(state)]
    PositionChange(MessageScrollerState),
    /// What `measure_scroll_position` found.
    #[args(position)]
    Measured(Option<MessageScrollerPosition>),
}

/// The methods of a [`MessageScroller`]'s ref (agentui's
/// `useMessageScroller()`).
pub struct MessageScrollerMethods {
    scroller: Rc<Scroller>,
}

#[methods]
impl MessageScrollerMethods {
    /// Focuses the list (the keys then scroll it).
    pub fn focus(&self) {
        if !self.scroller.places.borrow().disposed {
            self.scroller.list.focus();
        }
    }

    /// To the end, following it again.
    pub fn scroll_to_end(&self) {
        self.scroller.scroll_to_end();
    }

    /// To the start.
    pub fn scroll_to_start(&self) {
        self.scroller.scroll_to_start();
    }

    /// To the message `id` (nothing when there is none).
    pub fn scroll_to_message(&self, id: SharedString, jump: Option<MessageScrollerJump>) {
        self.scroller
            .scroll_to_message(&id, jump.unwrap_or_default());
    }

    /// Back to a place kept from before.
    pub fn restore(&self, position: MessageScrollerPosition) {
        self.scroller.scroll_to_message(
            &position.id,
            MessageScrollerJump {
                offset: Some(position.offset),
                ..Default::default()
            },
        );
    }

    /// Measures where the reader is: `Measured` tells it.
    pub fn measure_scroll_position(&self) {
        let me = Rc::downgrade(&self.scroller);
        self.scroller.measure(Some(Box::new(move |position| {
            if let Some(me) = me.upgrade() {
                (me.emit)(MessageScrollerEvent::Measured(position));
            }
        })));
    }
}

/// agentui's `MessageScroller`: a conversation's messages, keyed and
/// recycled. Opens at the end and holds it as replies stream in; scrolled
/// up, what is read stays where it is, history coming above included.
/// Remake it to change conversations; keep its position to come back.
#[component(methods = MessageScrollerMethods)]
pub fn MessageScroller(
    props: MessageScrollerProps,
    cx: Scope<MessageScrollerEvent>,
) -> impl IntoElement {
    let list = element_ref();
    let keys = computed(move || props.keys.get());
    let initial_end = untracked(|| {
        props.initial_position.get().is_none()
            && props.initial_edge.get() == MessageScrollerEdge::End
    });
    let scroller = Rc::new(Scroller {
        list,
        keys,
        estimate: props.estimated_item_size,
        auto_scroll: props.auto_scroll,
        holding_end: signal(initial_end),
        active_anchor: signal(None),
        spacer: signal(0.0),
        highlighted: signal(None),
        mark: animated_value(0.0),
        // Opened at its start, it is there before any scroll is reported.
        state: signal(MessageScrollerState {
            at_end: initial_end,
            at_start: untracked(|| {
                props.initial_position.get().is_none()
                    && props.initial_edge.get() == MessageScrollerEdge::Start
            }),
            ..Default::default()
        }),
        reports: props.reports_position,
        emit: Box::new(move |e| cx.emit(e)),
        places: RefCell::new(Places::default()),
    });
    let instance = untracked(|| props.instance.get())
        .map_or_else(|| NEXT.with(|n| n.replace(n.get() + 1)), |id| id as u64);
    SCROLLERS.with(|s| s.borrow_mut().insert(instance, Rc::downgrade(&scroller)));
    notify(instance);
    provide_context(ScrollerContext(Rc::downgrade(&scroller)));
    let scroller_width = signal(0.0f32);
    provide_context(MessageScrollerWidth(scroller_width));
    provide_context(super::code_chunks::ParentList(Some(scroller.list)));
    {
        let state = scroller.state;
        provide_context(crate::components::clamp::ClampScroll {
            viewport: scroller.list,
            offset: computed(move || state.with(|s| s.scroll_offset)),
        });
    }
    {
        let scroller = scroller.clone();
        cleanup(move || {
            let mut p = scroller.places.borrow_mut();
            p.disposed = true;
            p.serial += 1;
            p.mark_version += 1;
            p.rows.clear();
            p.parts.clear();
            p.heights.clear();
            p.seen.clear();
            p.watchers.clear();
            let removed = SCROLLERS.with(|s| {
                let mut s = s.borrow_mut();
                let mine = s
                    .get(&instance)
                    .is_some_and(|w| w.ptr_eq(&Rc::downgrade(&scroller)));
                if mine {
                    s.remove(&instance);
                }
                mine
            });
            drop(p);
            if removed {
                notify(instance);
            }
        });
    }
    cx.methods(MessageScrollerMethods {
        scroller: scroller.clone(),
    });
    // Rows and their anchor can come in either order within one update.
    {
        let scroller = scroller.clone();
        effect(move || {
            keys.with(|_| ());
            let anchor = props.scroll_anchor.get();
            untracked(|| scroller.update_spacer());
            let me = Rc::downgrade(&scroller);
            set_timeout(Duration::ZERO, move || {
                if let Some(me) = me.upgrade()
                    && !me.places.borrow().disposed
                    && props.scroll_anchor.get_untracked() == anchor
                {
                    me.keys_changed(anchor);
                }
            });
        });
    }
    let row = {
        let scroller = scroller.clone();
        let render = props.render_item;
        let test_id = untracked(|| props.test_id.get());
        move |at: Position| message_row(scroller.clone(), render, test_id.clone(), at)
    };
    let s = scroller.clone();
    let holding = scroller.holding_end;
    let spacer = scroller.spacer;
    let spacer_view = {
        let s = s.clone();
        view()
            .h(move || px(spacer.get()))
            .on_layout(move |_: &Bounds<Points>| {
                s.align_anchor();
                let anchor = s.active_anchor.get_untracked();
                let mut p = s.places.borrow_mut();
                if anchor.is_some_and(|a| p.heights.contains_key(&a)) {
                    p.pending_anchor = false;
                }
            })
    };
    let footer_view = {
        let s_layout = s.clone();
        view()
            .child(when(
                move || props.footer.with(Option::is_some),
                move || {
                    let s_layout = s_layout.clone();
                    view()
                        .on_layout(move |b: &Bounds<Points>| {
                            let h = b.size.height.0;
                            let changed = {
                                let mut p = s_layout.places.borrow_mut();
                                if (p.footer_height - h).abs() > 0.5 {
                                    p.footer_height = h;
                                    true
                                } else {
                                    false
                                }
                            };
                            if changed {
                                s_layout.update_spacer();
                            }
                        })
                        .child(props.footer.place(|e| e))
                },
            ))
            .child(spacer_view)
    };
    // A held end survives geometry changes while rows are rebuilt; not held,
    // nothing is followed (TSX's `autoscrollToBottomThreshold: undefined`).
    // nsh's builder sets a threshold only, so the binding (the first of the
    // list's, run on the list's static config) takes a config whose only
    // field is a threshold, or leaves it as it is.
    let mut follow =
        crate::scroll::virtual_list(|| 0usize, |_: Position| view()).follow_end(px(f32::MAX));
    let follow = *follow.config();
    let mut list_el = crate::scroll::virtual_list(move || keys.with(Vec::len), row);
    list_el = list_el.layout(
        move || spacer.get() <= 0.0 && holding.get(),
        move |c, on: bool| {
            if on {
                *c = follow;
            }
        },
    );
    let mut list_el = list_el
        .keys(move || keys.get())
        .element_ref(&list)
        .focusable(true)
        .focus_visible(|s| {
            s.ring(px(3.0))
                .ring_inset()
                .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
        })
        .optional_label(move || Some(props.label.get().unwrap_or_else(|| "Messages".into())))
        .estimated_item_size(move || px(props.estimated_item_size.get() as f32))
        .footer(footer_view)
        .on_load_more_at_start({
            let s = s.clone();
            move || {
                if !s.places.borrow().disposed && !props.loading_earlier.get_untracked() {
                    cx.emit(MessageScrollerEvent::LoadMoreAtStart);
                }
            }
        })
        .on_scroll({
            let s = s.clone();
            move |e: &ScrollEvent| s.on_scroll(e)
        })
        .on_wheel({
            let s = s.clone();
            move |e: &WheelEvent| {
                let up = match e.delta {
                    WheelDelta::Points(p) => p.y.0 < 0.0,
                    WheelDelta::Lines(l) => l.y < 0.0,
                };
                if up {
                    s.release_end();
                }
            }
        })
        .on_key_down({
            let s = s.clone();
            move |e: &KeyEvent| {
                if matches!(e.key.as_ref(), "ArrowUp" | "PageUp" | "Home") {
                    s.release_end();
                }
            }
        })
        .on_scroll_drag_start({
            let s = s.clone();
            move |_: &Point<Points>| s.places.borrow_mut().dragging = true
        })
        .on_scroll_drag_end({
            let s = s.clone();
            move |_: &Point<Points>| s.places.borrow_mut().dragging = false
        })
        .on_layout({
            let s = s.clone();
            move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if (scroller_width.get_untracked() - w).abs() > 0.5 {
                    scroller_width.set(w);
                }
                let initial = untracked(|| props.initial_position.get());
                s.on_layout(b.size.height.0, initial)
            }
        })
        .flex_1()
        .min_h_0();
    if untracked(|| props.header.with(Option::is_some)) {
        list_el = list_el.header(props.header.place(|e| e));
    }
    if untracked(|| props.empty.with(Option::is_some)) {
        list_el = list_el.empty(props.empty.place(|e| e));
    }
    if initial_end {
        list_el = list_el.initial_scroll_at_end();
    }
    if let Some(id) = untracked(|| props.test_id.get()) {
        list_el = list_el.test_id(&id);
    }
    list_el
}

/// A message's row: its key's content, its height told to the scroller,
/// marked while highlighted.
fn message_row(
    scroller: Rc<Scroller>,
    render: Prop<Option<Renderer<MessageScrollerRow>>>,
    test_id: Option<SharedString>,
    at: Position,
) -> AnyElement {
    let keys = scroller.keys;
    let key = computed(move || {
        keys.with(|k| k.get(at.index()).cloned())
            .unwrap_or_default()
    });
    let node = element_ref();
    {
        let s = Rc::downgrade(&scroller);
        effect(move || {
            let id = key.get();
            let Some(me) = s.upgrade() else { return };
            me.places.borrow_mut().rows.insert(id.clone(), node);
            let s = s.clone();
            cleanup(move || {
                if let Some(me) = s.upgrade() {
                    let mut p = me.places.borrow_mut();
                    if p.rows.get(&id).is_some_and(|n| *n == node) {
                        p.rows.remove(&id);
                    }
                }
            });
        });
    }
    let highlighted = scroller.highlighted;
    let mark = scroller.mark;
    let marked = move || highlighted.with(|h| h.as_ref() == Some(&key.get()));
    let weak = Rc::downgrade(&scroller);
    // A recycled cell showing another message is that message's row.
    dynamic(move || {
        let id = key.get();
        let s = weak.clone();
        let mut row = view()
            .element_ref(&node)
            .relative()
            .min_w_0()
            .flex_shrink_0()
            .on_layout(move |b: &Bounds<Points>| {
                let Some(me) = s.upgrade() else { return };
                let id = key.get_untracked();
                let height = b.size.height.0;
                {
                    let mut p = me.places.borrow_mut();
                    if p.heights.get(&id) == Some(&height) {
                        return;
                    }
                    p.heights.insert(id, height);
                }
                me.update_spacer();
                me.align_part();
            })
            // agentui's `data-highlighted:bg-accent animate-highlight`, under the content.
            .child(when(marked, move || {
                view()
                    .absolute()
                    .inset_0()
                    .rounded(px(number::radius_xl()))
                    .bg(color::accent())
                    .bind_opacity(&mark)
                    .pointer_events(PointerEvents::None)
            }))
            .child(
                untracked(|| render.get())
                    .map(|r| r.render(id.clone(), MessageScrollerRow { key: id.clone() })),
            );
        if let Some(t) = &test_id {
            row = row.test_id(&format!("{t}:message:{id}"));
        }
        row
    })
}

/// The props of [`MessageScrollerPart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerPartProps {
    /// The scroller's `instance` (TSX rows); without one, the scroller
    /// around it.
    pub scroller: Prop<Option<f64>>,
    /// The message it is part of.
    #[prop(default)]
    pub message_id: Prop<SharedString>,
    /// Its name, for `scroll_to_message`'s `part`.
    #[prop(default)]
    pub part: Prop<SharedString>,
    /// What it shows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// agentui's `[data-part-id]`: a part of a message `scroll_to_message` can
/// take the reader to (an AgentTurn's step). Open the folds around it
/// before jumping.
#[component]
pub fn MessageScrollerPart(props: MessageScrollerPartProps) -> impl IntoElement {
    let node = element_ref();
    let scroller = scroller_of(untracked(|| props.scroller.get())).map(|s| Rc::downgrade(&s));
    effect(move || {
        let id = props.message_id.get();
        let part = props.part.get();
        let Some(s) = scroller.as_ref().and_then(Weak::upgrade) else {
            return;
        };
        s.places
            .borrow_mut()
            .parts
            .entry(id.clone())
            .or_default()
            .insert(part.clone(), node);
        s.align_part();
        let s = Rc::downgrade(&s);
        cleanup(move || {
            if let Some(s) = s.upgrade() {
                let mut p = s.places.borrow_mut();
                if let Some(entries) = p.parts.get_mut(&id) {
                    if entries.get(&part).is_some_and(|n| *n == node) {
                        entries.remove(&part);
                    }
                    if entries.is_empty() {
                        p.parts.remove(&id);
                    }
                }
            }
        });
    });
    view().element_ref(&node).child(props.children)
}

/// The props of [`MessageScrollerNear`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerNearProps {
    /// What it shows now (a recycled row's message): when it changes, the
    /// previous one is told it left.
    pub id: Prop<Option<SharedString>>,
    /// How near counts, in points (default 400, agentui's lazy media).
    #[prop(default = 400.0)]
    pub margin: Prop<f64>,
    /// The scroller's `instance`; without one, the scroller around it.
    pub scroller: Prop<Option<f64>>,
    /// What it shows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`MessageScrollerNear`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerNearEvent {
    /// It came within `margin` of the viewport, or left (`onNearChange`).
    #[args(near, id)]
    NearChange(bool, Option<SharedString>),
}

/// Tells when its content comes within `margin` points of the viewport of
/// the scroller around it, and when it leaves; outside a scroller it is
/// near at once. For loading what a reader is about to see.
#[component]
pub fn MessageScrollerNear(
    props: MessageScrollerNearProps,
    cx: Scope<MessageScrollerNearEvent>,
) -> impl IntoElement {
    let node = element_ref();
    let scroller = scroller_of(untracked(|| props.scroller.get())).map(|s| Rc::downgrade(&s));
    let check = scroller.clone();
    effect(move || {
        let id = props.id.get();
        let margin = props.margin.get() as f32;
        let Some(s) = scroller.as_ref().and_then(Weak::upgrade) else {
            set_timeout(Duration::ZERO, move || {
                cx.emit(MessageScrollerNearEvent::NearChange(true, id))
            });
            return;
        };
        let told = id.clone();
        let watcher = Rc::new(Watcher {
            node,
            margin,
            near: Cell::new(false),
            change: Box::new(move |near| {
                cx.emit(MessageScrollerNearEvent::NearChange(near, told.clone()))
            }),
        });
        s.places.borrow_mut().watchers.push(watcher.clone());
        s.check_near();
        let s = Rc::downgrade(&s);
        cleanup(move || {
            if let Some(s) = s.upgrade() {
                s.places
                    .borrow_mut()
                    .watchers
                    .retain(|w| !Rc::ptr_eq(w, &watcher));
            }
            if watcher.near.get() {
                cx.emit(MessageScrollerNearEvent::NearChange(false, id));
            }
        });
    });
    view()
        .element_ref(&node)
        .on_layout(move |_: &Bounds<Points>| {
            if let Some(s) = check.as_ref().and_then(Weak::upgrade) {
                s.check_near();
            }
        })
        .child(props.children)
}

/// The props of [`MessageScrollerButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerButtonProps {
    /// The scroller's `instance`; without one, reads the enclosing scroller context.
    pub scroller: Prop<Option<f64>>,
    /// Explicit scroller position state (when passed from outside a scroller).
    pub state: Prop<Option<MessageScrollerState>>,
    /// `"end"` (default) or `"start"`.
    #[prop(default)]
    pub direction: Prop<crate::conversation::scroller::MessageScrollerDirection>,
    /// Optional summary of what waits past the edge (e.g. `"2 queued"`).
    pub summary: Prop<Option<SharedString>>,
    /// Accessible & visible button labels.
    #[prop(default)]
    pub labels: Prop<crate::conversation::scroller::MessageScrollerButtonLabels>,
    /// Optional explicit visibility override.
    pub visible: Prop<Option<bool>>,
    /// Optional test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of [`MessageScrollerButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerButtonEvent {
    /// The button was pressed.
    Press,
}

/// agentui's `MessageScrollerButton`: floating jump button that scrolls its
/// [`MessageScroller`] to the end or start and focuses the list.
#[component]
pub fn MessageScrollerButton(
    props: MessageScrollerButtonProps,
    cx: Scope<MessageScrollerButtonEvent>,
) -> impl IntoElement {
    use crate::conversation::scroller::MessageScrollerDirection;
    use crate::ui::icon::{IconName, glyph_stroked};
    use crate::ui::text::{TextSize, TextTone, TextWeight, text as ui_text};

    let start = move || props.direction.get() == MessageScrollerDirection::Start;
    let visible = computed(move || {
        if let Some(v) = props.visible.get() {
            return v;
        }
        let state = props
            .state
            .get()
            .or_else(|| scroller_of(props.scroller.get()).map(|s| s.state.get()));
        match state {
            Some(st) => {
                if start() {
                    !st.at_start
                } else {
                    !st.at_end
                }
            }
            None => false,
        }
    });
    let label = computed(move || {
        let l = props.labels.get();
        if start() {
            l.scroll_to_start
        } else {
            l.scroll_to_end
        }
    });
    let accessible_name = computed(move || match props.summary.get() {
        Some(s) if !s.is_empty() => SharedString::from(format!("{} {s}", label.get())),
        _ => label.get(),
    });
    crate::components::floating_button::floating_button()
        .visible(move || Some(visible.get()))
        .accessibility_label(move || Some(accessible_name.get()))
        .when_some(untracked(|| props.test_id.get()), |e, id| e.test_id(&id))
        .max_w(relative(0.9))
        .min_w_0()
        .overflow_hidden()
        .on_press(move || {
            if let Some(s) = scroller_of(props.scroller.get_untracked()) {
                if start() {
                    s.scroll_to_start();
                } else {
                    s.scroll_to_end();
                }
                if !s.places.borrow().disposed {
                    s.list.focus();
                }
            }
            cx.emit(MessageScrollerButtonEvent::Press);
        })
        .child(
            glyph_stroked(
                move || {
                    if start() {
                        IconName::ArrowUp02
                    } else {
                        IconName::ArrowDown02
                    }
                },
                None,
                "2",
            )
            .flex_shrink_0()
            .size_3p5(),
        )
        .child(
            ui_text()
                .size(TextSize::Xs)
                .tone(TextTone::Inherit)
                .weight(TextWeight::Medium)
                .flex_shrink_0()
                .child(text(move || label.get())),
        )
        .child(when(
            move || {
                props
                    .summary
                    .with(|s| s.as_deref().is_some_and(|t| !t.is_empty()))
            },
            move || {
                ui_text()
                    .size(TextSize::Xs)
                    .tone(TextTone::Muted)
                    .flex_shrink(1.0)
                    .min_w_0()
                    .truncate()
                    .child(text(move || {
                        SharedString::from(format!("· {}", props.summary.get().unwrap_or_default()))
                    }))
            },
        ))
}

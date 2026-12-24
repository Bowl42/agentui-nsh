//! ComposerQueue: agentui's `src/components/composer-queue.tsx`, written by
//! hand: the messages queued
//! while a turn runs, on a shelf over the composer, and the manager of them
//! all in a dialog. The app owns the queue: the shelf shows `items` and asks
//! for changes by its events. agentui reorders by pointer events on a
//! handle and the rows' DOM offsets; here the handle claims the touches (a
//! mouse's too: nsh's responder, React Native's PanResponder), each row
//! reports its box as it is laid out, and the rows the drag passes make
//! room by a translation, as agentui's.
// tsx2rs-override: src/components/composer-queue.tsx#ComposerQueue
// source-sha256: a14e90d2d3b0d41de433123be5540e1555cfc0ca327f1127f387d4bc6705d49e
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    LineHeight, LiveRegion,
    element::{ResponderEvent, TouchClaim},
    keymap::When,
    prelude::*,
};

use crate::scroll::scroll;
use crate::{
    func::Func,
    platform::is_desktop,
    popup::{ModalLook, ModalPlace, Naming, Popup, PopupParts},
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        checkbox::checkbox,
        icon::{IconName, IconTone, glyph_stroked},
        tooltip::tooltip,
    },
};

/// What a queued file is (agentui's `QueuedAttachment["kind"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum QueuedAttachmentKind {
    /// A file: a file icon.
    #[default]
    File,
    /// A picture: its thumbnail (`src`), else a picture icon.
    Image,
}

/// A file that goes with a queued message (agentui's `QueuedAttachment`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct QueuedAttachment {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub name: SharedString,
    /// A file or a picture.
    #[prop(default)]
    pub kind: QueuedAttachmentKind,
    /// A picture's thumbnail.
    #[prop(skip_none)]
    pub src: Option<SharedString>,
}

/// A message waiting to be sent after the running turn (agentui's
/// `QueuedMessage`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct QueuedMessage {
    /// Its id.
    pub id: SharedString,
    /// The message as plain text, as the row shows it.
    pub text: SharedString,
    /// The files that go with it.
    #[prop(default)]
    pub attachments: Vec<QueuedAttachment>,
    /// When it was queued, as the app writes it (`"2m"`), in the manager.
    #[prop(skip_none)]
    pub time: Option<SharedString>,
    /// Before its text, 14 points in grey (agentui's `icon` node): what
    /// marks a command queued among messages.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Who or where it comes from, when not the reader (agentui's `from`):
    /// its words, read with the row's buttons; drawn by `render_from` where
    /// the app gives it (a link to the sender), else as these words.
    #[prop(skip_none)]
    pub from: Option<SharedString>,
    /// `false` where it has no text to edit (a command): no edit button nor
    /// E key on it.
    #[prop(default = true)]
    pub editable: bool,
}

impl Default for QueuedMessage {
    fn default() -> Self {
        Self {
            id: SharedString::default(),
            text: SharedString::default(),
            attachments: Vec::new(),
            time: None,
            icon: None,
            from: None,
            editable: true,
        }
    }
}

/// agentui's `ComposerQueueLabels`: its words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerQueueLabels {
    /// The shelf's name (`"3 queued"`).
    #[prop(default = ComposerQueueLabels::default().queued)]
    pub queued: Func<dyn Fn(f64) -> SharedString>,
    /// After `queued`, in grey: when they go (none by default).
    #[prop(skip_none)]
    pub queued_detail: Option<SharedString>,
    /// While one is edited (`"Editing queued message 2"`).
    #[prop(default = ComposerQueueLabels::default().editing)]
    pub editing: Func<dyn Fn(f64) -> SharedString>,
    /// After `editing`, in grey (`"Esc puts it back"`).
    #[prop(default = ComposerQueueLabels::default().editing_detail)]
    pub editing_detail: SharedString,
    /// Paused (`"Queue paused"`).
    #[prop(default = ComposerQueueLabels::default().paused)]
    pub paused: SharedString,
    /// The rest folded (`"3 more"`).
    #[prop(default = ComposerQueueLabels::default().more)]
    pub more: Func<dyn Fn(f64) -> SharedString>,
    /// Folding them again (`"Show less"`).
    #[prop(default = ComposerQueueLabels::default().less)]
    pub less: SharedString,
    /// Clear, while paused (`"Clear"`).
    #[prop(default = ComposerQueueLabels::default().clear)]
    pub clear: SharedString,
    /// Clear all, past a few (`"Clear all"`).
    #[prop(default = ComposerQueueLabels::default().clear_all)]
    pub clear_all: SharedString,
    /// The manager's Pause (`"Pause"`).
    #[prop(default = ComposerQueueLabels::default().pause)]
    pub pause: SharedString,
    /// Resume (`"Resume"`).
    #[prop(default = ComposerQueueLabels::default().resume)]
    pub resume: SharedString,
    /// Cancel an edit (`"Cancel"`).
    #[prop(default = ComposerQueueLabels::default().cancel)]
    pub cancel: SharedString,
    /// Save an edit (`"Save"`).
    #[prop(default = ComposerQueueLabels::default().save)]
    pub save: SharedString,
    /// Open the manager (`"Manage queue"`).
    #[prop(default = ComposerQueueLabels::default().manage)]
    pub manage: SharedString,
    /// A row's handle (`"Move message 2"`).
    #[prop(rename = "move", default = ComposerQueueLabels::default().move_)]
    pub move_: Func<dyn Fn(f64) -> SharedString>,
    /// Edit (`"Edit"`).
    #[prop(default = ComposerQueueLabels::default().edit)]
    pub edit: SharedString,
    /// Send now (`"Send now"`).
    #[prop(default = ComposerQueueLabels::default().send_now)]
    pub send_now: SharedString,
    /// Send the selection next (`"Send next"`).
    #[prop(default = ComposerQueueLabels::default().send_next)]
    pub send_next: SharedString,
    /// Remove (`"Remove"`).
    #[prop(default = ComposerQueueLabels::default().remove)]
    pub remove: SharedString,
    /// Move to the top (`"Move to top"`).
    #[prop(default = ComposerQueueLabels::default().move_to_top)]
    pub move_to_top: SharedString,
    /// Move to the bottom (`"Move to bottom"`).
    #[prop(default = ComposerQueueLabels::default().move_to_bottom)]
    pub move_to_bottom: SharedString,
    /// The first one going out (`"Sending…"`).
    #[prop(default = ComposerQueueLabels::default().sending)]
    pub sending: SharedString,
    /// A row just come in (`"Queued"`).
    #[prop(default = ComposerQueueLabels::default().just_queued)]
    pub just_queued: SharedString,
    /// A message's files (`"2 files"`).
    #[prop(default = ComposerQueueLabels::default().files)]
    pub files: Func<dyn Fn(f64) -> SharedString>,
    /// A message's pictures, in the manager (`"2 images"`).
    #[prop(default = ComposerQueueLabels::default().images)]
    pub images: Func<dyn Fn(f64) -> SharedString>,
    /// Said as one comes in (`"Queued: …"`).
    #[prop(default = ComposerQueueLabels::default().announce_queued)]
    pub announce_queued: Func<dyn Fn(SharedString) -> SharedString>,
    /// Said as one moves (`"Moved to position 2 of 4"`).
    #[prop(default = ComposerQueueLabels::default().announce_moved)]
    pub announce_moved: Func<dyn Fn(f64, f64) -> SharedString>,
    /// Said as some go (`"Removed from the queue"`).
    #[prop(default = ComposerQueueLabels::default().announce_removed)]
    pub announce_removed: Func<dyn Fn(f64) -> SharedString>,
    /// The manager's title (`"Queue"`).
    #[prop(default = ComposerQueueLabels::default().title)]
    pub title: SharedString,
    /// How many, after the title (`"4 messages"`).
    #[prop(default = ComposerQueueLabels::default().messages)]
    pub messages: Func<dyn Fn(f64) -> SharedString>,
    /// The manager's search (`"Filter"`).
    #[prop(default = ComposerQueueLabels::default().filter)]
    pub filter: SharedString,
    /// The selection bar (`"3 selected"`).
    #[prop(default = ComposerQueueLabels::default().selected)]
    pub selected: Func<dyn Fn(f64) -> SharedString>,
    /// At the selection bar's end, in grey (`"Esc to clear"`).
    #[prop(default = ComposerQueueLabels::default().clear_selection)]
    pub clear_selection: SharedString,
    /// A row's checkbox (`"Select message 2"`).
    #[prop(default = ComposerQueueLabels::default().select)]
    pub select: Func<dyn Fn(f64) -> SharedString>,
    /// How many the search shows (`"2 of 4"`).
    #[prop(default = ComposerQueueLabels::default().shown)]
    pub shown: Func<dyn Fn(f64, f64) -> SharedString>,
    /// None found (`"No messages match"`).
    #[prop(default = ComposerQueueLabels::default().empty)]
    pub empty: SharedString,
    /// Close the manager (`"Close"`).
    #[prop(default = ComposerQueueLabels::default().close)]
    pub close: SharedString,
    /// The keys' foot: moving the focus (`"move"`).
    #[prop(default = ComposerQueueLabels::default().keys_move)]
    pub keys_move: SharedString,
    /// Reordering (`"reorder"`).
    #[prop(default = ComposerQueueLabels::default().keys_reorder)]
    pub keys_reorder: SharedString,
    /// Selecting (`"select"`).
    #[prop(default = ComposerQueueLabels::default().keys_select)]
    pub keys_select: SharedString,
    /// Editing (`"edit"`).
    #[prop(default = ComposerQueueLabels::default().keys_edit)]
    pub keys_edit: SharedString,
    /// Removing (`"remove"`).
    #[prop(default = ComposerQueueLabels::default().keys_remove)]
    pub keys_remove: SharedString,
    /// Sending now (`"send now"`).
    #[prop(default = ComposerQueueLabels::default().keys_send_now)]
    pub keys_send_now: SharedString,
}

fn count(n: f64, one: &'static str, many: &str) -> SharedString {
    if n == 1.0 {
        one.into()
    } else {
        format!("{n} {many}").into()
    }
}

impl Default for ComposerQueueLabels {
    fn default() -> Self {
        Self {
            queued: Func(Rc::new(|n: f64| format!("{n} queued").into())),
            queued_detail: None,
            editing: Func(Rc::new(|n: f64| {
                format!("Editing queued message {n}").into()
            })),
            editing_detail: "Esc puts it back".into(),
            paused: "Queue paused".into(),
            more: Func(Rc::new(|n: f64| format!("{n} more").into())),
            less: "Show less".into(),
            clear: "Clear".into(),
            clear_all: "Clear all".into(),
            pause: "Pause".into(),
            resume: "Resume".into(),
            cancel: "Cancel".into(),
            save: "Save".into(),
            manage: "Manage queue".into(),
            move_: Func(Rc::new(|n: f64| format!("Move message {n}").into())),
            edit: "Edit".into(),
            send_now: "Send now".into(),
            send_next: "Send next".into(),
            remove: "Remove".into(),
            move_to_top: "Move to top".into(),
            move_to_bottom: "Move to bottom".into(),
            sending: "Sending…".into(),
            just_queued: "Queued".into(),
            files: Func(Rc::new(|n: f64| count(n, "1 file", "files"))),
            images: Func(Rc::new(|n: f64| count(n, "1 image", "images"))),
            announce_queued: Func(Rc::new(|t: SharedString| format!("Queued: {t}").into())),
            announce_moved: Func(Rc::new(|p: f64, n: f64| {
                format!("Moved to position {p} of {n}").into()
            })),
            announce_removed: Func(Rc::new(|n: f64| {
                if n == 1.0 {
                    "Removed from the queue".into()
                } else {
                    format!("Removed {n} from the queue").into()
                }
            })),
            title: "Queue".into(),
            messages: Func(Rc::new(|n: f64| count(n, "1 message", "messages"))),
            filter: "Filter".into(),
            selected: Func(Rc::new(|n: f64| format!("{n} selected").into())),
            clear_selection: "Esc to clear".into(),
            select: Func(Rc::new(|n: f64| format!("Select message {n}").into())),
            shown: Func(Rc::new(|s: f64, n: f64| format!("{s} of {n}").into())),
            empty: "No messages match".into(),
            close: "Close".into(),
            keys_move: "move".into(),
            keys_reorder: "reorder".into(),
            keys_select: "select".into(),
            keys_edit: "edit".into(),
            keys_remove: "remove".into(),
            keys_send_now: "send now".into(),
        }
    }
}

/// Results of the TSX function labels. Count arrays include zero. Position
/// arrays reserve slot zero for an empty string and start at one. New message
/// announcements follow the same order as `items`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ComposerQueueFormatted {
    /// Shelf title for the current queue length.
    pub queued: Option<SharedString>,
    /// The collapsed shelf's remaining message count.
    pub more: Option<SharedString>,
    /// Checkbox names by one-based message position.
    pub select: Option<Vec<SharedString>>,
    /// Selection bar names by number selected.
    pub selected: Option<Vec<SharedString>>,
    /// Reorder handle names by one-based message position.
    pub handle: Option<Vec<SharedString>>,
    /// Attachment counts by number of files.
    pub files: Option<Vec<SharedString>>,
    /// Reorder announcements by one-based destination.
    pub moved: Option<Vec<SharedString>>,
    /// New message announcements by zero-based item index.
    pub added: Option<Vec<SharedString>>,
    /// Editing message names by one-based position.
    pub editing: Option<Vec<SharedString>>,
    /// Image counts by number of images.
    pub images: Option<Vec<SharedString>>,
    /// Message counts by queue length.
    pub messages: Option<Vec<SharedString>>,
    /// Filter summary by visible count for this queue length.
    pub shown: Option<Vec<SharedString>>,
    /// Removal announcements by number removed.
    pub announce_removed: Option<Vec<SharedString>>,
    /// Spoken confirmation of removal.
    pub removed: Option<SharedString>,
}

type CountLabel = Func<dyn Fn(f64) -> SharedString>;

fn indexed(values: Option<Vec<SharedString>>, fallback: CountLabel) -> CountLabel {
    let Some(values) = values else {
        return fallback;
    };
    Func(Rc::new(move |n: f64| {
        values
            .get(n as usize)
            .cloned()
            .unwrap_or_else(|| fallback(n))
    }))
}

impl ComposerQueueFormatted {
    fn apply(self, mut labels: ComposerQueueLabels) -> ComposerQueueLabels {
        labels.select = indexed(self.select, labels.select);
        labels.selected = indexed(self.selected, labels.selected);
        labels.move_ = indexed(self.handle, labels.move_);
        labels.files = indexed(self.files, labels.files);
        if let Some(words) = self.queued {
            labels.queued = Func(Rc::new(move |_| words.clone()));
        }
        if let Some(words) = self.more {
            labels.more = Func(Rc::new(move |_| words.clone()));
        }
        if let Some(words) = self.removed {
            labels.announce_removed = Func(Rc::new(move |_| words.clone()));
        }
        labels.editing = indexed(self.editing, labels.editing);
        labels.images = indexed(self.images, labels.images);
        labels.messages = indexed(self.messages, labels.messages);
        labels.announce_removed = indexed(self.announce_removed, labels.announce_removed);
        if let Some(values) = self.shown {
            let fallback = labels.shown;
            labels.shown = Func(Rc::new(move |shown: f64, count| {
                values
                    .get(shown as usize)
                    .cloned()
                    .unwrap_or_else(|| fallback(shown, count))
            }));
        }
        if let Some(values) = self.moved {
            let fallback = labels.announce_moved;
            labels.announce_moved = Func(Rc::new(move |position: f64, count| {
                values
                    .get(position as usize)
                    .cloned()
                    .unwrap_or_else(|| fallback(position, count))
            }));
        }
        labels
    }
}

/// The props of [`ComposerQueue`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerQueueProps {
    /// The queue, in the order it is sent. The app owns it.
    pub items: Prop<Vec<QueuedMessage>>,
    /// The message being edited in the composer, shown struck through.
    pub editing: Prop<Option<SharedString>>,
    /// The first message is being sent.
    #[prop(default)]
    pub sending: Prop<bool>,
    /// The queue waits instead of sending when a turn ends.
    #[prop(default)]
    pub paused: Prop<bool>,
    /// Why it is paused (`"the last turn stopped with an error"`).
    pub paused_reason: Prop<Option<SharedString>>,
    /// What runs now, in the manager (agentui's `status`).
    pub status: Prop<Option<Slot>>,
    /// After `status`, in grey (agentui's `statusDetail`).
    pub status_detail: Prop<Option<Slot>>,
    /// More messages than this show only the first and how many more.
    #[prop(default = 3.0)]
    pub collapse_after: Prop<f64>,
    /// It can be reordered: the `Reorder` event (agentui's `onReorder`
    /// given; Rust cannot see a handler).
    #[prop(default)]
    pub reorderable: Prop<bool>,
    /// A message can go back to the composer: the `Edit` event (`onEdit`).
    #[prop(default)]
    pub edits: Prop<bool>,
    /// An edit can be left: the `CancelEdit` event (`onCancelEdit`).
    #[prop(default)]
    pub cancels_edit: Prop<bool>,
    /// The manager edits in place: the `SaveEdit` event (`onSaveEdit`).
    #[prop(default)]
    pub saves_edits: Prop<bool>,
    /// A message can be sent now: the `SendNow` event (`onSendNow`).
    #[prop(default)]
    pub sends_now: Prop<bool>,
    /// Messages can be removed: the `Remove` event (`onRemove`).
    #[prop(default)]
    pub removable: Prop<bool>,
    /// The queue can be cleared: the `Clear` event (`onClear`).
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// The manager offers Pause: the `Pause` event (`onPause`).
    #[prop(default)]
    pub pausable: Prop<bool>,
    /// Resume is offered while paused: the `Resume` event (`onResume`).
    #[prop(default)]
    pub resumable: Prop<bool>,
    /// Draws a message's `from` (agentui's node: a link to the sender).
    pub render_from: Prop<Option<Renderer<QueuedMessage>>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ComposerQueueLabels>,
    /// Function labels resolved by a TSX caller.
    pub formatted: Prop<Option<ComposerQueueFormatted>>,
}

/// The events of a [`ComposerQueue`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerQueueEvent {
    /// The new order, every message's id (`onReorder`).
    #[args(ids)]
    Reorder(Vec<SharedString>),
    /// Put a message back in the composer to edit (`onEdit`).
    #[args(id)]
    Edit(SharedString),
    /// Leave the message being edited as it was (`onCancelEdit`).
    CancelEdit,
    /// A message's text changed in place, from the manager (`onSaveEdit`).
    #[args(id, text)]
    SaveEdit(SharedString, SharedString),
    /// Stop the running turn and send this message now (`onSendNow`).
    #[args(id)]
    SendNow(SharedString),
    /// Remove these messages (`onRemove`).
    #[args(ids)]
    Remove(Vec<SharedString>),
    /// Clear the queue (`onClear`).
    Clear,
    /// Pause it (`onPause`).
    Pause,
    /// Resume it (`onResume`).
    Resume,
}

/// `visible`, reordered, put back in `all` in the places they held.
fn apply_order(all: &[SharedString], visible: &[SharedString]) -> Vec<SharedString> {
    let mut next = visible.iter();
    all.iter()
        .map(|id| {
            if visible.contains(id) {
                next.next().cloned().unwrap_or_else(|| id.clone())
            } else {
                id.clone()
            }
        })
        .collect()
}

fn move_in<T: Clone>(list: &[T], from: usize, to: usize) -> Vec<T> {
    let mut next = list.to_vec();
    let item = next.remove(from);
    next.insert(to.min(next.len()), item);
    next
}

/// A drag of a row's handle (agentui's `DragState`): the row, where it
/// was and where it would land, how far it has moved, and the rows' boxes
/// as it started.
#[derive(Debug, Clone, PartialEq)]
struct Drag {
    id: SharedString,
    from: usize,
    to: usize,
    dy: f32,
    tops: Vec<f32>,
    heights: Vec<f32>,
}

/// Where a drag started: the row, and the rows' tops and heights.
type Start = (SharedString, Vec<f32>, Vec<f32>);

/// agentui's `useDragReorder`: the rows' boxes (each reports its own as
/// it is laid out), the drag under way, and what a row does with it.
#[derive(Clone, Copy)]
struct Reorder {
    boxes: Stored<Vec<(SharedString, f32, f32)>>,
    start: Stored<Option<Start>>,
    drag: Signal<Option<Drag>>,
}

impl Reorder {
    fn new() -> Self {
        Self {
            boxes: stored(Vec::new()),
            start: stored(None),
            drag: signal(None),
        }
    }

    fn report(self, id: &SharedString, top: f32, height: f32) {
        let mut b = self.boxes.with(|b| b.clone());
        match b.iter_mut().find(|(i, ..)| i == id) {
            Some(at) => *at = (id.clone(), top, height),
            None => b.push((id.clone(), top, height)),
        }
        self.boxes.replace(b);
    }

    /// The handle went down: the rows' boxes in `ids`' order.
    fn grant(self, id: SharedString, ids: &[SharedString]) {
        let boxes = self.boxes.with(|b| b.clone());
        let mut tops = Vec::with_capacity(ids.len());
        let mut heights = Vec::with_capacity(ids.len());
        for each in ids {
            let (t, h) = boxes
                .iter()
                .find(|(i, ..)| i == each)
                .map_or((0.0, 0.0), |(_, t, h)| (*t, *h));
            tops.push(t);
            heights.push(h);
        }
        self.start.replace(Some((id, tops, heights)));
    }

    /// The pointer moved `dy` from where it went down.
    fn moved(self, id: &SharedString, ids: &[SharedString], dy: f32) {
        let Some((at, tops, heights)) = self.start.with(|s| s.clone()) else {
            return;
        };
        if &at != id || tops.is_empty() {
            return;
        }
        let Some(from) = ids.iter().position(|i| i == id) else {
            return;
        };
        let last = tops.len() - 1;
        // Within the list.
        let dy = dy
            .max(tops[0] - tops[from])
            .min(tops[last] + heights[last] - heights[from] - tops[from]);
        if self.drag.get_untracked().is_none() && dy.abs() < 4.0 {
            return;
        }
        let center = tops[from] + heights[from] / 2.0 + dy;
        let to = (0..tops.len())
            .filter(|&i| i != from && center > tops[i] + heights[i] / 2.0)
            .count();
        self.drag.set(Some(Drag {
            id: id.clone(),
            from,
            to,
            dy,
            tops,
            heights,
        }));
    }

    /// The pointer lifted: the order it lands in, if it moved.
    fn release(self, ids: &[SharedString]) -> Option<Vec<SharedString>> {
        self.start.replace(None);
        let drag = self.drag.get_untracked();
        self.drag.set(None);
        drag.filter(|d| d.to != d.from)
            .map(|d| move_in(ids, d.from, d.to))
    }

    fn cancel(self) {
        self.start.replace(None);
        self.drag.set(None);
    }

    /// The translation of the row at `index` while a drag is under way.
    fn offset(self, index: usize) -> f32 {
        self.drag.with(|d| {
            let Some(d) = d else {
                return 0.0;
            };
            if index == d.from {
                d.dy
            } else if d.from < index && index <= d.to {
                -d.heights[d.from]
            } else if d.to <= index && index < d.from {
                d.heights[d.from]
            } else {
                0.0
            }
        })
    }

    /// Where the dashed slot stands: its top and height.
    fn slot(self) -> Option<(f32, f32)> {
        self.drag.with(|d| {
            d.as_ref().map(|d| {
                let top = if d.to > d.from {
                    d.tops[d.to] + d.heights[d.to] - d.heights[d.from]
                } else {
                    d.tops[d.to]
                };
                (top, d.heights[d.from])
            })
        })
    }
}

/// The props the shelf's parts read.
#[derive(Clone, Copy)]
struct QP {
    items: Prop<Vec<QueuedMessage>>,
    editing: Prop<Option<SharedString>>,
    sending: Prop<bool>,
    paused: Prop<bool>,
    paused_reason: Prop<Option<SharedString>>,
    status: Prop<Option<Slot>>,
    status_detail: Prop<Option<Slot>>,
    collapse_after: Prop<f64>,
    reorderable: Prop<bool>,
    edits: Prop<bool>,
    cancels_edit: Prop<bool>,
    saves_edits: Prop<bool>,
    sends_now: Prop<bool>,
    removable: Prop<bool>,
    clearable: Prop<bool>,
    pausable: Prop<bool>,
    resumable: Prop<bool>,
    render_from: Prop<Option<Renderer<QueuedMessage>>>,
}

impl QP {
    fn of(p: &ComposerQueueProps) -> Self {
        Self {
            items: p.items,
            editing: p.editing,
            sending: p.sending,
            paused: p.paused,
            paused_reason: p.paused_reason,
            status: p.status,
            status_detail: p.status_detail,
            collapse_after: p.collapse_after,
            reorderable: p.reorderable,
            edits: p.edits,
            cancels_edit: p.cancels_edit,
            saves_edits: p.saves_edits,
            sends_now: p.sends_now,
            removable: p.removable,
            clearable: p.clearable,
            pausable: p.pausable,
            resumable: p.resumable,
            render_from: p.render_from,
        }
    }
}

/// What the shelf's parts share.
#[derive(Clone, Copy)]
struct Q {
    props: QP,
    cx: Scope<ComposerQueueEvent>,
    labels: Memo<ComposerQueueLabels>,
    ids: Memo<Vec<SharedString>>,
    announcement: Signal<SharedString>,
    handles: Stored<Vec<(SharedString, [ElementRef; 5])>>,
    owner: Owner,
}

impl Q {
    fn announce(self, words: SharedString) {
        // The same words again are still news: a trailing space alternates.
        let previous = self.announcement.get_untracked();
        self.announcement.set(if previous == words {
            format!("{words}\u{a0}").into()
        } else {
            words
        });
    }

    fn stops(self, id: &SharedString) -> Option<[ElementRef; 5]> {
        self.handles
            .with(|h| h.iter().find(|(i, _)| i == id).map(|(_, e)| *e))
    }

    fn set_stops(self, id: SharedString, stops: [ElementRef; 5]) {
        let mut h = self.handles.with(|h| h.clone());
        h.retain(|(i, _)| i != &id);
        h.push((id, stops));
        self.handles.replace(h);
    }

    /// The focus to a row's handle; where it cannot move (no `Reorder`,
    /// agentui's disabled handle), to the row's first action instead.
    fn focus(self, id: Option<&SharedString>) {
        if let Some(stops) = id.and_then(|id| self.stops(id)) {
            let movable = self.props.reorderable.get_untracked();
            // Under the shelf's owner: the row asking may be gone by then.
            self.owner.run(|| {
                after_answer(move || {
                    let skip = usize::from(!movable);
                    if let Some(el) = stops[skip..].iter().find(|e| e.node().is_some()) {
                        el.focus();
                    }
                })
            });
        }
    }

    fn reorder(self, next: Vec<SharedString>) {
        self.cx.emit(ComposerQueueEvent::Reorder(next));
    }

    fn remove(self, ids: Vec<SharedString>) {
        let n = ids.len() as f64;
        self.cx.emit(ComposerQueueEvent::Remove(ids));
        self.announce((self.labels.get_untracked().announce_removed)(n));
    }
}

/// A 14-point glyph in a tone.
fn glyph(name: IconName, tone: Option<IconTone>, size: f32) -> impl IntoElement {
    glyph_stroked(move || name, tone, "2").size(px(size))
}

/// agentui's `IconAction`: a ghost button, 28 points (40 to a finger), its
/// 14-point icon in grey, its label as its hint.
fn icon_action(
    label: impl Fn() -> SharedString + Copy + 'static,
    icon: IconName,
    size: f32,
    described: Option<ReadSignal<QueuedMessage>>,
    press: impl Fn() + 'static,
) -> nsh_core::element::View {
    icon_action_at(label, icon, size, described, None, press)
}

/// [`icon_action`] holding `at`, to move the focus to.
fn icon_action_at(
    label: impl Fn() -> SharedString + Copy + 'static,
    icon: IconName,
    size: f32,
    described: Option<ReadSignal<QueuedMessage>>,
    at: Option<ElementRef>,
    press: impl Fn() + 'static,
) -> nsh_core::element::View {
    let coarse = !is_desktop();
    let b = nsh_base::button();
    let b = match at {
        Some(at) => b.element_ref(&at),
        None => b,
    };
    view().child(
        b.accessibility_label(label)
            .accessibility_description(move || {
                described
                    .map(|i| i.with(described_words))
                    .unwrap_or_default()
            })
            .on_press(press)
            .flex_row()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                s.size(px(if coarse { 40.0 } else { size }))
                    .rounded(px(number::radius_md()))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .outline_none()
            })
            .hover(|s| {
                s.bg(color::muted())
                    .dark(|s| s.bg(color::muted().opacity(0.5)))
            })
            .focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
            .tooltip(tooltip().child(text(label)))
            .child(glyph(icon, Some(IconTone::Muted), 14.0)),
    )
}

/// agentui's `QueueIndex`: the position in a 16-point square, a hairline
/// round it; the next one filled.
fn queue_index(position: impl Fn() -> usize + Copy + 'static, next: bool, big: bool) -> View {
    view()
        .accessible(false)
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .border_1()
        .style_with(move |s| {
            let s = s
                .size(px(if big { 20.0 } else { 16.0 }))
                .rounded(px(number::radius_xs()))
                .border_color(color::border())
                .text_size(px(number::text_2xs()))
                .line_height(LineHeight::Points(px(number::leading_2xs())))
                .text_color(color::subtle_foreground());
            if next && position() == 1 {
                s.bg(color::foreground())
                    .border_color(AdaptiveColor::TRANSPARENT)
                    .text_color(color::background())
            } else {
                s
            }
        })
        .child(text(move || position().to_string()).tabular_nums())
}

/// agentui's `QueueThumbs`: up to two 20-point tiles.
fn thumbs(item: ReadSignal<QueuedMessage>) -> impl IntoElement {
    view()
        .accessible(false)
        .flex_row()
        .flex_shrink_0()
        .gap_1()
        .child(each(
            move || item.with(|i| i.attachments.iter().take(2).cloned().collect::<Vec<_>>()),
            |a| a.id.clone(),
            move |a, _| {
                let id = a.with_untracked(|a| a.id.clone());
                view()
                    .test_id(&format!("queue:thumb:{id}"))
                    .size_5()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .border_1()
                    .style_with(|s| {
                        s.rounded(px(number::radius_xs()))
                            .bg(color::background())
                            .border_color(color::border())
                    })
                    .child(when(
                        move || {
                            a.with(|a| a.kind == QueuedAttachmentKind::Image && a.src.is_some())
                        },
                        move || {
                            image(move || a.with(|a| a.src.clone().unwrap_or_default().to_string()))
                                .size_full()
                                .object_fit(nsh_core::ResizeMode::Cover)
                        },
                    ))
                    .child(when(
                        move || {
                            a.with(|a| !(a.kind == QueuedAttachmentKind::Image && a.src.is_some()))
                        },
                        move || {
                            glyph_stroked(
                                move || {
                                    if a.with(|a| a.kind == QueuedAttachmentKind::Image) {
                                        IconName::Image01
                                    } else {
                                        IconName::File01
                                    }
                                },
                                Some(IconTone::Muted),
                                "2",
                            )
                            .size_3()
                        },
                    ))
            },
        ))
}

/// The words of a message's sender (agentui's `QueueFrom`): the app's
/// drawing, else its words.
fn from_part(q: Q, item: ReadSignal<QueuedMessage>, key: &'static str) -> AnyElement {
    let id = item.with_untracked(|i| i.id.clone());
    match untracked(|| q.props.render_from.get()) {
        Some(r) => view()
            .min_w_0()
            .flex_row()
            .child(dynamic(move || {
                r.render(format!("{key}:{id}"), item.get()).into_element()
            }))
            .into_element(),
        None => text(move || item.with(|i| i.from.clone().unwrap_or_default()))
            .truncate()
            .into_element(),
    }
}

/// What a row's buttons are described by: where it is from, its text.
fn described_words(item: &QueuedMessage) -> SharedString {
    match &item.from {
        Some(f) if !f.is_empty() => format!("{f} {}", item.text).into(),
        _ => item.text.clone(),
    }
}

/// A spinner as wide as a handle, said as `label`.
fn spinner(label: impl Fn() -> SharedString + 'static) -> impl IntoElement {
    view()
        .flex_row()
        .h_5()
        .w(px(14.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            view()
                .role(AccessibilityRole::Progressbar)
                .optional_label(move || Some(label()))
                .size(px(14.0))
                .animate_spin()
                .child(
                    glyph_stroked(|| IconName::Loading03, Some(IconTone::Muted), "2").size_full(),
                ),
        )
}

/// agentui's `ComposerQueue`: the messages queued while a turn runs, on a
/// shelf over the composer, sent in order, one each time a turn ends. Each
/// can be edited (back in the composer), sent now, removed or moved, by
/// dragging its handle or with Alt+ArrowUp and Alt+ArrowDown. Past
/// `collapse_after` it shows the first and how many more, and opens a
/// manager of them all. On a phone, one row: the next and how many more,
/// pressed the manager over the whole screen.
#[component]
pub fn ComposerQueue(props: ComposerQueueProps, cx: Scope<ComposerQueueEvent>) -> impl IntoElement {
    let formatted = props.formatted;
    let labels = computed(move || match formatted.get() {
        Some(words) => words.apply(props.labels.get()),
        None => props.labels.get(),
    });
    let props = QP::of(&props);
    let ids = computed(move || {
        props
            .items
            .with(|items| items.iter().map(|i| i.id.clone()).collect::<Vec<_>>())
    });
    let q = Q {
        props,
        cx,
        labels,
        ids,
        announcement: signal(SharedString::default()),
        handles: stored(Vec::new()),
        owner: Owner::current(),
    };
    let expanded = signal(false);
    let managing = signal(false);
    let phone = move || window().width.0 < 640.0;
    // A message just come in is marked for a moment, and read out.
    let seen: Stored<Option<Vec<SharedString>>> = stored(None);
    let fresh = signal(None::<SharedString>);
    let fresh_timer: Stored<Option<Spawned<()>>> = stored(None);
    effect(move || {
        let now = ids.get();
        let previous = seen.with(|s| s.clone());
        seen.replace(Some(now.clone()));
        let Some(previous) = previous else {
            return;
        };
        let added: Vec<SharedString> = now
            .iter()
            .filter(|i| !previous.contains(i))
            .cloned()
            .collect();
        if added.len() != 1 {
            return;
        }
        let id = added[0].clone();
        let words = untracked(|| {
            props
                .items
                .with(|items| items.iter().find(|i| i.id == id).map(|i| i.text.clone()))
        })
        .unwrap_or_default();
        let announcement = formatted.get_untracked().and_then(|format| {
            let position = now.iter().position(|item| *item == id)?;
            format.added?.get(position).cloned()
        });
        fresh.set(Some(id));
        q.announce(announcement.unwrap_or_else(|| (labels.get_untracked().announce_queued)(words)));
        let t = set_timeout(std::time::Duration::from_millis(2000), move || {
            fresh.set(None)
        });
        if let Some(was) = fresh_timer.with(|p| p.replace(t)) {
            was.cancel();
        }
    });
    let collapsible =
        computed(move || props.items.with(|i| i.len() as f64) > props.collapse_after.get());
    let shown = computed(move || {
        props.items.with(|items| {
            if collapsible.get() && !expanded.get() {
                items.iter().take(1).cloned().collect::<Vec<_>>()
            } else {
                items.clone()
            }
        })
    });
    let shown_ids =
        computed(move || shown.with(|s| s.iter().map(|i| i.id.clone()).collect::<Vec<_>>()));
    let editing_index = computed(move || {
        props
            .editing
            .get()
            .and_then(|e| ids.with(|ids| ids.iter().position(|i| *i == e)))
    });
    let reorder = Reorder::new();
    // The row whose handle or buttons have the focus: Alt with an arrow
    // moves it.
    let focused = signal(None::<SharedString>);
    let move_by = move |id: SharedString, delta: isize| {
        let visible = shown_ids.get_untracked();
        let Some(from) = visible.iter().position(|i| *i == id) else {
            return;
        };
        let to = from as isize + delta;
        if !props.reorderable.get_untracked() || to < 0 || to as usize >= visible.len() {
            return;
        }
        let all = ids.get_untracked();
        let next = apply_order(&all, &move_in(&visible, from, to as usize));
        let position = next.iter().position(|i| *i == id).unwrap_or(0) + 1;
        q.reorder(next);
        q.announce((labels.get_untracked().announce_moved)(
            position as f64,
            all.len() as f64,
        ));
        q.focus(Some(&id));
    };
    effect(move || {
        let Some(id) = focused.get() else {
            return;
        };
        if managing.get() {
            return;
        }
        let keys = KeyOptions {
            when: When::Always,
            repeat: true,
            for_focus: true,
            ..Default::default()
        };
        for (key, delta) in [("alt+up", -1isize), ("alt+down", 1)] {
            let id = id.clone();
            on_key_with(key, keys, move |_| move_by(id.clone(), delta));
        }
    });
    let region_name = move || {
        let l = labels.get();
        if props.paused.get() {
            paused_words(&l, props.paused_reason.get())
        } else {
            (l.queued)(props.items.with(|i| i.len() as f64))
        }
    };
    let live = text(move || q.announcement.get())
        .accessibility_live_region(|| LiveRegion::Polite)
        .absolute()
        .w(px(1.0))
        .h(px(1.0))
        .overflow_hidden()
        .opacity(0.0);
    let dialog = queue_dialog(q, managing);
    let shelf = when(
        move || props.items.with(|i| !i.is_empty()),
        move || {
            view()
                .child(when(
                    move || phone() && editing_index.get().is_none(),
                    move || phone_shelf(q, managing),
                ))
                .child(when(
                    move || !(phone() && editing_index.get().is_none()),
                    move || {
                        crate::components::composer::shelf()
                            .role(AccessibilityRole::Region)
                            .optional_label(move || Some(region_name()))
                            .style_with(|s| {
                                s.text_size(px(number::text_sm()))
                                    .line_height(LineHeight::Points(px(number::leading_sm())))
                            })
                            .child(header(q, editing_index, collapsible, managing))
                            .child(rows(
                                q,
                                shown,
                                shown_ids,
                                expanded,
                                editing_index,
                                fresh,
                                focused,
                                reorder,
                            ))
                            .child(when(
                                move || collapsible.get(),
                                move || more_button(q, expanded),
                            ))
                    },
                ))
        },
    );
    view().child(shelf).child(live).child(dialog)
}

fn paused_words(l: &ComposerQueueLabels, reason: Option<SharedString>) -> SharedString {
    match reason {
        Some(r) if !r.is_empty() => format!("{} · {r}", l.paused).into(),
        _ => l.paused.clone(),
    }
}

/// The phone's shelf: one row over the composer, the next message and how
/// many more; pressed, the whole queue, full screen.
fn phone_shelf(q: Q, managing: Signal<bool>) -> impl IntoElement {
    let props = q.props;
    let first = move || props.items.with(|i| i.first().cloned()).unwrap_or_default();
    let rest = move || props.items.with(|i| i.len().saturating_sub(1));
    let name = move || {
        let l = q.labels.get();
        if props.paused.get() {
            paused_words(&l, props.paused_reason.get())
        } else {
            (l.queued)(props.items.with(|i| i.len() as f64))
        }
    };
    crate::components::composer::shelf()
        .role(AccessibilityRole::Region)
        .optional_label(move || Some(name()))
        .px_0()
        .pt_0()
        .pb_4()
        .child(
            view()
                .role(AccessibilityRole::Button)
                .focusable(true)
                .optional_label(move || {
                    let n = rest();
                    Some(if n > 0 {
                        format!("{} +{n}", first().text).into()
                    } else {
                        first().text
                    })
                })
                .on_press(move || managing.set(true))
                .flex_row()
                .h_9()
                .w_full()
                .items_center()
                .gap_2()
                .px_3()
                .focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
                .style_with(|s| {
                    s.rounded_t(px(number::radius_xl()))
                        .text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                        .text_color(color::muted_foreground())
                })
                .child(
                    glyph_stroked(
                        move || {
                            if props.paused.get() {
                                IconName::Alert02
                            } else {
                                IconName::Clock01
                            }
                        },
                        Some(IconTone::Muted),
                        "2",
                    )
                    .size(px(14.0)),
                )
                .child(when(
                    move || first().icon.is_some(),
                    move || {
                        glyph_stroked(
                            move || first().icon.unwrap_or_default(),
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size(px(14.0))
                    },
                ))
                .child(
                    text(move || first().text)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(color::foreground),
                )
                .child(when(
                    move || rest() > 0,
                    move || text(move || format!("+{}", rest())).tabular_nums(),
                ))
                .child(glyph(IconName::ArrowRight01, Some(IconTone::Muted), 14.0)),
        )
}

/// agentui's shelf header: a 12-point clock (a pencil while one is edited,
/// an alert while paused), what it is with its detail in grey, then its
/// actions at the end.
fn header(
    q: Q,
    editing_index: Memo<Option<usize>>,
    collapsible: Memo<bool>,
    managing: Signal<bool>,
) -> impl IntoElement {
    let props = q.props;
    let words = move || {
        let l = q.labels.get();
        let (main, detail) = match editing_index.get() {
            Some(i) => ((l.editing)((i + 1) as f64), Some(l.editing_detail.clone())),
            None if props.paused.get() => (paused_words(&l, props.paused_reason.get()), None),
            None => (
                (l.queued)(props.items.with(|i| i.len() as f64)),
                l.queued_detail.clone(),
            ),
        };
        match detail {
            Some(d) if !d.is_empty() => format!("{main} · {d}"),
            _ => main.to_string(),
        }
    };
    let outline = move |label: fn(&ComposerQueueLabels) -> SharedString, ev: ComposerQueueEvent| {
        button()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .style_with(|s| s.text_color(color::foreground()))
            .on_press(move || q.cx.emit(ev.clone()))
            .child(text(move || label(&q.labels.get())))
    };
    view()
        .test_id("queue:header")
        .flex_row()
        .min_h_7()
        .items_center()
        .gap_1()
        .ps_2()
        .pe_1()
        .style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .child(
            glyph_stroked(
                move || {
                    if editing_index.get().is_some() {
                        IconName::PencilEdit02
                    } else if props.paused.get() {
                        IconName::Alert02
                    } else {
                        IconName::Clock01
                    }
                },
                Some(IconTone::Subtle),
                "2",
            )
            .size_3(),
        )
        .child(
            text(words)
                .min_w_0()
                .flex_shrink(1.0)
                .truncate()
                .text_color(color::subtle_foreground),
        )
        .child(
            view()
                .ms(Length::Auto)
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap(px(2.0))
                .child(when(
                    move || editing_index.get().is_some() && props.cancels_edit.get(),
                    move || {
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_press(move || q.cx.emit(ComposerQueueEvent::CancelEdit))
                            .child(text(move || q.labels.get().cancel))
                    },
                ))
                .child(when(
                    move || editing_index.get().is_none() && props.paused.get(),
                    move || {
                        view()
                            .flex_row()
                            .gap(px(2.0))
                            .child(when(
                                move || props.clearable.get(),
                                move || outline(|l| l.clear.clone(), ComposerQueueEvent::Clear),
                            ))
                            .child(when(
                                move || props.resumable.get(),
                                move || {
                                    button()
                                        .size(ButtonSize::Xs)
                                        .on_press(move || q.cx.emit(ComposerQueueEvent::Resume))
                                        .child(text(move || q.labels.get().resume))
                                },
                            ))
                    },
                ))
                .child(when(
                    move || {
                        editing_index.get().is_none()
                            && !props.paused.get()
                            && (collapsible.get() || props.reorderable.get())
                    },
                    move || {
                        // Past a few, Clear all; the manager wherever they
                        // can be moved, to find how.
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(2.0))
                            .child(when(
                                move || collapsible.get() && props.clearable.get(),
                                move || outline(|l| l.clear_all.clone(), ComposerQueueEvent::Clear),
                            ))
                            .child(icon_action(
                                move || q.labels.get().manage,
                                IconName::ArrowExpand01,
                                28.0,
                                None,
                                move || managing.set(true),
                            ))
                    },
                )),
        )
}

/// The shelf's "3 more" and "Show less".
fn more_button(q: Q, expanded: Signal<bool>) -> impl IntoElement {
    let props = q.props;
    let coarse = !is_desktop();
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .optional_label(move || {
            let l = q.labels.get();
            Some(if expanded.get() {
                l.less
            } else {
                (l.more)(props.items.with(|i| i.len().saturating_sub(1)) as f64)
            })
        })
        .accessibility_state(move || AccessibilityState {
            expanded: Some(expanded.get()),
            ..Default::default()
        })
        .on_press(move || expanded.update(|e| *e = !*e))
        .self_start()
        .flex_row()
        .items_center()
        .gap_1()
        .px_2()
        .style_with(move |s| {
            s.h(px(if coarse { 40.0 } else { 28.0 }))
                .rounded(px(number::radius_md()))
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .hover(|s| s.text_color(color::foreground()))
        .focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
        .child(
            glyph_stroked(
                move || {
                    if expanded.get() {
                        IconName::ArrowUp01
                    } else {
                        IconName::ArrowDown01
                    }
                },
                Some(IconTone::Muted),
                "2",
            )
            .size_3(),
        )
        .child(text(move || {
            let l = q.labels.get();
            if expanded.get() {
                l.less
            } else {
                (l.more)(props.items.with(|i| i.len().saturating_sub(1)) as f64)
            }
        }))
}

/// The shelf's rows and the drag's dashed slot.
#[allow(
    clippy::too_many_arguments,
    reason = "the shelf's state, shared with its rows"
)]
fn rows(
    q: Q,
    shown: Memo<Vec<QueuedMessage>>,
    shown_ids: Memo<Vec<SharedString>>,
    expanded: Signal<bool>,
    editing_index: Memo<Option<usize>>,
    fresh: Signal<Option<SharedString>>,
    focused: Signal<Option<SharedString>>,
    reorder: Reorder,
) -> impl IntoElement {
    let _ = editing_index;
    scroll()
        .flex_shrink(1.0)
        .style_with(move |s| if expanded.get() { s.max_h_60() } else { s })
        .child(
            view()
                .relative()
                .flex_col()
                .child(each(
                    move || shown.get(),
                    |i| i.id.clone(),
                    move |item, index| {
                        shelf_row(q, item, index, shown_ids, fresh, focused, reorder)
                    },
                ))
                .child(when(
                    move || reorder.slot().is_some(),
                    move || {
                        view()
                            .test_id("queue:drop-slot")
                            .accessible(false)
                            .pointer_events(PointerEvents::None)
                            .absolute()
                            .left(px(2.0))
                            .right(px(2.0))
                            .border_1()
                            .border_dashed()
                            .style_with(move |s| {
                                let (top, height) = reorder.slot().unwrap_or_default();
                                s.top(px(top))
                                    .h(px(height))
                                    .rounded(px(number::radius_lg()))
                                    .border_color(color::muted_foreground().opacity(0.5))
                            })
                    },
                )),
        )
}

/// A shelf row: its handle (a spinner while it is sent), its place, its
/// files, icon and sender, its text, then a word in grey and its actions
/// over its end on a hover or the focus.
#[allow(
    clippy::too_many_arguments,
    reason = "the shelf's state, shared with its rows"
)]
fn shelf_row(
    q: Q,
    item: ReadSignal<QueuedMessage>,
    index: ReadSignal<usize>,
    shown_ids: Memo<Vec<SharedString>>,
    fresh: Signal<Option<SharedString>>,
    focused: Signal<Option<SharedString>>,
    reorder: Reorder,
) -> impl IntoElement {
    let props = q.props;
    let id = item.with_untracked(|i| i.id.clone());
    let coarse = !is_desktop();
    let is_sending = move || props.sending.get() && index.get() == 0;
    let is_editing = {
        let id = id.clone();
        move || props.editing.get().as_ref() == Some(&id)
    };
    let lifted = {
        let id = id.clone();
        move || {
            reorder
                .drag
                .with(|d| d.as_ref().is_some_and(|d| d.id == id))
        }
    };
    let is_fresh = {
        let id = id.clone();
        move || fresh.with(|f| f.as_ref() == Some(&id))
    };
    let top = move || if props.sending.get() { 1 } else { 0 };
    let handle = element_ref();
    let stops = [
        handle,
        element_ref(),
        element_ref(),
        element_ref(),
        element_ref(),
    ];
    q.set_stops(id.clone(), stops);
    // Before a row goes, the focus moves to the next one's handle (or the
    // previous one's), rather than being lost with it.
    let leave = {
        let id = id.clone();
        move || {
            let visible = shown_ids.get_untracked();
            if let Some(i) = visible.iter().position(|v| *v == id) {
                let next = visible
                    .get(i + 1)
                    .or_else(|| i.checked_sub(1).and_then(|p| visible.get(p)));
                q.focus(next);
            }
        }
    };
    let leave = Rc::new(leave);
    let words_id = format!("queue:text:{id}");
    let from_id = format!("queue:from:{id}");
    let row = view()
        .test_id(&format!("queue:{id}"))
        .group()
        .relative()
        .flex_row()
        .items_center()
        .gap_2()
        .ps_2()
        .pe_1()
        .ring(px(1.0))
        .on_layout({
            let id = id.clone();
            move |b: &Bounds<Points>| reorder.report(&id, b.origin.y.0, b.size.height.0)
        })
        .on(EventKind::FocusIn, {
            let id = id.clone();
            move |_: &EventPayload| focused.set(Some(id.clone()))
        })
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            focused.set(None)
        })
        .accessibility_state(move || AccessibilityState {
            busy: is_sending(),
            ..Default::default()
        })
        .style_with({
            let lifted = lifted.clone();
            let is_fresh = is_fresh.clone();
            let is_editing = is_editing.clone();
            move |s| {
                let s = s
                    .h(px(if coarse { 44.0 } else { 32.0 }))
                    .rounded(px(number::radius_md()))
                    .ring_color(AdaptiveColor::TRANSPARENT)
                    .text_size(px(number::text_2sm()))
                    .line_height(LineHeight::Points(px(number::leading_2sm())))
                    .text_color(if is_sending() {
                        color::foreground()
                    } else {
                        color::muted_foreground()
                    })
                    .translate_y(px(reorder.offset(index.get())));
                let s = if is_fresh() || lifted() {
                    s.bg(color::background())
                        .ring_color(color::border())
                        .dark(|s| s.bg(color::muted()))
                } else {
                    s
                };
                // Lifted: 8 points aside, over its neighbours.
                let s = if lifted() {
                    s.z_index(10).translate_x(px(8.0)).shadow_lg()
                } else {
                    s
                };
                if is_editing() { s.opacity(0.4) } else { s }
            }
        })
        .hover(|s| {
            s.bg(color::background())
                .ring_color(color::border())
                .dark(|s| s.bg(color::muted()))
        })
        .focus_within(|s| {
            s.bg(color::background())
                .ring_color(color::border())
                .dark(|s| s.bg(color::muted()))
        });
    let grab = {
        let id = id.clone();
        move |_: &ResponderEvent| reorder.grant(id.clone(), &shown_ids.get_untracked())
    };
    let drag_move = {
        let id = id.clone();
        move |e: &ResponderEvent| {
            reorder.moved(&id, &shown_ids.get_untracked(), e.gesture.delta.y.0)
        }
    };
    let release = move |_: &ResponderEvent| {
        let visible = shown_ids.get_untracked();
        if let Some(next) = reorder.release(&visible) {
            q.reorder(apply_order(&q.ids.get_untracked(), &next));
        }
    };
    let handle_view = {
        let is_editing = is_editing.clone();
        let lifted = lifted.clone();
        let editing_drag = is_editing.clone();
        view()
            .element_ref(&handle)
            .test_id(&format!("queue:handle:{id}"))
            .role(AccessibilityRole::Button)
            .focusable(true)
            .optional_label(move || Some((q.labels.get().move_)((index.get() + 1) as f64)))
            .accessibility_description("Alt+ArrowUp Alt+ArrowDown")
            .disabled({
                let is_editing = is_editing.clone();
                move || !props.reorderable.get() || is_editing()
            })
            .relative()
            .flex_row()
            .h_5()
            .w(px(14.0))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .style_with(|s| s.rounded(px(number::radius_xs())))
            .focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
            .style_when(
                move || !props.reorderable.get() || is_editing(),
                |s| s.opacity(0.5),
            )
            .claim_touches(TouchClaim::on_start().ask(
                move |r: &nsh_core::element::ClaimRequest| {
                    if props.reorderable.get_untracked()
                        && !untracked(&editing_drag)
                        && r.event.gesture.active_touches <= 1
                    {
                        r.claim();
                    }
                },
            ))
            .on_responder_grant(grab)
            .on_responder_move(drag_move)
            .on_responder_release(release)
            .on_responder_terminate(move |_: &ResponderEvent| reorder.cancel())
            .tooltip(
                tooltip()
                    .child(text(move || q.labels.get().keys_reorder))
                    .child(crate::ui::kbd::kbd().child(text("⌥↑")))
                    .child(crate::ui::kbd::kbd().child(text("⌥↓"))),
            )
            // Its target reaches past it: 30 by 28 (38 by 44 to a finger).
            .child(view().absolute().style_with(move |s| {
                if coarse {
                    s.left(px(-12.0))
                        .right(px(-12.0))
                        .top(px(-12.0))
                        .bottom(px(-12.0))
                } else {
                    s.left(px(-8.0))
                        .right(px(-8.0))
                        .top(px(-4.0))
                        .bottom(px(-4.0))
                }
            }))
            .child(
                glyph_stroked(|| IconName::DragDropVertical, None, "2")
                    .size(px(14.0))
                    .style_with(|s| s.tint_color(color::subtle_foreground()))
                    .group_hover(move |s| {
                        if lifted() {
                            s
                        } else {
                            s.style_with(|s| s.tint_color(color::foreground()))
                        }
                    }),
            )
    };
    let actions = {
        let id = id.clone();
        let leave_send = leave.clone();
        let leave_remove = leave.clone();
        let (id_edit, id_top, id_send, id_remove) =
            (id.clone(), id.clone(), id.clone(), id.clone());
        view()
            .test_id(&format!("queue:actions:{id}"))
            .flex_row()
            .style_with(move |s| {
                let s = s.rounded(px(number::radius_md()));
                if coarse {
                    s
                } else {
                    s.absolute().right_1().opacity(0.0)
                }
            })
            .group_hover(|s| s.opacity(1.0))
            .group_focus_within(|s| s.opacity(1.0))
            .child(when(
                move || props.edits.get() && item.with(|i| i.editable),
                move || {
                    let id = id_edit.clone();
                    icon_action_at(
                        move || q.labels.get().edit,
                        IconName::PencilEdit02,
                        28.0,
                        Some(item),
                        Some(stops[1]),
                        move || q.cx.emit(ComposerQueueEvent::Edit(id.clone())),
                    )
                },
            ))
            .child(when(
                move || props.reorderable.get() && index.get() > top(),
                move || {
                    let id = id_top.clone();
                    icon_action_at(
                        move || q.labels.get().move_to_top,
                        IconName::ArrowUpToLine,
                        28.0,
                        Some(item),
                        Some(stops[2]),
                        move || {
                            // To the top, past the one being sent if there is one.
                            let all = q.ids.get_untracked();
                            let rest: Vec<SharedString> =
                                all.iter().filter(|e| **e != id).cloned().collect();
                            let t = top().min(rest.len());
                            let mut next = rest[..t].to_vec();
                            next.push(id.clone());
                            next.extend_from_slice(&rest[t..]);
                            q.reorder(next);
                            q.announce((q.labels.get_untracked().announce_moved)(
                                (t + 1) as f64,
                                all.len() as f64,
                            ));
                            q.focus(Some(&id));
                        },
                    )
                },
            ))
            .child(when(
                move || props.sends_now.get(),
                move || {
                    let id = id_send.clone();
                    let leave = leave_send.clone();
                    icon_action_at(
                        move || q.labels.get().send_now,
                        IconName::ArrowUpDouble,
                        28.0,
                        Some(item),
                        Some(stops[3]),
                        move || {
                            leave();
                            q.cx.emit(ComposerQueueEvent::SendNow(id.clone()));
                        },
                    )
                },
            ))
            .child(when(
                move || props.removable.get(),
                move || {
                    let id = id_remove.clone();
                    let leave = leave_remove.clone();
                    icon_action_at(
                        move || q.labels.get().remove,
                        IconName::Cancel01,
                        28.0,
                        Some(item),
                        Some(stops[4]),
                        move || {
                            leave();
                            q.remove(vec![id.clone()]);
                        },
                    )
                },
            ))
    };
    let id_fresh = id.clone();
    row.child(when(is_sending, move || {
        spinner(move || q.labels.get().sending)
    }))
    .child(when(move || !is_sending(), move || handle_view.clone()))
    .child(queue_index(move || index.get() + 1, false, false).test_id(&format!("queue:index:{id}")))
    .child(when(
        move || item.with(|i| !i.attachments.is_empty()),
        move || thumbs(item),
    ))
    .child(when(
        move || item.with(|i| i.icon.is_some()),
        move || {
            glyph_stroked(
                move || item.with(|i| i.icon.unwrap_or_default()),
                Some(IconTone::Muted),
                "2",
            )
            .size(px(14.0))
        },
    ))
    .child(when(
        move || item.with(|i| i.from.is_some()),
        move || {
            view()
                .test_id(&from_id)
                .flex_row()
                .min_w_0()
                .flex_shrink_0()
                .overflow_hidden()
                .font_weight(FontWeight::MEDIUM)
                .max_w(relative(1.0 / 3.0))
                .child(from_part(q, item, "shelf-from"))
        },
    ))
    .child(
        view()
            .test_id(&format!("queue:text-box:{id}"))
            .flex_1()
            .min_w_0()
            .child(
                text(move || item.with(|i| i.text.clone()))
                    .test_id(&words_id)
                    .truncate()
                    .style_with({
                        let is_editing = is_editing.clone();
                        move |s| {
                            if is_editing() { s.line_through() } else { s }
                        }
                    }),
            ),
    )
    .child(when(is_sending, move || {
        trailing(move || q.labels.get().sending, false)
    }))
    .child(when(
        {
            let is_fresh = is_fresh.clone();
            move || !is_sending() && is_fresh()
        },
        move || {
            trailing(move || q.labels.get().just_queued, true)
                .test_id(&format!("queue:fresh:{id_fresh}"))
        },
    ))
    .child(when(
        move || !is_sending() && !is_fresh() && item.with(|i| !i.attachments.is_empty()),
        move || {
            trailing(
                move || (q.labels.get().files)(item.with(|i| i.attachments.len()) as f64),
                false,
            )
        },
    ))
    .child(when(
        move || !is_sending() && !is_editing() && !lifted(),
        move || actions.clone(),
    ))
}

/// The word in grey after a row's text: sending, just queued, its files.
fn trailing(words: impl Fn() -> SharedString + 'static, small: bool) -> nsh_core::element::Text {
    text(words)
        .flex_shrink_0()
        .pe_2()
        .whitespace_nowrap()
        .style_with(move |s| {
            let s = s.text_color(color::muted_foreground());
            if small {
                s.text_size(px(number::text_2xs()))
                    .line_height(LineHeight::Points(px(number::leading_2xs())))
            } else {
                s.text_size(px(number::text_xs()))
                    .line_height(LineHeight::Points(px(number::leading_xs())))
            }
        })
}

/// The manager's state (agentui's `ComposerQueueDialog`'s).
#[derive(Clone, Copy)]
struct M {
    q: Q,
    query: Signal<SharedString>,
    selected: Signal<Vec<SharedString>>,
    editing: Signal<Option<(SharedString, SharedString)>>,
    shown: Memo<Vec<QueuedMessage>>,
    visible: Memo<Vec<SharedString>>,
    chosen: Memo<Vec<SharedString>>,
    checks: Stored<Vec<(SharedString, ElementRef)>>,
    filter: ElementRef,
}

impl M {
    fn focus_row(self, id: Option<&SharedString>) {
        let Some(id) = id else {
            return;
        };
        if let Some(el) = self
            .checks
            .with(|c| c.iter().find(|(i, _)| i == id).map(|(_, e)| *e))
        {
            self.q.owner.run(|| after_answer(move || el.focus()));
        }
    }

    fn reorder(self, next: Vec<SharedString>) {
        self.q.reorder(next);
    }

    fn move_by(self, id: &SharedString, delta: isize) {
        let visible = self.visible.get_untracked();
        let Some(from) = visible.iter().position(|v| v == id) else {
            return;
        };
        let to = from as isize + delta;
        if !self.q.props.reorderable.get_untracked() || to < 0 || to as usize >= visible.len() {
            return;
        }
        let ids = self.q.ids.get_untracked();
        let next = apply_order(&ids, &move_in(&visible, from, to as usize));
        let position = next.iter().position(|i| i == id).unwrap_or(0) + 1;
        self.reorder(next);
        self.q
            .announce((self.q.labels.get_untracked().announce_moved)(
                position as f64,
                ids.len() as f64,
            ));
        self.focus_row(Some(id));
    }

    fn to_end(self, top: bool) {
        let ids = self.q.ids.get_untracked();
        let chosen = self.chosen.get_untracked();
        let (picked, rest): (Vec<_>, Vec<_>) = ids.into_iter().partition(|i| chosen.contains(i));
        self.reorder(if top {
            [picked, rest].concat()
        } else {
            [rest, picked].concat()
        });
    }

    fn remove(self, removed: Vec<SharedString>) {
        self.selected.update(|s| s.retain(|i| !removed.contains(i)));
        self.q.remove(removed);
    }

    fn start_edit(self, item: &QueuedMessage) {
        if !item.editable {
            return;
        }
        if self.q.props.saves_edits.get_untracked() {
            self.editing.set(Some((item.id.clone(), item.text.clone())));
        } else if self.q.props.edits.get_untracked() {
            self.q.cx.emit(ComposerQueueEvent::Edit(item.id.clone()));
        }
    }

    fn save_edit(self) {
        let Some((id, text)) = self.editing.get_untracked() else {
            return;
        };
        // The focus moves to the row before its editor goes.
        self.focus_row(Some(&id));
        self.editing.set(None);
        if !text.trim().is_empty() {
            self.q.cx.emit(ComposerQueueEvent::SaveEdit(id, text));
        }
    }

    fn cancel_edit(self) {
        let Some((id, _)) = self.editing.get_untracked() else {
            return;
        };
        self.focus_row(Some(&id));
        self.editing.set(None);
    }
}

/// agentui's `ComposerQueueDialog`: every queued message, to search,
/// select, edit in place, move and remove; opened from the shelf. 768 by
/// 640 points, the whole window under 640 points wide.
fn queue_dialog(q: Q, managing: Signal<bool>) -> impl IntoElement {
    let props = q.props;
    let query = signal(SharedString::default());
    let selected = signal(Vec::<SharedString>::new());
    let editing = signal(None::<(SharedString, SharedString)>);
    let shown = computed(move || {
        let needle = query.with(|q| q.trim().to_lowercase());
        props.items.with(|items| {
            if needle.is_empty() {
                items.clone()
            } else {
                items
                    .iter()
                    .filter(|i| i.text.to_lowercase().contains(&needle))
                    .cloned()
                    .collect()
            }
        })
    });
    let visible =
        computed(move || shown.with(|s| s.iter().map(|i| i.id.clone()).collect::<Vec<_>>()));
    let chosen = computed(move || {
        let ids = q.ids.get();
        selected.with(|s| {
            s.iter()
                .filter(|i| ids.contains(i))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let m = M {
        q,
        query,
        selected,
        editing,
        shown,
        visible,
        chosen,
        checks: stored(Vec::new()),
        filter: element_ref(),
    };
    let popup_cell: Stored<Option<Popup>> = stored(None);
    let close = move || {
        editing.set(None);
        selected.set(Vec::new());
        query.set(SharedString::default());
        managing.set(false);
    };
    let popup = Popup::held(
        move || Some(managing.get()),
        false,
        move |open| {
            if open {
                managing.set(true);
                return;
            }
            // Escape leaves an edit, then a selection, before the dialog.
            let outside = popup_cell.with(|p| p.is_some_and(|p| p.closed_outside()));
            if !outside {
                if editing.get_untracked().is_some() {
                    m.cancel_edit();
                    return;
                }
                let picked = chosen.get_untracked();
                if !picked.is_empty() {
                    let first = visible
                        .get_untracked()
                        .into_iter()
                        .find(|i| picked.contains(i));
                    m.focus_row(first.as_ref());
                    selected.set(Vec::new());
                    return;
                }
            }
            close();
        },
        false,
    );
    popup_cell.replace(Some(popup));
    // Escape in the editor (a text field keeps it) or with a selection.
    effect(move || {
        if !managing.get() || (editing.with(Option::is_none) && chosen.with(Vec::is_empty)) {
            return;
        }
        on_key_with(
            "escape",
            KeyOptions {
                when: When::Always,
                over_focused: nsh_core::keymap::OverFocused::Always,
                ..Default::default()
            },
            move |_| {
                if editing.get_untracked().is_some() {
                    m.cancel_edit();
                } else {
                    let picked = chosen.get_untracked();
                    let first = visible
                        .get_untracked()
                        .into_iter()
                        .find(|i| picked.contains(i));
                    m.focus_row(first.as_ref());
                    selected.set(Vec::new());
                }
            },
        );
    });
    let wide = move || window().width.0 >= 640.0;
    crate::popup::modal(
        Some(popup),
        ModalLook {
            alert: false,
            backdrop: "bg-overlay",
            backdrop_id: Prop::default(),
        },
        move || {
            if wide() {
                ModalPlace::Center { x: 16.0, y: 32.0 }
            } else {
                ModalPlace::Screen
            }
        },
        move || {
            if is_desktop() {
                m.filter.focus();
            }
        },
        move |place| {
            crate::popup::naming(Naming::Title, move || Some(q.labels.get().title));
            view()
                .popup_modal()
                .flex_col()
                .overflow_hidden()
                .style_with(move |s| {
                    let s = crate::popup::place_popup(s, place.get())
                        .bg(color::popover())
                        .text_color(color::popover_foreground())
                        .text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())));
                    if wide() {
                        s.max_w(px(768.0))
                            .h(px(640.0))
                            .rounded(px(number::radius_2xl()))
                            .shadow_xl()
                    } else {
                        s
                    }
                })
                .child(dialog_header(m, close))
                .child(dialog_description(m))
                .child(when(
                    move || !chosen.with(Vec::is_empty),
                    move || selection_bar(m),
                ))
                .child(dialog_list(m))
                .child(when(wide, move || keys_foot(m)))
                .into_element()
        },
    )
}

fn dialog_header(m: M, close: impl Fn() + Copy + 'static) -> impl IntoElement {
    let q = m.q;
    let props = q.props;
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .px_4()
        .pt_4()
        .pb_1()
        .child(
            text(move || q.labels.get().title)
                .role(AccessibilityRole::Header)
                .font_weight(FontWeight::SEMIBOLD)
                .style_with(|s| {
                    s.text_size(px(number::text_md()))
                        .line_height(LineHeight::Points(px(number::leading_md())))
                }),
        )
        .child(
            text(move || (q.labels.get().messages)(props.items.with(|i| i.len() as f64)))
                .style_with(|s| {
                    s.text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                        .text_color(color::subtle_foreground())
                }),
        )
        .child(
            view()
                .ms(Length::Auto)
                .flex_row()
                .items_center()
                .gap_1()
                .child(filter_field(m))
                .child(when(
                    move || {
                        if props.paused.get() {
                            props.resumable.get()
                        } else {
                            props.pausable.get()
                        }
                    },
                    move || {
                        button()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_press(move || {
                                q.cx.emit(if props.paused.get_untracked() {
                                    ComposerQueueEvent::Resume
                                } else {
                                    ComposerQueueEvent::Pause
                                })
                            })
                            .child(text(move || {
                                let l = q.labels.get();
                                if props.paused.get() {
                                    l.resume
                                } else {
                                    l.pause
                                }
                            }))
                    },
                ))
                .child(icon_action(
                    move || q.labels.get().close,
                    IconName::Cancel01,
                    28.0,
                    None,
                    close,
                )),
        )
}

/// The manager's search: a light field, a hairline on a grey fill, a glass
/// before it and its key, `/`, after.
fn filter_field(m: M) -> impl IntoElement {
    let q = m.q;
    view()
        .flex_row()
        .h_8()
        .items_center()
        .border_1()
        .style_with(|s| {
            s.w(px(if window().width.0 < 640.0 {
                144.0
            } else {
                224.0
            }))
            .rounded(px(number::radius_lg()))
            .border_color(color::border())
            .bg(color::muted().opacity(0.5))
        })
        .child(glyph(IconName::Search01, Some(IconTone::Muted), 16.0).into_element())
        .child(
            nsh_core::element::input()
                .element_ref(&m.filter)
                .role(AccessibilityRole::Search)
                .value(move || m.query.get().to_string())
                .on_change(move |v: &str| m.query.set(SharedString::from(v.to_owned())))
                .optional_label(move || Some(q.labels.get().filter))
                .placeholder(move || q.labels.get().filter.to_string())
                .auto_correct(false)
                .flex_1()
                .min_w_0()
                .h_full()
                .px_2()
                .outline_none()
                .style_with(|s| {
                    s.bg(AdaptiveColor::TRANSPARENT)
                        .text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                        .text_color(color::foreground())
                }),
        )
        .child(
            view()
                .accessible(false)
                .pe_1()
                .child(crate::ui::kbd::kbd().child(text("/"))),
        )
        .style_with(|s| s.pl_2())
}

fn dialog_description(m: M) -> impl IntoElement {
    let q = m.q;
    let props = q.props;
    view()
        .flex_row()
        .min_h_7()
        .items_center()
        .gap_2()
        .px_4()
        .pb_3()
        .style_with(|s| {
            s.text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
                .text_color(color::muted_foreground())
        })
        .child(when(
            move || props.paused.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(glyph(IconName::Alert02, Some(IconTone::Muted), 14.0))
                    .child(text(move || {
                        paused_words(&q.labels.get(), props.paused_reason.get())
                    }))
            },
        ))
        .child(when(
            move || !props.paused.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(props.status.place(|e| e))
                    .child(when(
                        move || props.status_detail.get().is_some(),
                        move || {
                            view()
                                .flex_row()
                                .ms(px(-4.0))
                                .style_with(|s| s.text_color(color::subtle_foreground()))
                                .child(text("· "))
                                .child(props.status_detail.place(|e| e))
                        },
                    ))
            },
        ))
}

fn selection_bar(m: M) -> impl IntoElement {
    let q = m.q;
    let props = q.props;
    let outline = move |label: fn(&ComposerQueueLabels) -> SharedString,
                        icon: Option<IconName>,
                        press: Rc<dyn Fn()>| {
        let b = button()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_press(move || press());
        let b = match icon {
            Some(i) => b.child(glyph(i, None, 12.0)),
            None => b,
        };
        b.child(text(move || label(&q.labels.get())))
    };
    view()
        .role(AccessibilityRole::Toolbar)
        .optional_label(move || Some((q.labels.get().selected)(m.chosen.with(|c| c.len() as f64))))
        .flex_row()
        .flex_wrap()
        .min_h_11()
        .items_center()
        .gap_1()
        .border_t_1()
        .py_2()
        .ps_4()
        .pe_3()
        .style_with(|s| {
            s.border_color(color::border())
                .bg(color::muted().opacity(0.5))
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
        })
        .child(
            text(move || (q.labels.get().selected)(m.chosen.with(|c| c.len() as f64)))
                .me_2()
                .font_weight(FontWeight::MEDIUM),
        )
        .child(when(
            move || props.reorderable.get() && props.sends_now.get(),
            move || {
                outline(
                    |l| l.send_next.clone(),
                    Some(IconName::ArrowUpDouble),
                    Rc::new(move || {
                        let chosen = m.chosen.get_untracked();
                        let first = q
                            .ids
                            .get_untracked()
                            .into_iter()
                            .find(|i| chosen.contains(i));
                        m.to_end(true);
                        if let Some(first) = first {
                            q.cx.emit(ComposerQueueEvent::SendNow(first));
                        }
                    }),
                )
            },
        ))
        .child(when(
            move || props.reorderable.get(),
            move || {
                view()
                    .flex_row()
                    .gap_1()
                    .child(outline(
                        |l| l.move_to_top.clone(),
                        None,
                        Rc::new(move || m.to_end(true)),
                    ))
                    .child(outline(
                        |l| l.move_to_bottom.clone(),
                        None,
                        Rc::new(move || m.to_end(false)),
                    ))
            },
        ))
        .child(when(
            move || props.removable.get(),
            move || {
                outline(
                    |l| l.remove.clone(),
                    Some(IconName::Cancel01),
                    Rc::new(move || {
                        let chosen = m.chosen.get_untracked();
                        let visible = m.visible.get_untracked();
                        let after: Vec<_> = visible
                            .iter()
                            .filter(|i| !chosen.contains(i))
                            .cloned()
                            .collect();
                        let first = visible.iter().position(|i| chosen.contains(i)).unwrap_or(0);
                        // The bar goes with the selection: the focus moves
                        // to the list first.
                        m.focus_row(after.get(first.min(after.len().saturating_sub(1))));
                        m.remove(chosen);
                    }),
                )
            },
        ))
        .child(when(
            move || !q.labels.get().clear_selection.is_empty(),
            move || {
                text(move || q.labels.get().clear_selection)
                    .ms(Length::Auto)
                    .style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::muted_foreground())
                    })
            },
        ))
}

fn dialog_list(m: M) -> impl IntoElement {
    let q = m.q;
    let reorder = Reorder::new();
    let focused = signal(None::<SharedString>);
    // The keys on a row (agentui's list `onKeyDown`); none in its editor.
    effect(move || {
        let Some(id) = focused.get() else {
            return;
        };
        if m.editing.with(Option::is_some) {
            return;
        }
        let keys = KeyOptions {
            when: When::Always,
            repeat: true,
            for_focus: true,
            ..Default::default()
        };
        let item = move |id: &SharedString| {
            m.shown
                .with_untracked(|s| s.iter().find(|i| &i.id == id).cloned())
        };
        for (key, delta) in [("alt+up", -1isize), ("alt+down", 1)] {
            let id = id.clone();
            on_key_with(key, keys, move |_| m.move_by(&id, delta));
        }
        for (key, delta) in [("up", -1isize), ("down", 1)] {
            let id = id.clone();
            on_key_with(key, keys, move |_| {
                let visible = m.visible.get_untracked();
                if let Some(i) = visible.iter().position(|v| *v == id) {
                    let to = i as isize + delta;
                    if to >= 0 {
                        m.focus_row(visible.get(to as usize));
                    }
                }
            });
        }
        {
            let id = id.clone();
            on_key_with("mod+enter", keys, move |_| {
                if q.props.sends_now.get_untracked() {
                    q.cx.emit(ComposerQueueEvent::SendNow(id.clone()));
                }
            });
        }
        for key in ["e", "shift+e"] {
            let id = id.clone();
            on_key_with(key, keys, move |_| {
                if let Some(i) = item(&id) {
                    m.start_edit(&i);
                }
            });
        }
        for key in ["delete", "backspace"] {
            let id = id.clone();
            on_key_with(key, keys, move |_| {
                if !q.props.removable.get_untracked() {
                    return;
                }
                let chosen = m.chosen.get_untracked();
                let removed = if chosen.contains(&id) {
                    chosen
                } else {
                    vec![id.clone()]
                };
                let visible = m.visible.get_untracked();
                let index = visible.iter().position(|v| *v == id).unwrap_or(0);
                let after: Vec<_> = visible
                    .iter()
                    .filter(|v| !removed.contains(v))
                    .cloned()
                    .collect();
                // The focus goes to the row that takes its place.
                m.focus_row(after.get(index.min(after.len().saturating_sub(1))));
                m.remove(removed);
            });
        }
        // `/` goes to the search.
        on_key_with("/", keys, move |_| m.filter.focus());
    });
    scroll()
        .min_h_0()
        .flex_1()
        .border_t_1()
        .style_with(|s| s.border_color(color::border()))
        .child(
            view()
                .px_1()
                .py_2()
                .child(when(
                    move || m.shown.with(Vec::is_empty),
                    move || {
                        text(move || q.labels.get().empty)
                            .py_8()
                            .text_center()
                            .style_with(|s| s.text_color(color::muted_foreground()))
                    },
                ))
                .child(
                    view()
                        .role(AccessibilityRole::List)
                        .optional_label(move || Some(q.labels.get().title))
                        .relative()
                        .flex_col()
                        .child(each(
                            move || m.shown.get(),
                            |i| i.id.clone(),
                            move |item, index| dialog_row(m, item, index, focused, reorder),
                        ))
                        .child(when(
                            move || reorder.slot().is_some(),
                            move || {
                                view()
                                    .accessible(false)
                                    .pointer_events(PointerEvents::None)
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .border_1()
                                    .border_dashed()
                                    .style_with(move |s| {
                                        let (top, height) = reorder.slot().unwrap_or_default();
                                        s.top(px(top))
                                            .h(px(height))
                                            .rounded(px(number::radius_lg()))
                                            .border_color(color::muted_foreground().opacity(0.5))
                                    })
                            },
                        )),
                ),
        )
}

fn dialog_row(
    m: M,
    item: ReadSignal<QueuedMessage>,
    index: ReadSignal<usize>,
    focused: Signal<Option<SharedString>>,
    reorder: Reorder,
) -> impl IntoElement {
    let q = m.q;
    let props = q.props;
    let id = item.with_untracked(|i| i.id.clone());
    let position = {
        let id = id.clone();
        computed(move || {
            q.ids
                .with(|ids| ids.iter().position(|i| *i == id))
                .unwrap_or(0)
                + 1
        })
    };
    let position = move || position.get();
    let is_selected = {
        let id = id.clone();
        move || m.chosen.with(|c| c.contains(&id))
    };
    let is_editing = {
        let id = id.clone();
        move || {
            m.editing
                .with(|e| e.as_ref().is_some_and(|(i, _)| *i == id))
        }
    };
    let is_sending = { move || props.sending.get() && position() == 1 };
    let lifted = {
        let id = id.clone();
        move || {
            reorder
                .drag
                .with(|d| d.as_ref().is_some_and(|d| d.id == id))
        }
    };
    let check = element_ref();
    {
        let mut c = m.checks.with(|c| c.clone());
        c.retain(|(i, _)| *i != id);
        c.push((id.clone(), check));
        m.checks.replace(c);
    }
    let coarse = !is_desktop();
    let id_toggle = id.clone();
    let checkbox_part = view().flex_row().h_5().items_center().child(
        checkbox()
            .element_ref(&check)
            .checked({
                let is_selected = is_selected.clone();
                move || Some(is_selected())
            })
            .accessibility_label(move || Some((q.labels.get().select)(position() as f64)))
            .on_checked_change(move |checked: &bool| {
                let id = id_toggle.clone();
                m.selected.update(|s| {
                    if *checked {
                        if !s.contains(&id) {
                            s.push(id.clone());
                        }
                    } else {
                        s.retain(|i| *i != id);
                    }
                });
                after_answer(move || check.focus());
            }),
    );
    let grab = {
        let id = id.clone();
        move |_: &ResponderEvent| reorder.grant(id.clone(), &m.visible.get_untracked())
    };
    let drag_move = {
        let id = id.clone();
        move |e: &ResponderEvent| {
            reorder.moved(&id, &m.visible.get_untracked(), e.gesture.delta.y.0)
        }
    };
    let release = move |_: &ResponderEvent| {
        if let Some(next) = reorder.release(&m.visible.get_untracked()) {
            m.reorder(apply_order(&q.ids.get_untracked(), &next));
        }
    };
    let handle = {
        let is_editing = is_editing.clone();
        let editing_drag = is_editing.clone();
        let editing_disabled = is_editing.clone();
        view()
            .test_id(&format!("queue:manager:handle:{id}"))
            .disabled(move || !props.reorderable.get() || editing_disabled())
            .accessible(false)
            .flex_row()
            .h_5()
            .w(px(14.0))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .style_when(
                {
                    let is_editing = is_editing.clone();
                    move || !props.reorderable.get() || is_editing()
                },
                |s| s.opacity(0.5),
            )
            .claim_touches(TouchClaim::on_start().ask(
                move |r: &nsh_core::element::ClaimRequest| {
                    if props.reorderable.get_untracked()
                        && !untracked(&editing_drag)
                        && r.event.gesture.active_touches <= 1
                    {
                        r.claim();
                    }
                },
            ))
            .on_responder_grant(grab)
            .on_responder_move(drag_move)
            .on_responder_release(release)
            .on_responder_terminate(move |_: &ResponderEvent| reorder.cancel())
            .child(
                glyph_stroked(|| IconName::DragDropVertical, None, "2")
                    .size(px(14.0))
                    .style_with(|s| s.tint_color(color::subtle_foreground())),
            )
    };
    let body_id = format!("queue:text-box:manager:{id}");
    let words_id = format!("queue:text:manager:{id}");
    let from_id = format!("queue:manager:from:{id}");
    let body = view()
        .test_id(&body_id)
        .min_h_6()
        .min_w_0()
        .flex_1()
        .child(when(
            {
                let is_editing = is_editing.clone();
                move || is_editing()
            },
            move || edit_form(m),
        ))
        .child(when(
            {
                let is_editing = is_editing.clone();
                move || !is_editing()
            },
            move || {
                let from_id = from_id.clone();
                let words_id = words_id.clone();
                view()
                    .child(when(
                        move || item.with(|i| i.from.is_some()),
                        move || {
                            view()
                                .test_id(&from_id)
                                .flex_row()
                                .min_w_0()
                                .overflow_hidden()
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(20.0)))
                                        .text_color(color::muted_foreground())
                                })
                                .child(from_part(q, item, "manager-from"))
                        },
                    ))
                    .child(
                        view()
                            .flex_row()
                            .min_w_0()
                            .items_start()
                            .gap_1()
                            .child(when(
                                move || item.with(|i| i.icon.is_some()),
                                move || {
                                    view().flex_row().h_5().items_center().child(
                                        glyph_stroked(
                                            move || item.with(|i| i.icon.unwrap_or_default()),
                                            Some(IconTone::Muted),
                                            "2",
                                        )
                                        .size(px(14.0)),
                                    )
                                },
                            ))
                            .child(
                                text(move || item.with(|i| i.text.clone()))
                                    .test_id(&words_id)
                                    .min_w_0()
                                    .style_with(|s| {
                                        s.text_size(px(number::text_2sm()))
                                            .line_height(LineHeight::Points(px(20.0)))
                                    }),
                            ),
                    )
                    .child(when(
                        move || item.with(|i| !i.attachments.is_empty()),
                        move || manager_files(q, item),
                    ))
            },
        ));
    let actions = {
        let (id_send, id_remove) = (id.clone(), id.clone());
        let leave = {
            let id = id.clone();
            move || {
                let visible = m.visible.get_untracked();
                if let Some(i) = visible.iter().position(|v| *v == id) {
                    m.focus_row(
                        visible
                            .get(i + 1)
                            .or_else(|| i.checked_sub(1).and_then(|p| visible.get(p))),
                    );
                }
            }
        };
        let leave = Rc::new(leave);
        let (leave_send, leave_remove) = (leave.clone(), leave.clone());
        let is_sending2 = is_sending;
        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .my(px(-2.0))
            .child(when(
                move || !is_sending(),
                move || {
                    let (id_send, id_remove) = (id_send.clone(), id_remove.clone());
                    let (leave_send, leave_remove) = (leave_send.clone(), leave_remove.clone());
                    view()
                        .flex_row()
                        .test_id(&format!(
                            "queue:actions:manager:{}",
                            item.with_untracked(|i| i.id.clone())
                        ))
                        .style_with(move |s| if coarse { s } else { s.opacity(0.0) })
                        .group_hover(|s| s.opacity(1.0))
                        .group_focus_within(|s| s.opacity(1.0))
                        .child(when(
                            move || {
                                (props.saves_edits.get() || props.edits.get())
                                    && item.with(|i| i.editable)
                            },
                            move || {
                                icon_action(
                                    move || q.labels.get().edit,
                                    IconName::PencilEdit02,
                                    28.0,
                                    Some(item),
                                    move || m.start_edit(&item.get_untracked()),
                                )
                            },
                        ))
                        .child(when(
                            move || props.sends_now.get(),
                            move || {
                                let id = id_send.clone();
                                let leave = leave_send.clone();
                                icon_action(
                                    move || q.labels.get().send_now,
                                    IconName::ArrowUpDouble,
                                    28.0,
                                    Some(item),
                                    move || {
                                        leave();
                                        q.cx.emit(ComposerQueueEvent::SendNow(id.clone()));
                                    },
                                )
                            },
                        ))
                        .child(when(
                            move || props.removable.get(),
                            move || {
                                let id = id_remove.clone();
                                let leave = leave_remove.clone();
                                icon_action(
                                    move || q.labels.get().remove,
                                    IconName::Cancel01,
                                    28.0,
                                    Some(item),
                                    move || {
                                        leave();
                                        m.remove(vec![id.clone()]);
                                    },
                                )
                            },
                        ))
                },
            ))
            .child(when(is_sending2, move || {
                text(move || q.labels.get().sending).style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::muted_foreground())
                })
            }))
            .child(when(
                move || !is_sending2() && item.with(|i| i.time.is_some()),
                move || {
                    text(move || item.with(|i| i.time.clone().unwrap_or_default()))
                        .w_8()
                        .text_right()
                        .tabular_nums()
                        .style_with(|s| {
                            s.text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(number::leading_xs())))
                                .text_color(color::muted_foreground())
                        })
                },
            ))
    };
    let is_editing_style = is_editing.clone();
    let is_selected_style = is_selected.clone();
    let lifted_style = lifted.clone();
    let is_sending_mark = is_sending;
    view()
        .test_id(&format!("queue:manager:{id}"))
        .group()
        .relative()
        .flex_row()
        .items_start()
        .gap_2()
        .px_3()
        .py_2()
        .on_layout({
            let id = id.clone();
            move |b: &Bounds<Points>| reorder.report(&id, b.origin.y.0, b.size.height.0)
        })
        .on(EventKind::FocusIn, {
            let id = id.clone();
            move |_: &EventPayload| focused.set(Some(id.clone()))
        })
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            focused.set(None)
        })
        .style_with(move |s| {
            let s = s
                .rounded(px(number::radius_lg()))
                .translate_y(px(reorder.offset(index.get())));
            let s = if is_selected_style() {
                s.bg(color::muted().opacity(0.6))
            } else {
                s
            };
            let s = if is_editing_style() {
                s.bg(color::background())
                    .shadow(crate::theme::shadow::FLOAT.layers())
            } else {
                s
            };
            if lifted_style() {
                s.z_index(10)
                    .bg(color::background())
                    .shadow_lg()
                    .ring(px(1.0))
                    .ring_color(color::border())
            } else {
                s
            }
        })
        .hover(|s| s.bg(color::muted().opacity(0.5)))
        .child(checkbox_part)
        .child(when(is_sending_mark, move || {
            spinner(move || q.labels.get().sending)
        }))
        .child(when(move || !is_sending_mark(), move || handle.clone()))
        .child(queue_index(position, true, true).mt(px(1.0)))
        .child(body)
        .child(when(move || !is_editing(), move || actions.clone()))
}

/// A message's files in the manager: its pictures by name or count, each
/// other file by name.
fn manager_files(q: Q, item: ReadSignal<QueuedMessage>) -> impl IntoElement {
    let images = move || {
        item.with(|i| {
            i.attachments
                .iter()
                .filter(|a| a.kind == QueuedAttachmentKind::Image)
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let others = move || {
        item.with(|i| {
            i.attachments
                .iter()
                .filter(|a| a.kind != QueuedAttachmentKind::Image)
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let file = |icon: IconName, words: Box<dyn Fn() -> SharedString>| {
        view()
            .flex_row()
            .items_center()
            .gap_1()
            .child(glyph(icon, Some(IconTone::Muted), 12.0))
            .child(text(words))
    };
    view()
        .mt_1()
        .flex_row()
        .flex_wrap()
        .gap_3()
        .style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .child(when(
            move || !images().is_empty(),
            move || {
                file(
                    IconName::Image01,
                    Box::new(move || {
                        let images = images();
                        if images.len() == 1 {
                            images[0].name.clone()
                        } else {
                            (q.labels.get().images)(images.len() as f64)
                        }
                    }),
                )
            },
        ))
        .child(each(
            others,
            |a| a.id.clone(),
            move |a, _| {
                file(
                    IconName::File01,
                    Box::new(move || a.with(|a| a.name.clone())),
                )
            },
        ))
}

/// A row edited where it is: the text keeps its place and look, with a
/// caret; Cancel and Save under it, 28 points, with their keys.
fn edit_form(m: M) -> impl IntoElement {
    let q = m.q;
    let words = move || {
        m.editing
            .with(|e| e.as_ref().map(|(_, t)| t.clone()).unwrap_or_default())
    };
    let end = untracked(|| words().encode_utf16().count());
    view()
        .flex_col()
        .gap_2()
        .child(
            nsh_core::element::input()
                .test_id("queue:edit")
                .multiline(true)
                .auto_focus(true)
                .selected_range((end as u32, end as u32))
                .submit_behavior(nsh_core::SubmitBehavior::Submit)
                .optional_label(move || Some(q.labels.get().edit))
                .value(move || words().to_string())
                .on_change(move |v: &str| {
                    m.editing.update(|e| {
                        if let Some((_, t)) = e {
                            *t = SharedString::from(v.to_owned());
                        }
                    })
                })
                .on_submit(move |_: &str| m.save_edit())
                .w_full()
                .p_0()
                .outline_none()
                .style_with(|s| {
                    s.bg(AdaptiveColor::TRANSPARENT)
                        .text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(20.0)))
                        .text_color(color::foreground())
                }),
        )
        .child(
            view()
                .flex_row()
                .justify_end()
                .gap_1()
                .child(
                    button()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .style_with(|s| s.h_7())
                        .accessibility_label(move || Some(q.labels.get().cancel))
                        .on_press(move || m.cancel_edit())
                        .child(text(move || q.labels.get().cancel))
                        .child(key_hint("Esc", color::muted_foreground)),
                )
                .child(
                    button()
                        .size(ButtonSize::Xs)
                        .style_with(|s| s.h_7())
                        .accessibility_label(move || Some(q.labels.get().save))
                        .on_press(move || m.save_edit())
                        .child(text(move || q.labels.get().save))
                        .child(key_hint("↵", || color::primary_foreground().opacity(0.7))),
                ),
        )
}

/// A key after a button's words, in its own grey.
fn key_hint(key: &'static str, tint: fn() -> AdaptiveColor) -> impl IntoElement {
    text(key).accessible(false).style_with(move |s| {
        s.text_size(px(number::text_2xs()))
            .line_height(LineHeight::Points(px(number::leading_2xs())))
            .text_color(tint())
    })
}

/// The manager's foot: its keys, and how many the search shows.
fn keys_foot(m: M) -> impl IntoElement {
    let q = m.q;
    let pair = |keys: &'static [&'static str], words: fn(&ComposerQueueLabels) -> SharedString| {
        let mut row = view().flex_row().items_center().gap_1();
        for k in keys {
            row = row.child(crate::ui::kbd::kbd().child(text(*k)));
        }
        row.child(text(move || words(&q.labels.get())))
    };
    view()
        .accessible(false)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .border_t_1()
        .px_4()
        .py_3()
        .style_with(|s| {
            s.border_color(color::border())
                .text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::muted_foreground())
        })
        .child(pair(&["↑", "↓"], |l| l.keys_move.clone()))
        .child(pair(&["⌥↑", "⌥↓"], |l| l.keys_reorder.clone()))
        .child(pair(&["space"], |l| l.keys_select.clone()))
        .child(pair(&["E"], |l| l.keys_edit.clone()))
        .child(pair(&["⌫"], |l| l.keys_remove.clone()))
        .child(pair(&["⌘↵"], |l| l.keys_send_now.clone()))
        .child(
            text(move || {
                (q.labels.get().shown)(
                    m.shown.with(|s| s.len() as f64),
                    q.props.items.with(|i| i.len() as f64),
                )
            })
            .ms(Length::Auto)
            .tabular_nums(),
        )
}

#[cfg(test)]
mod formatted_tests {
    use super::*;

    #[test]
    fn indexed_formatters_use_the_requested_position_or_count() {
        let words = |label: &'static str| Some(vec!["zero".into(), label.into()]);
        let labels = ComposerQueueFormatted {
            editing: words("Edit first"),
            images: words("One image"),
            messages: words("One message"),
            shown: words("One visible"),
            announce_removed: words("Removed one"),
            removed: Some("Removed items".into()),
            ..Default::default()
        }
        .apply(ComposerQueueLabels::default());
        assert_eq!((labels.editing.0)(1.0).as_ref(), "Edit first");
        assert_eq!((labels.images.0)(1.0).as_ref(), "One image");
        assert_eq!((labels.messages.0)(1.0).as_ref(), "One message");
        assert_eq!((labels.shown.0)(1.0, 3.0).as_ref(), "One visible");
        assert_eq!((labels.announce_removed.0)(1.0).as_ref(), "Removed one");
        assert_eq!((labels.announce_removed.0)(2.0).as_ref(), "Removed items");
    }
}

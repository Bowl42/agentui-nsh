//! MediaGallery: agentui's `src/components/media-gallery.tsx`, written by
//! hand: images,
//! videos and recordings in a message, in their order. An image on its own
//! is a card at its own shape; several are square thumbnails (`grid`) or
//! cards (`flow`); each opens a viewer of them all in a dialog. A video or
//! a recording is a card with the media viewer's controls. One plays at a
//! time, in a gallery or, under a [`MediaGalleryProvider`], a conversation.
//! The playback is `crate::viewers::media`: a video nsh's `video`, a
//! recording nsh's `AudioPlayer` (agentui's `<audio>`).
// tsx2rs-override: src/components/media-gallery.tsx#MediaGallery
// source-sha256: 52db2a634d6ef4da6f75383219763acf2de051fc0cd372fb297392cf1335306a
// source-rev: 00d0a93
// tsx2rs-override: src/components/media-gallery.tsx#MediaGalleryAction
// source-sha256: 6a33a13d7c9abf91583cfb611ac07c6bb9863a800a5ea7afbf96b61686a35a92
// source-rev: 00d0a93
// tsx2rs-override: src/components/media-gallery.tsx#MediaGalleryProvider
// source-sha256: fc178426723a6e65ce2513a61724414e9e86f26b4f0aae7c0189267f1638e407
// source-rev: 00d0a93

use std::{cell::Cell, collections::HashMap, rc::Rc};

use nsh_core::{
    LineHeight, LiveRegion,
    element::{ImageSrc, ResizeMode},
    prelude::*,
};

use super::{
    copy_button::{CopyButtonLabels, copy_button},
    floating_button::floating_button,
    media_viewer::MediaKind,
};
use crate::scroll::scroll;
use crate::{
    func::Func,
    node::Content,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        dialog::{DialogSize, dialog, dialog_title},
        icon::{IconName, glyph_stroked},
    },
    viewers::media::{self, Media, MediaBarExtras, MediaBarLook, PlaybackLabels},
};

pub use crate::viewers::media::MediaCaptions;

/// Where an item is (agentui's `MediaState["status"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MediaStatus {
    /// Made: there to show (by default with a `src`).
    #[default]
    Done,
    /// Being made: a placeholder of its shape says so (by default without
    /// a `src`).
    Pending,
    /// Not loaded until the reader asks (the `LoadRequest` event).
    Deferred,
    /// It could not be made.
    Error,
}

/// How several images are laid out (agentui's `layout`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MediaGalleryLayout {
    /// Square thumbnails.
    #[default]
    Grid,
    /// Each in its card at its own shape.
    Flow,
}

/// An image, a video or a recording of a gallery (agentui's `MediaItem`:
/// `MediaImage`, `MediaVideo`, `MediaAudio` as one struct, the union's
/// fields optional, its `kind` telling them apart).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MediaItem {
    /// `image` (by default), `video` or `audio`.
    pub kind: Option<MediaKind>,
    /// Its key among the others; by default its place and `src`.
    pub id: Option<SharedString>,
    /// Its address, once it is there.
    pub src: Option<SharedString>,
    /// Where it is; by default `done` with a `src`, `pending` without.
    pub status: Option<MediaStatus>,
    /// While pending, how long it has taken, as the app words it ("8s").
    pub elapsed: Option<SharedString>,
    /// A deferred one's size, on its button ("2.4 MB").
    pub file_size: Option<SharedString>,
    /// Whether the app loads it when asked (agentui's `onLoadRequest`; the
    /// `LoadRequest` event).
    #[prop(default)]
    pub has_load_request: bool,
    /// An image's `alt`: what it shows.
    #[prop(default)]
    pub alt: SharedString,
    /// Its width in pixels, if known (or asked for while it is made).
    pub width: Option<f64>,
    /// Its height in pixels.
    pub height: Option<f64>,
    /// Its shape (width / height) where its size is not known.
    pub aspect_ratio: Option<f64>,
    /// An image's smaller copy: its thumbnail among several; where it is
    /// larger, shown till it has loaded.
    pub thumbnail: Option<SharedString>,
    /// An image's copies to choose from (`<img srcset>`): parsed and matched
    /// against the rendered width and display pixel ratio.
    pub src_set: Option<SharedString>,
    /// An image's stand-in till it has loaded, under its thumbnail.
    pub placeholder: Option<SharedString>,
    /// An image's title under it (by default its `alt`); a video's or a
    /// recording's name (text).
    pub title: Option<Content>,
    /// The app's words about it.
    pub description: Option<Content>,
    /// After an image's description, a shade lighter (its cost).
    pub end: Option<Content>,
    /// The app's buttons in its card.
    pub actions: Option<Content>,
    /// A video's or a recording's length in seconds, if known before it
    /// loads.
    pub duration: Option<f64>,
    /// What is said in it, shown when asked for.
    pub transcript: Option<Content>,
    /// A video's picture before it plays.
    pub poster: Option<SharedString>,
    /// A video's captions (not shown: nsh's video takes no tracks).
    #[prop(default)]
    pub captions: Vec<MediaCaptions>,
}

impl MediaItem {
    fn kind(&self) -> MediaKind {
        self.kind.unwrap_or(MediaKind::Image)
    }

    fn is_image(&self) -> bool {
        self.kind() == MediaKind::Image
    }

    /// agentui's `statusOf`: `done` with a `src`, `pending` without.
    fn status(&self) -> MediaStatus {
        self.status
            .unwrap_or(if self.src.as_ref().is_some_and(|s| !s.is_empty()) {
                MediaStatus::Done
            } else {
                MediaStatus::Pending
            })
    }

    /// agentui's `opens`: an image the viewer opens, one there to load.
    fn opens(&self) -> bool {
        self.status() == MediaStatus::Done && self.src.is_some()
    }

    /// Its title as text (a video's, a recording's name).
    fn title_text(&self) -> SharedString {
        self.title.as_ref().map(Content::text).unwrap_or_default()
    }
}

/// "3 more": the images not shown, on the last thumbnail.
pub type SayMore = dyn Fn(usize) -> SharedString;
/// "2 of 5": where the viewer is.
pub type SayImagePosition = dyn Fn(usize, usize) -> SharedString;
/// What is said of a kind: "Load image", "This video cannot be played".
pub type SayKind = dyn Fn(MediaKind) -> SharedString;

/// agentui's `MediaGalleryLabels`. From TSX the function labels are the
/// port-only templates and lists of [`MediaGalleryProps`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MediaGalleryLabels {
    /// Its `more`: "3 more".
    #[prop(default = MediaGalleryLabels::default().more)]
    pub more: Func<SayMore>,
    /// Its `position`: "2 of 5".
    #[prop(default = MediaGalleryLabels::default().position)]
    pub position: Func<SayImagePosition>,
    /// Its `previous`.
    #[prop(default = MediaGalleryLabels::default().previous)]
    pub previous: SharedString,
    /// Its `next`.
    #[prop(default = MediaGalleryLabels::default().next)]
    pub next: SharedString,
    /// Its `image`: the viewer's title of an image without `alt`.
    #[prop(default = MediaGalleryLabels::default().image)]
    pub image: SharedString,
    /// Its `failed`: what is said when one cannot be shown or played.
    #[prop(default = MediaGalleryLabels::default().failed)]
    pub failed: Func<SayKind>,
    /// Its `pending`: while one is made.
    #[prop(default = MediaGalleryLabels::default().pending)]
    pub pending: SharedString,
    /// Its `load`: a deferred one's button.
    #[prop(default = MediaGalleryLabels::default().load)]
    pub load: Func<SayKind>,
    /// Its `transcript`.
    #[prop(default = MediaGalleryLabels::default().transcript)]
    pub transcript: SharedString,
    /// Its `copyImage`.
    #[prop(default = MediaGalleryLabels::default().copy_image)]
    pub copy_image: SharedString,
    /// Its `copied`.
    #[prop(default = MediaGalleryLabels::default().copied)]
    pub copied: SharedString,
    /// Its `copyFailed`.
    #[prop(default = MediaGalleryLabels::default().copy_failed)]
    pub copy_failed: SharedString,
    /// Its `openImage`: opening it in a new tab.
    #[prop(default = MediaGalleryLabels::default().open_image)]
    pub open_image: SharedString,
    /// Its `close`: the viewer's close button.
    #[prop(default = MediaGalleryLabels::default().close)]
    pub close: SharedString,
    /// Its `play`.
    #[prop(default = MediaGalleryLabels::default().play)]
    pub play: SharedString,
    /// Its `pause`.
    #[prop(default = MediaGalleryLabels::default().pause)]
    pub pause: SharedString,
    /// Its `mute`.
    #[prop(default = MediaGalleryLabels::default().mute)]
    pub mute: SharedString,
    /// Its `unmute`.
    #[prop(default = MediaGalleryLabels::default().unmute)]
    pub unmute: SharedString,
    /// Its `fullScreen` (no full screen in nsh 0.8.1: unused).
    #[prop(default = MediaGalleryLabels::default().full_screen)]
    pub full_screen: SharedString,
    /// Its `seek`: the seek bar's name.
    #[prop(default = MediaGalleryLabels::default().seek)]
    pub seek: SharedString,
}

impl Default for MediaGalleryLabels {
    fn default() -> Self {
        Self {
            more: Func(Rc::new(|n: usize| format!("{n} more").into())),
            position: Func(Rc::new(|i: usize, n: usize| format!("{i} of {n}").into())),
            previous: "Previous image".into(),
            next: "Next image".into(),
            image: "Image".into(),
            failed: Func(Rc::new(|k: MediaKind| {
                match k {
                    MediaKind::Image => "This image cannot be shown",
                    MediaKind::Video => "This video cannot be played",
                    MediaKind::Audio => "This recording cannot be played",
                }
                .into()
            })),
            pending: "Generating".into(),
            load: Func(Rc::new(|k: MediaKind| {
                match k {
                    MediaKind::Image => "Load image",
                    MediaKind::Video => "Load video",
                    MediaKind::Audio => "Load recording",
                }
                .into()
            })),
            transcript: "Transcript".into(),
            copy_image: "Copy image".into(),
            copied: "Copied".into(),
            copy_failed: "Could not copy".into(),
            open_image: "Open in new tab".into(),
            close: "Close".into(),
            play: "Play".into(),
            pause: "Pause".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            full_screen: "Full screen".into(),
            seek: "Seek".into(),
        }
    }
}

/// A node of an item given with no Rust form (a TSX app's JSX), asked of
/// the gallery's `render_part`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MediaGalleryPart {
    /// The item's index in `items`.
    pub index: f64,
    /// `"title"`, `"description"`, `"end"`, `"actions"` or `"transcript"`.
    pub part: SharedString,
}

/// Who plays now: playing another pauses it (agentui's `useOnePlaying`).
#[derive(Clone, Default)]
struct OnePlaying(Rc<Cell<Option<Player>>>);

/// A player's number and whether it plays.
type Player = (u64, Signal<bool>);

impl OnePlaying {
    fn started(&self, id: u64, playing: Signal<bool>) {
        if let Some((now, other)) = self.0.get()
            && now != id
        {
            other.try_set(false);
        }
        self.0.set(Some((id, playing)));
    }

    fn stopped(&self, id: u64) {
        if self.0.get().is_some_and(|(now, _)| now == id) {
            self.0.set(None);
        }
    }
}

/// agentui's `PlayingContext`: the conversation's one player.
#[derive(Clone)]
struct PlayingContext(OnePlaying);

thread_local! {
    static PLAYERS: Cell<u64> = const { Cell::new(0) };
}

fn next_player() -> u64 {
    PLAYERS.with(|n| {
        n.set(n.get() + 1);
        n.get()
    })
}

/// The props of [`MediaGalleryProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaGalleryProviderProps {
    /// The conversation.
    pub children: Prop<Children>,
}

/// agentui's `MediaGalleryProvider`: around a conversation, one video or
/// recording of its galleries plays at a time.
#[component]
pub fn MediaGalleryProvider(props: MediaGalleryProviderProps) -> impl IntoElement {
    provide_context(PlayingContext(OnePlaying::default()));
    view().child(props.children)
}

/// The props of [`MediaGalleryAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaGalleryActionProps {
    /// Its name, said and shown in its tooltip.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its icon.
    pub children: Prop<Children>,
}

/// The events of a [`MediaGalleryAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaGalleryActionEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// Extra press area on coarse pointers: agentui's `touch` (`-inset-2`, 8pt)
/// and `touchLarge` (`-inset-3`, 12pt). Desktop keeps the visual size.
fn touch_slop(large: bool) -> f32 {
    if crate::platform::is_desktop() {
        0.0
    } else if large {
        12.0
    } else {
        8.0
    }
}

/// agentui's `MediaGalleryAction`: an action on an image, in its card, an
/// icon button whose name is its tooltip.
#[component]
pub fn MediaGalleryAction(
    props: MediaGalleryActionProps,
    cx: Scope<MediaGalleryActionEvent>,
) -> impl IntoElement {
    button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconXs)
        .hit_slop(touch_slop(true))
        .relative()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .tooltip(crate::ui::tooltip::tooltip().child(text(move || props.label.get())))
        .on_press(move || cx.emit(MediaGalleryActionEvent::Press))
        .child(props.children)
}

/// The props of [`MediaGallery`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaGalleryProps {
    /// agentui's `items`, in their order.
    #[prop(default)]
    pub items: Prop<Vec<MediaItem>>,
    /// agentui's `max`: thumbnails shown in a grid; the rest are in the
    /// viewer.
    #[prop(default = 6.0)]
    pub max: Prop<f64>,
    /// agentui's `layout`.
    #[prop(default)]
    pub layout: Prop<MediaGalleryLayout>,
    /// Whether the app opens an image itself (agentui's `onOpen` given; the
    /// `Open` event), in place of the gallery's viewer.
    #[prop(default)]
    pub has_open: Prop<bool>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<MediaGalleryLabels>,
    /// `labels.more` as text, `\u{1}` the count (port-only: from TSX).
    pub more_template: Prop<Option<SharedString>>,
    /// `labels.position` as text, `\u{1}` the image and `\u{2}` the count
    /// (port-only).
    pub position_template: Prop<Option<SharedString>>,
    /// `labels.failed` said of an image, a video and a recording, in that
    /// order (port-only).
    pub failed_kinds: Prop<Option<Vec<SharedString>>>,
    /// `labels.load` said of an image, a video and a recording (port-only).
    pub load_kinds: Prop<Option<Vec<SharedString>>>,
    /// Renders an item's node given with no Rust form (a TSX app's JSX).
    pub render_part: Prop<Option<Renderer<MediaGalleryPart>>>,
    /// The width of the column its grid spans are shares of (port-only):
    /// agentui's spans are of the conversation's column; by default the
    /// gallery's own width. An agent turn that narrows a part to its card
    /// gives its column here.
    pub column: Prop<Option<f64>>,
    /// Its automation id; its items' cards are `<id>:card:<index>`, their
    /// pictures or players `<id>:frame:<index>` (port-only).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Route image decode completion through `ImageDecode` + `image_decode_done`
    /// so a TSX face can await `Image.prefetch` (port-only; pure Rust callers
    /// leave this `false` and mark loaded directly on `<image>` `on_load`).
    #[prop(default)]
    pub answers_by_methods: Prop<bool>,
}

/// The events of a [`MediaGallery`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaGalleryEvent {
    /// An image was opened while the app opens them (`onOpen(image,
    /// index)`): its index among the images.
    #[args(index)]
    Open(f64),
    /// The reader asks for a deferred item (its `onLoadRequest`): its index
    /// in `items`.
    #[args(index)]
    LoadRequest(f64),
    /// A video or recording played to its end (`mediaProps`' `ended`).
    #[args(index)]
    Ended(f64),
    /// Where a video or recording is as it plays (`mediaProps`'
    /// `timeupdate`).
    TimeUpdate {
        /// Its index in `items`.
        index: f64,
        /// Where it is, in seconds.
        current_time: f64,
        /// Its length.
        duration: f64,
    },
    /// Asks the TSX face (`answers_by_methods`) to finish decoding an image
    /// whose native `<image>` fired `on_load`; answered via `image_decode_done`.
    ImageDecode {
        /// Opaque request id echoed to `image_decode_done`.
        id: f64,
        /// The loaded image source URL.
        src: SharedString,
    },
}

/// A [`MediaGallery`]'s methods: its players' (agentui's `mediaProps.ref`,
/// the media element), by the item's index.
pub struct MediaGalleryMethods {
    players: Stored<Option<HashMap<usize, (Media, f64)>>>,
    image_decodes: Stored<Vec<(f64, crate::answer::Reply<()>)>>,
}

#[methods]
impl MediaGalleryMethods {
    /// Goes to `seconds` in the item's video or recording.
    pub fn seek(&self, index: f64, seconds: f64) {
        if let Some((m, hint)) = self.player(index) {
            m.seek(seconds, m.length(Some(hint)));
        }
    }

    /// Plays it.
    pub fn play(&self, index: f64) {
        if let Some((m, _)) = self.player(index) {
            m.playing.set(true);
        }
    }

    /// Pauses it.
    pub fn pause(&self, index: f64) {
        if let Some((m, _)) = self.player(index) {
            m.playing.set(false);
        }
    }

    /// Completes a pending `ImageDecode` request under `answers_by_methods`.
    pub fn image_decode_done(&self, id: f64) {
        let mut pending = self.image_decodes.replace(Vec::new());
        if let Some(pos) = pending.iter().position(|(k, _)| *k == id) {
            let (_, reply) = pending.remove(pos);
            reply.ok(());
        }
        self.image_decodes.replace(pending);
    }
}

impl MediaGalleryMethods {
    fn player(&self, index: f64) -> Option<(Media, f64)> {
        self.players.with(|p| {
            p.as_ref()
                .and_then(|map| map.get(&(index.max(0.0) as usize)).copied())
        })
    }
}

/// agentui's grid: its gutter.
const GUTTER: f32 = 16.0;
/// The tallest an image at its own shape is shown.
const IMAGE_HEIGHT: f64 = 240.0;
/// One taller than wide, as tall as this.
const TALL_HEIGHT: f64 = 320.0;
/// The tallest a video is shown.
const VIDEO_HEIGHT: f32 = 400.0;

/// `w-span-<cols>`: `cols` of twelve columns of `width`, gutters between.
fn span(width: f32, cols: f32) -> f32 {
    ((width + GUTTER) * cols / 12.0 - GUTTER).max(0.0)
}

/// An image's shape: its width shown and its ratio (agentui's `shape`):
/// its own, no taller than 240 (320 for one taller than wide), no wider
/// than it is; square at 240 till its shape is known.
fn shape(item: &MediaItem, natural: Option<(f64, f64)>) -> (f64, f64) {
    let width = item.width.or(natural.map(|n| n.0));
    let height = item.height.or(natural.map(|n| n.1));
    let ratio = match (width, height) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Some(w / h),
        _ => item.aspect_ratio.filter(|r| *r > 0.0),
    };
    match ratio {
        Some(r) => (
            width
                .unwrap_or(f64::INFINITY)
                .min(r * if r < 1.0 { TALL_HEIGHT } else { IMAGE_HEIGHT }),
            r,
        ),
        None => (IMAGE_HEIGHT, 1.0),
    }
}

/// agentui's `clock`: "1:05", "1:02:09"; nothing for no length.
fn clock(seconds: Option<f64>) -> Option<SharedString> {
    let s = seconds.filter(|s| s.is_finite())?;
    let whole = s.round().max(0.0) as u64;
    let (h, m, rest) = (whole / 3600, (whole % 3600) / 60, whole % 60);
    Some(if h > 0 {
        format!("{h}:{m:02}:{rest:02}").into()
    } else {
        format!("{m}:{rest:02}").into()
    })
}

/// A template's markers filled.
fn fill(template: &str, first: usize, second: usize) -> SharedString {
    template
        .replace('\u{1}', &first.to_string())
        .replace('\u{2}', &second.to_string())
        .into()
}

/// The words of a gallery, the port-only templates over the labels.
#[derive(Clone, PartialEq)]
struct Words {
    labels: MediaGalleryLabels,
    more: Option<SharedString>,
    position: Option<SharedString>,
    failed: Option<Vec<SharedString>>,
    load: Option<Vec<SharedString>>,
}

fn by_kind(list: &Option<Vec<SharedString>>, kind: MediaKind) -> Option<SharedString> {
    let at = match kind {
        MediaKind::Image => 0,
        MediaKind::Video => 1,
        MediaKind::Audio => 2,
    };
    list.as_ref().and_then(|l| l.get(at).cloned())
}

impl Words {
    fn more(&self, n: usize) -> SharedString {
        match &self.more {
            Some(t) => fill(t, n, 0),
            None => (self.labels.more)(n),
        }
    }

    fn position(&self, i: usize, n: usize) -> SharedString {
        match &self.position {
            Some(t) => fill(t, i, n),
            None => (self.labels.position)(i, n),
        }
    }

    fn failed(&self, kind: MediaKind) -> SharedString {
        by_kind(&self.failed, kind).unwrap_or_else(|| (self.labels.failed)(kind))
    }

    fn load(&self, kind: MediaKind) -> SharedString {
        by_kind(&self.load, kind).unwrap_or_else(|| (self.labels.load)(kind))
    }

    fn playback(&self, kind: MediaKind) -> PlaybackLabels {
        let l = &self.labels;
        PlaybackLabels {
            play: l.play.clone(),
            pause: l.pause.clone(),
            mute: l.mute.clone(),
            unmute: l.unmute.clone(),
            full_screen: l.full_screen.clone(),
            seek: l.seek.clone(),
            failed: self.failed(kind),
            transcript: l.transcript.clone(),
            ..PlaybackLabels::agentui(kind == MediaKind::Video)
        }
    }
}

/// A gallery's rows: consecutive images in a row each, a video or a
/// recording on its own (agentui's `rows`).
#[derive(Debug, Clone, PartialEq)]
enum Row {
    Images(Vec<usize>),
    Player(usize),
}

fn rows_of(items: &[MediaItem], shown: usize) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut image = 0;
    for (at, item) in items.iter().enumerate() {
        if !item.is_image() {
            rows.push(Row::Player(at));
            continue;
        }
        image += 1;
        if image > shown {
            continue;
        }
        match rows.last_mut() {
            Some(Row::Images(list)) => list.push(at),
            _ => rows.push(Row::Images(vec![at])),
        }
    }
    rows
}

/// An item's key (agentui's `key`): its `id`, else its place and `src`.
#[cfg(test)]
fn key_of(item: &MediaItem, at: usize) -> SharedString {
    item.id
        .clone()
        .unwrap_or_else(|| format!("{at}:{}", item.src.clone().unwrap_or_default()).into())
}

/// Non-allocating key for an item in an `each`. `simple` distinguishes a
/// ready openable thumbnail (fast path) from a placeholder/stand-in tile so
/// state transitions remount cleanly.
#[derive(Clone, PartialEq, Eq, Hash)]
enum ItemKey {
    Id(SharedString, bool),
    At(usize, Option<SharedString>, bool),
}

impl ItemKey {
    fn of(item: &MediaItem, at: usize, simple: bool) -> Self {
        match &item.id {
            Some(id) => Self::Id(id.clone(), simple),
            None => Self::At(at, item.src.clone(), simple),
        }
    }
}

/// Non-allocating key for a row in the gallery's `each`.
#[derive(Clone, PartialEq, Eq, Hash)]
enum RowKey {
    Images(usize, bool),
    Player(ItemKey),
}

/// Lightweight per-thumbnail projection carried by `each`, so appending a
/// new thumbnail does not notify existing tiles whose `src` and `alt` did
/// not change.
#[derive(Clone, PartialEq)]
struct ThumbEntry {
    at: usize,
    src: SharedString,
    alt: SharedString,
    key: ItemKey,
    simple: bool,
}

/// Parses an HTML `srcset` attribute (`url 512w, url2 2x`) and selects the
/// smallest candidate meeting `css_width * pixel_ratio` (for `w` descriptors)
/// or `pixel_ratio` (for `x` descriptors), else the largest candidate.
fn pick_src_set(src_set: &str, css_width: f64, pixel_ratio: f64) -> Option<SharedString> {
    let ratio = pixel_ratio.max(1.0);
    let target_w = (css_width * ratio).max(1.0);
    let mut widths: Vec<(f64, &str)> = Vec::new();
    let mut densities: Vec<(f64, &str)> = Vec::new();

    let mut rest = src_set.trim();
    while !rest.is_empty() {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        if rest.is_empty() {
            break;
        }
        let url_end = if rest.starts_with("data:") {
            rest.find(|c: char| c.is_ascii_whitespace())
                .unwrap_or(rest.len())
        } else {
            rest.find(|c: char| c.is_ascii_whitespace() || c == ',')
                .unwrap_or(rest.len())
        };
        let mut url = &rest[..url_end];
        rest = &rest[url_end..];
        if !rest.starts_with(|c: char| c.is_ascii_whitespace()) && url.ends_with(',') {
            url = url.trim_end_matches(',');
        }
        let desc = if rest.starts_with(',') {
            rest = &rest[1..];
            ""
        } else if let Some(comma) = rest.find(',') {
            let d = rest[..comma].trim();
            rest = &rest[comma + 1..];
            d
        } else {
            let d = rest.trim();
            rest = "";
            d
        };
        let url = url.trim();
        if url.is_empty() {
            continue;
        }
        if desc.is_empty() {
            densities.push((1.0, url));
        } else if let Some(w_str) = desc.strip_suffix('w')
            && let Ok(w) = w_str.parse::<f64>()
            && w > 0.0
        {
            widths.push((w, url));
        } else if let Some(x_str) = desc.strip_suffix('x')
            && let Ok(x) = x_str.parse::<f64>()
            && x > 0.0
        {
            densities.push((x, url));
        }
    }

    if !widths.is_empty() {
        widths.sort_by(|a, b| a.0.total_cmp(&b.0));
        let chosen = widths
            .iter()
            .find(|(w, _)| *w >= target_w)
            .or_else(|| widths.last())
            .map(|(_, u)| *u)?;
        return Some(SharedString::from(chosen.to_owned()));
    }
    if !densities.is_empty() {
        densities.sort_by(|a, b| a.0.total_cmp(&b.0));
        let chosen = densities
            .iter()
            .find(|(x, _)| *x >= ratio)
            .or_else(|| densities.last())
            .map(|(_, u)| *u)?;
        return Some(SharedString::from(chosen.to_owned()));
    }
    None
}

impl ThumbEntry {
    fn from_item(item: &MediaItem, at: usize) -> Self {
        let simple =
            item.opens() && item.status() == MediaStatus::Done && item.placeholder.is_none();
        let src = item
            .src_set
            .as_deref()
            .and_then(|s| {
                // agentui's thumbnail sizes: `(min-width: 40rem) 7rem, 6rem` (112pt / 96pt).
                let css_w = if window().width.0 >= 640.0 {
                    112.0
                } else {
                    96.0
                };
                pick_src_set(s, css_w, f64::from(nsh_core::element::pixel_ratio()))
            })
            .or_else(|| item.thumbnail.clone())
            .or_else(|| item.src.clone())
            .unwrap_or_default();
        Self {
            at,
            src,
            alt: item.alt.clone(),
            key: ItemKey::of(item, at, simple),
            simple,
        }
    }
}

/// Static hairline over an openable thumbnail (uses the tile's unnamed
/// group, avoiding named-group lookup and reactive `opens()` checks).
fn thumb_hairline() -> View {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .rounded_lg()
        .inset_ring(px(1.0))
        .inset_ring_color(|| color::foreground().opacity(0.1))
        .group_hover(|s| s.inset_ring_color(|| color::foreground().opacity(0.3)))
}

/// Its automation id, if it has one (read once: ids are fixed).
fn with_id<T: WithTestId>(element: T, id: Option<SharedString>) -> T {
    match id {
        Some(id) => element.with_test_id(&id),
        None => element,
    }
}

/// An element that takes a test id.
trait WithTestId {
    fn with_test_id(self, id: &str) -> Self;
}

impl WithTestId for View {
    fn with_test_id(self, id: &str) -> Self {
        Interactive::test_id(self, id)
    }
}

impl WithTestId for crate::ui::attachment::AttachmentElement {
    fn with_test_id(self, id: &str) -> Self {
        ComponentBuilder::test_id(self, id)
    }
}

fn icon(name: IconName, side: f32) -> nsh_core::element::Image {
    glyph_stroked(move || name, None, "2").size(px(side))
}

/// What is not there to show: a surface a step off the card's.
fn stage(s: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
    s.bg(color::muted().opacity(0.5))
}

/// The hairline over a picture (agentui's `after:ring-1
/// after:ring-foreground/10 after:ring-inset`), darker while the pointer is
/// over the picture where a click opens it (`media-gallery-picture` group).
fn hairline(opens: impl Fn() -> bool + Copy + 'static) -> AnyElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .style_with(move |s| {
            let s = s
                .rounded(px(number::radius_lg()))
                .inset_ring(px(1.0))
                .inset_ring_color(color::foreground().opacity(0.1));
            if opens() {
                s.group_hover_named("media-gallery-picture", |s| {
                    s.inset_ring_color(color::foreground().opacity(0.3))
                })
            } else {
                s
            }
        })
        .into_element()
}

/// agentui's `Placeholder`: in place of what is not there to show. Being
/// made: its words shimmering (still where less motion is asked) and how
/// long it has taken; deferred: a button that asks for it with its size;
/// failed: its icon and why.
#[allow(clippy::too_many_arguments)]
fn placeholder(
    kind: MediaKind,
    state: MediaStatus,
    item: impl Fn() -> MediaItem + Copy + 'static,
    name: impl Fn() -> SharedString + 'static,
    compact: bool,
    quiet: bool,
    words: impl Fn() -> Words + Copy + 'static,
    on_load: impl Fn() + Copy + 'static,
) -> AnyElement {
    match state {
        MediaStatus::Pending => view()
            .absolute()
            .inset_0()
            .flex_row()
            .items_center()
            .justify_center()
            .p_2()
            .role(AccessibilityRole::Group)
            .label(move || words().labels.pending)
            .accessibility_live_region(|| LiveRegion::Polite)
            .accessibility_state(|| AccessibilityState {
                busy: true,
                ..AccessibilityState::default()
            })
            .style_with(|s| {
                stage(s)
                    .text_size(px(number::text_xs()))
                    .line_height(LineHeight::Points(px(number::leading_xs())))
                    .text_color(color::muted_foreground())
            })
            .child(crate::shimmer::shimmer(
                || true,
                12.0,
                text(move || {
                    let pending = words().labels.pending;
                    match item().elapsed.filter(|e| !e.is_empty()) {
                        Some(e) => SharedString::from(format!("{pending} · {e}")),
                        None => pending,
                    }
                })
                .text_center()
                .tabular_nums(),
            ))
            .into_element(),
        MediaStatus::Deferred => {
            let load = move || words().load(kind);
            let named = move || {
                let load = load();
                Some(match item().file_size {
                    Some(size) => SharedString::from(format!("{load}, {size}")),
                    None => load,
                })
            };
            view()
                .absolute()
                .inset_0()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .p_1()
                .style_with(|s| {
                    stage(s)
                        .text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::muted_foreground())
                })
                .child(
                    floating_button()
                        .size(if compact {
                            ButtonSize::IconSm
                        } else {
                            ButtonSize::Sm
                        })
                        .hit_slop(touch_slop(false))
                        .relative()
                        .accessibility_label(named)
                        .on_press(on_load)
                        .child(icon(IconName::Download01, 16.0))
                        .child(when(
                            move || !compact,
                            move || text(load).flex_shrink(1.0).min_w_0(),
                        ))
                        .child(when(
                            move || !compact && item().file_size.is_some(),
                            move || {
                                text(move || item().file_size.unwrap_or_default())
                                    .tabular_nums()
                                    .style_with(|s| s.text_color(color::muted_foreground()))
                            },
                        )),
                )
                .child(when(
                    move || compact && item().file_size.is_some(),
                    move || {
                        text(move || item().file_size.unwrap_or_default())
                            .accessible(false)
                            .tabular_nums()
                    },
                ))
                .into_element()
        }
        _ => view()
            .absolute()
            .inset_0()
            .test_id(if kind == MediaKind::Image && compact {
                "gallery-thumbnail-failed"
            } else {
                "media-gallery-failed"
            })
            .role(AccessibilityRole::Image)
            .label(name)
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_2()
            .style_with(|s| {
                stage(s)
                    .text_size(px(number::text_xs()))
                    .line_height(LineHeight::Points(px(number::leading_xs())))
                    .text_color(color::muted_foreground())
            })
            .child(
                icon(
                    match kind {
                        MediaKind::Image => IconName::ImageNotFound01,
                        MediaKind::Video => IconName::VideoOff,
                        MediaKind::Audio => IconName::AudioWave01,
                    },
                    20.0,
                )
                .accessible(false),
            )
            .child(when(
                move || !compact && !quiet,
                move || {
                    text(move || words().failed(kind))
                        .text_center()
                        .accessible(false)
                },
            ))
            .into_element(),
    }
}

/// agentui's `ImageActions`: copying it and opening it in a new tab, which
/// every image has; `large` beside the viewer's close (`icon`), else as a
/// card's other actions (`icon-xs`).
fn image_actions(
    src: impl Fn() -> SharedString + Copy + 'static,
    large: bool,
    words: impl Fn() -> Words + Copy + 'static,
) -> [AnyElement; 2] {
    let size = if large {
        ButtonSize::Icon
    } else {
        ButtonSize::IconXs
    };
    let finger = touch_slop(!large);
    [
        copy_button()
            .value("")
            .image(move || Some(src()))
            .size(size)
            .hit_slop(finger)
            .labels(move || {
                let l = words().labels;
                CopyButtonLabels {
                    copy: l.copy_image,
                    copied: l.copied,
                    failed: l.copy_failed,
                }
            })
            .relative()
            .into_element(),
        nsh_base::link()
            .href(move || Some(src()))
            .accessibility_label(move || Some(words().labels.open_image))
            .tooltip(crate::ui::tooltip::tooltip().child(text(move || words().labels.open_image)))
            .when(finger > 0.0, |l| l.hit_slop(EdgeInsets::all(px(finger))))
            .relative()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                let s = s
                    .rounded(px(number::radius_md()))
                    .text_color(color::foreground());
                if large {
                    s.size_8().rounded(px(number::radius_lg()))
                } else {
                    s.size_6()
                }
            })
            .hover(|s| {
                s.style_with(|s| {
                    s.bg(color::muted())
                        .text_color(color::foreground())
                        .dark(|s| s.bg(color::muted().opacity(0.5)))
                })
            })
            .focus_visible(crate::style::focus_ring)
            .child(icon(
                IconName::LinkSquare02,
                if large { 16.0 } else { 14.0 },
            ))
            .into_element(),
    ]
}

/// An item's node: its text, the app's node, or the face's rendering of a
/// TSX app's JSX (`Some(Content::None)`).
fn part(
    content: &Option<Content>,
    at: usize,
    name: &'static str,
    render: Option<Renderer<MediaGalleryPart>>,
) -> Option<AnyElement> {
    match content {
        Some(Content::None) => render.map(|r| {
            r.render(
                format!("{at}:{name}"),
                MediaGalleryPart {
                    index: at as f64,
                    part: name.into(),
                },
            )
            .into_element()
        }),
        Some(c) if c.is_some() => Some(c.place()),
        _ => None,
    }
}

/// Whether an item gives the part (a TSX app's JSX counts).
fn given(content: &Option<Content>) -> bool {
    match content {
        Some(Content::None) => true,
        Some(c) => c.is_some(),
        None => false,
    }
}

/// Optional decode bridge used under `answers_by_methods` so a TSX face can
/// gate stand-in removal on `Image.prefetch`.
#[derive(Clone)]
struct ImageDecodeBridge(std::rc::Rc<dyn Fn(SharedString) -> crate::answer::Replied<()>>);

/// The parts of a gallery its items read.
#[derive(Clone, Copy)]
struct Gallery {
    items: Prop<Vec<MediaItem>>,
    labels: Prop<MediaGalleryLabels>,
    more_template: Prop<Option<SharedString>>,
    position_template: Prop<Option<SharedString>>,
    failed_kinds: Prop<Option<Vec<SharedString>>>,
    load_kinds: Prop<Option<Vec<SharedString>>>,
    width: Signal<f32>,
    render: Prop<Option<Renderer<MediaGalleryPart>>>,
    test_id: Prop<Option<SharedString>>,
    column: Prop<Option<f64>>,
    decode_bridge: Stored<Option<ImageDecodeBridge>>,
    cx: Scope<MediaGalleryEvent>,
}

impl Gallery {
    fn words(self) -> Words {
        Words {
            labels: self.labels.get(),
            more: self.more_template.get(),
            position: self.position_template.get(),
            failed: self.failed_kinds.get(),
            load: self.load_kinds.get(),
        }
    }

    fn words_untracked(self) -> Words {
        Words {
            labels: self.labels.get_untracked(),
            more: self.more_template.get_untracked(),
            position: self.position_template.get_untracked(),
            failed: self.failed_kinds.get_untracked(),
            load: self.load_kinds.get_untracked(),
        }
    }

    /// The reader asks for item `at` (its `onLoadRequest`).
    fn load(self, at: usize) {
        if self
            .items
            .with(|v| v.get(at).is_some_and(|i| i.has_load_request))
        {
            self.cx.emit(MediaGalleryEvent::LoadRequest(at as f64));
        }
    }

    fn id(self, what: &str, at: usize) -> Option<SharedString> {
        self.test_id
            .get()
            .map(|id| SharedString::from(format!("{id}:{what}:{at}")))
    }

    fn span(self, cols: f32) -> Option<f32> {
        let w = match self.column.get() {
            Some(c) if c > 0.0 => c as f32,
            _ => self.width.get(),
        };
        (w > 0.0).then(|| span(w, cols))
    }
}

/// Fast path for a ready, openable square thumbnail without stand-in
/// layers: one button view, one image, and the hairline overlay; zero memos
/// and zero mount effects. Reads only `entry` and `overflow` so sibling
/// additions do not invalidate existing thumbnails.
fn thumbnail_item_fast(
    g: Gallery,
    entry: ReadSignal<ThumbEntry>,
    thumb_w: Memo<Length>,
    overflow: Memo<Option<(usize, usize)>>,
    on_open: impl Fn(usize, ElementRef) + Copy + 'static,
) -> AnyElement {
    let at = entry.with_untracked(|e| e.at);
    let failed_for = signal(None::<SharedString>);
    let is_failed = move || failed_for.get().is_some_and(|s| entry.with(|e| e.src == s));
    let opener = element_ref();
    let more_here = move || {
        overflow
            .get()
            .and_then(|(last, rest)| (last == at).then_some(rest))
            .unwrap_or(0)
    };
    with_id(view(), untracked(|| g.id("card", at)))
        .element_ref(&opener)
        .group()
        .relative()
        .aspect_ratio(1.0)
        .w(thumb_w)
        .flex_shrink_0()
        .overflow_hidden()
        .rounded_lg()
        .bg(color::muted)
        .role(AccessibilityRole::Button)
        .label(move || {
            let alt = entry.with(|e| e.alt.clone());
            let rest = more_here();
            if rest > 0 {
                SharedString::from(format!("{alt}, {}", g.words().more(rest)))
            } else {
                alt
            }
        })
        .focusable(true)
        .outline_none()
        .cursor(Cursor::ZoomIn)
        .focus_visible(|s| {
            s.inset_ring(px(3.0))
                .inset_ring_color(|| color::ring().opacity(0.5))
        })
        .on_press(move || on_open(at, opener))
        .child(
            image(move || ImageSrc::from(entry.with(|e| e.src.clone())))
                .test_id("gallery-thumbnail-image")
                .size_full()
                .object_fit(ResizeMode::Cover)
                .on_error(move |_: &str| {
                    failed_for.set(Some(entry.with_untracked(|e| e.src.clone())))
                }),
        )
        .child(when(
            move || is_failed() || more_here() > 0,
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .child(when(is_failed, move || {
                        placeholder(
                            MediaKind::Image,
                            MediaStatus::Error,
                            move || g.items.with(|v| v.get(at).cloned().unwrap_or_default()),
                            move || entry.with(|e| e.alt.clone()),
                            true,
                            false,
                            move || g.words(),
                            move || g.load(at),
                        )
                    }))
                    .child(when(
                        move || more_here() > 0,
                        move || {
                            view()
                                .absolute()
                                .inset_0()
                                .accessible(false)
                                .items_center()
                                .justify_center()
                                .bg(Hsla::black().opacity(0.6))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_size(px(number::text_lg()))
                                        .line_height(LineHeight::Points(px(number::leading_lg())))
                                        .text_color(Hsla::white())
                                })
                                .child(text(move || format!("+{}", more_here())))
                        },
                    ))
            },
        ))
        .child(thumb_hairline())
        .into_element()
}

/// agentui's `ImageItem` for cards (single / flow) and non-simple thumbnails
/// (pending, deferred, error, or with blurred stand-in placeholder).
fn image_item(
    g: Gallery,
    at: usize,
    thumbnail: bool,
    cols: impl Fn() -> Option<f32> + Copy + 'static,
    more: impl Fn() -> usize + Copy + 'static,
    on_open: impl Fn(ElementRef) + Copy + 'static,
) -> AnyElement {
    let memo = computed(move || g.items.with(|v| v.get(at).cloned().unwrap_or_default()));
    let item = move || memo.get();
    let shown = computed(move || {
        let i = item();
        if let Some(ss) = i.src_set.as_deref() {
            let css_w = if thumbnail {
                g.span(3.0).map(f64::from).unwrap_or_else(|| {
                    if window().width.0 >= 640.0 {
                        112.0
                    } else {
                        96.0
                    }
                })
            } else {
                shape(&i, None).0
            };
            if let Some(picked) =
                pick_src_set(ss, css_w, f64::from(nsh_core::element::pixel_ratio()))
            {
                return Some(picked);
            }
        }
        if thumbnail && i.thumbnail.is_some() {
            i.thumbnail
        } else {
            i.src
        }
    });
    let failed = signal(false);
    let natural = signal(None::<(f64, f64)>);
    let loaded = signal(false);
    // Tried again, and measured again, if it changes.
    let source = stored(shown.get_untracked());
    effect(move || {
        let now = shown.get();
        if source.with(|s| *s != now) {
            source.replace(now);
            failed.set(false);
            natural.set(None);
            loaded.set(false);
        }
    });
    let state = move || {
        let status = memo.with(MediaItem::status);
        if status == MediaStatus::Done && (failed.get() || shown.get().is_none()) {
            MediaStatus::Error
        } else {
            status
        }
    };
    let shape = move || memo.with(|i| shape(i, natural.get()));
    let opens = move || memo.with(MediaItem::opens);
    let opener = element_ref();
    let picture = move || -> AnyElement {
        let st = state();
        if st != MediaStatus::Done {
            return placeholder(
                MediaKind::Image,
                st,
                item,
                move || memo.with(|i| i.alt.clone()),
                thumbnail,
                false,
                move || g.words(),
                move || g.load(at),
            );
        }
        let src = move || shown.get().unwrap_or_default();
        image(move || ImageSrc::from(src()))
            .test_id("gallery-thumbnail-image")
            .label(move || memo.with(|i| i.alt.clone()))
            .absolute()
            .inset_0()
            .size_full()
            .object_fit(ResizeMode::Cover)
            .on_load(move |size: &Size<DevicePixels>| {
                let i = item();
                let (w, h) = (f64::from(size.width.0), f64::from(size.height.0));
                if w > 0.0 && h > 0.0 && !(i.width.is_some() && i.height.is_some()) {
                    natural.set(Some((w, h)));
                }
                if let Some(bridge) = g.decode_bridge.get() {
                    let current = shown.get_untracked();
                    if let Some(url) = current.clone() {
                        let replied = (bridge.0)(url);
                        spawn(async move {
                            let _ = replied.await;
                            if shown.get_untracked() == current {
                                loaded.set(true);
                            }
                        });
                        return;
                    }
                }
                loaded.set(true);
            })
            .on_error(move |_: &str| failed.set(true))
            .into_element()
    };
    // Its thumbnail (unless it is the one shown) over its placeholder,
    // till it is drawn.
    let stand_ins = move || {
        let layer = move |which: fn(&MediaItem, &Option<SharedString>) -> Option<SharedString>,
                          id: &'static str| {
            when(
                move || {
                    state() == MediaStatus::Done
                        && !loaded.get()
                        && memo.with(|i| which(i, &shown.get()).is_some())
                },
                move || {
                    image(move || {
                        ImageSrc::from(memo.with(|i| which(i, &shown.get())).unwrap_or_default())
                    })
                    .test_id(id)
                    .accessible(false)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ResizeMode::Cover)
                    .pointer_events(PointerEvents::None)
                },
            )
        };
        [
            layer(|i, _| i.placeholder.clone(), "gallery-blurred-placeholder"),
            layer(
                |i, shown| i.thumbnail.clone().filter(|t| Some(t) != shown.as_ref()),
                "gallery-thumbnail-placeholder",
            ),
        ]
    };
    // The picture's parts, its children: the stand-ins, then the image (in
    // the button that opens it).
    let content = move || {
        let [placeholder_layer, thumbnail_layer] = stand_ins();
        [
            placeholder_layer.into_element(),
            thumbnail_layer.into_element(),
            when(opens, move || {
                view()
                    .element_ref(&opener)
                    .absolute()
                    .inset_0()
                    .role(AccessibilityRole::Button)
                    .label(move || {
                        let alt = memo.with(|i| i.alt.clone());
                        if more() > 0 {
                            SharedString::from(format!("{alt}, {}", g.words().more(more())))
                        } else {
                            alt
                        }
                    })
                    .focusable(true)
                    .outline_none()
                    .cursor(Cursor::ZoomIn)
                    .focus_visible(|s| {
                        s.inset_ring(px(3.0))
                            .style_with(|s| s.inset_ring_color(color::ring().opacity(0.5)))
                    })
                    .on_press(move || on_open(opener))
                    .child(dynamic(picture))
                    .child(when(
                        move || more() > 0,
                        move || {
                            view()
                                .absolute()
                                .inset_0()
                                .accessible(false)
                                .items_center()
                                .justify_center()
                                .bg(Hsla::black().opacity(0.6))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_size(px(number::text_lg()))
                                        .line_height(LineHeight::Points(px(number::leading_lg())))
                                        .text_color(Hsla::white())
                                })
                                .child(text(move || format!("+{}", more())))
                        },
                    ))
            })
            .otherwise(move || dynamic(picture))
            .into_element(),
        ]
    };
    let busy = move || AccessibilityState {
        busy: state() == MediaStatus::Pending,
        ..AccessibilityState::default()
    };

    if thumbnail {
        return with_id(view(), untracked(|| g.id("card", at)))
            .relative()
            .aspect_ratio(1.0)
            .flex_shrink_0()
            .overflow_hidden()
            .accessibility_state(busy)
            .style_with(move |s| {
                let s = s.rounded(px(number::radius_lg()));
                match g.span(3.0) {
                    Some(w) => s.w(px(w)),
                    None => s.w(relative(0.25)),
                }
            })
            .child(
                with_id(
                    view().group_named("media-gallery-picture"),
                    untracked(|| g.id("frame", at)),
                )
                .absolute()
                .inset_0()
                .style_with(move |s| {
                    if state() == MediaStatus::Done {
                        s.bg(color::muted())
                    } else {
                        s
                    }
                })
                .children(content()),
            )
            .child(hairline(opens))
            .into_element();
    }

    let title = move || {
        let i = item();
        match &i.title {
            Some(t) if given(&Some(t.clone())) => part(&i.title, at, "title", g.render.get())
                .unwrap_or_else(|| text(i.alt.clone()).into_element()),
            _ => text(i.alt).into_element(),
        }
    };
    let described = move || {
        let i = item();
        given(&i.description) || given(&i.end)
    };
    with_id(
        crate::ui::attachment::attachment(),
        untracked(|| g.id("card", at)),
    )
    .style_with(move |s| match cols() {
        Some(c) => match g.span(c) {
            Some(w) => s.w(px(w)),
            None => s.w(relative(c / 12.0)),
        },
        // Alone, as wide as its picture with the card's padding and
        // edge, up to 6 columns.
        None => {
            let s = s.w(px(shape().0 as f32 + 26.0));
            match g.span(6.0) {
                Some(w) => s.max_w(px(w)),
                None => s.max_w(relative(0.5)),
            }
        }
    })
    .child(
        view()
            .flex_row()
            .min_w_0()
            .basis(relative(1.0))
            .justify_center()
            .child(
                with_id(
                    view().group_named("media-gallery-picture"),
                    untracked(|| g.id("frame", at)),
                )
                .relative()
                .max_w(relative(1.0))
                .overflow_hidden()
                .style_with(move |s| {
                    let (w, r) = shape();
                    let s = s
                        .w(px(w as f32))
                        .aspect_ratio(r as f32)
                        .rounded(px(number::radius_lg()));
                    if state() == MediaStatus::Done {
                        s.bg(color::muted())
                    } else {
                        s
                    }
                })
                .children(content())
                .child(hairline(opens)),
            ),
    )
    .child(
        crate::ui::attachment::attachment_content()
            .child(
                crate::ui::attachment::attachment_title().child(
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .child(icon(IconName::Image01, 14.0).accessible(false).me_1())
                        .child(dynamic(title)),
                ),
            )
            .child(when(described, move || {
                crate::ui::attachment::attachment_description().child(
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .tabular_nums()
                        .child(dynamic(move || {
                            let i = item();
                            let mut row: Vec<AnyElement> = Vec::new();
                            for (content, name) in
                                [(&i.description, "description"), (&i.end, "end")]
                            {
                                if !given(content) {
                                    continue;
                                }
                                if !row.is_empty() {
                                    row.push(text(" · ").into_element());
                                }
                                if let Some(e) = part(content, at, name, g.render.get()) {
                                    row.push(e);
                                }
                            }
                            view().flex_row().min_w_0().children(row).into_element()
                        })),
                )
            })),
    )
    .child(when(
        move || state() == MediaStatus::Done && shown.get().is_some(),
        move || {
            crate::ui::attachment::attachment_actions()
                .child(dynamic(move || {
                    let i = item();
                    part(&i.actions, at, "actions", g.render.get())
                        .unwrap_or_else(|| view().hidden().into_element())
                }))
                .children(image_actions(
                    move || {
                        let i = item();
                        i.src.or(shown.get()).unwrap_or_default()
                    },
                    false,
                    move || g.words(),
                ))
        },
    ))
    .into_element()
}

/// agentui's `PlayerItem`: a video or recording in a card with the media
/// viewer's controls (over a video, under a recording), its title, the
/// app's description, its length, actions and transcript.
fn player_item(
    g: Gallery,
    at: usize,
    group: OnePlaying,
    players: Stored<Option<HashMap<usize, (Media, f64)>>>,
    on_progress: impl Fn(usize, f64, f64) + Copy + 'static,
    on_end: impl Fn(usize) + Copy + 'static,
) -> AnyElement {
    let item = computed(move || g.items.with(|v| v.get(at).cloned().unwrap_or_default()));
    let item = move || item.get();
    let kind = untracked(move || item().kind());
    let video = kind == MediaKind::Video;
    let media = Media::new();
    let hint = untracked(move || item().duration);
    players.with(|p| {
        p.get_or_insert_with(HashMap::new)
            .insert(at, (media, hint.unwrap_or(0.0)));
    });
    cleanup(move || {
        players.try_with(|p| {
            if let Some(map) = p {
                map.remove(&at);
            }
        });
    });
    // One plays at a time.
    let me = next_player();
    {
        let group = group.clone();
        effect(move || {
            if media.playing.get() {
                group.started(me, media.playing);
            }
        });
    }
    cleanup(move || group.stopped(me));
    let src = computed(move || item().src.filter(|s| !s.is_empty()));
    // Tried again if it changes.
    let source = stored(src.get_untracked());
    effect(move || {
        let now = src.get();
        if source.with(|s| *s != now) {
            source.replace(now);
            media.failed.set(false);
            media.duration.set(f64::NAN);
            media.playing.set(false);
        }
    });
    let state = move || {
        let status = item().status();
        if status == MediaStatus::Error || (status == MediaStatus::Done && media.failed.get()) {
            MediaStatus::Error
        } else {
            status
        }
    };
    let failed = move || state() == MediaStatus::Error;
    let length = move || {
        let d = media.duration.get();
        clock(if d.is_finite() {
            Some(d)
        } else {
            item().duration
        })
    };
    let labels = move || g.words().playback(kind);
    let title = move || item().title_text();
    if !video {
        // A recording: nsh's player of long audio (agentui's `<audio>`),
        // its length loaded before it plays (`preload="metadata"`).
        media::audio_player_for(
            media,
            move || {
                if item().status() == MediaStatus::Done {
                    src.get()
                } else {
                    None
                }
            },
            true,
            move |current, duration| on_progress(at, current, duration),
            move || on_end(at),
        );
    } else {
        effect(move || {
            let now = media.current.get();
            if media.playing.get_untracked() || now > 0.0 {
                untracked(move || on_progress(at, now, media.duration.get()));
            }
        });
    }
    let ratio = move || {
        let i = item();
        match (i.width, i.height) {
            (Some(w), Some(h)) if w > 0.0 && h > 0.0 => w / h,
            _ => i.aspect_ratio.filter(|r| *r > 0.0).unwrap_or(16.0 / 9.0),
        }
    };
    let words = move || g.words();
    let on_load = move || g.load(at);
    let transcript_open = signal(false);
    let full_screen = signal(false);
    let captions = move || item().captions;

    with_id(
        crate::ui::attachment::attachment(),
        untracked(|| g.id("card", at)),
    )
    .w_full()
    .style_with(move |s| {
        let cols = if video { 9.0 } else { 6.0 };
        match g.span(cols) {
            Some(w) => s.max_w(px(w)),
            None => s.max_w(relative(cols / 12.0)),
        }
    })
    .child(when(
        move || video,
        move || {
            view()
                .test_id("media-video-frame")
                .relative()
                .w_full()
                .basis(relative(1.0))
                .overflow_hidden()
                .style_with(move |s| {
                    let s = s
                        .aspect_ratio(ratio() as f32)
                        .max_h(px(VIDEO_HEIGHT))
                        .rounded(px(number::radius_lg()));
                    if state() == MediaStatus::Done {
                        s.items_center().justify_center().bg(Hsla::black())
                    } else {
                        s
                    }
                })
                .child(dynamic(move || {
                    let st = state();
                    if st != MediaStatus::Done {
                        return with_id(view(), untracked(|| g.id("frame", at)))
                            .absolute()
                            .inset_0()
                            .child(placeholder(
                                MediaKind::Video,
                                st,
                                item,
                                title,
                                false,
                                // Why it failed is under it, as a recording's.
                                true,
                                words,
                                on_load,
                            ))
                            .into_element();
                    }
                    view()
                        .absolute()
                        .inset_0()
                        .child(when(
                            move || !full_screen.get(),
                            move || {
                                media
                                    .element(move || src.get().unwrap_or_default())
                                    .poster(move || item().poster.unwrap_or_default().to_string())
                                    .label(title)
                                    .size_full()
                                    .object_fit(ResizeMode::Contain)
                            },
                        ))
                        // A click on the picture plays or pauses.
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .accessible(false)
                                .on_press(move || media.toggle()),
                        )
                        .child(media::captions_overlay(media, captions, 52.0))
                        .child(media::media_bar_with_extras(
                            media,
                            labels,
                            hint,
                            MediaBarLook {
                                inline: false,
                                inset: 8.0,
                                height: 36.0,
                                test_id: "media-video-bar",
                            },
                            MediaBarExtras {
                                on_full_screen: Some(Rc::new(move || full_screen.set(true))),
                                preview_src: None,
                                captions: Some(Rc::new(captions)),
                            },
                        ))
                        .child(media::video_fullscreen_modal(
                            full_screen,
                            media,
                            Rc::new(move || src.get().unwrap_or_default()),
                            Rc::new(move || item().poster),
                            captions,
                            title,
                            labels,
                            hint,
                            false,
                        ))
                        .into_element()
                }))
        },
    ))
    .child(when(
        move || !video,
        move || crate::ui::attachment::attachment_media().child(icon(IconName::AudioWave01, 16.0)),
    ))
    .child(
        crate::ui::attachment::attachment_content()
            .child(
                crate::ui::attachment::attachment_title().child(
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .child(when(
                            move || video,
                            move || icon(IconName::Video01, 14.0).accessible(false).me_1(),
                        ))
                        .child(text(title).truncate()),
                ),
            )
            .child(when(
                move || failed() || given(&item().description) || length().is_some(),
                move || {
                    crate::ui::attachment::attachment_description().child(dynamic(move || {
                        if failed() {
                            return view()
                                .flex_row()
                                .items_center()
                                .child(icon(IconName::AlertCircle, 14.0).accessible(false).me_1())
                                .child(text(move || words().failed(kind)))
                                .into_element();
                        }
                        let i = item();
                        let description = part(&i.description, at, "description", g.render.get());
                        // Text alone is one text, as agentui's row reads.
                        if let (Some(Content::Text(d)), Some(l)) = (&i.description, length())
                            && !d.is_empty()
                        {
                            return text(format!("{d} · {l}")).into_element();
                        }
                        view()
                            .flex_row()
                            .min_w_0()
                            .items_center()
                            .children(description)
                            .child(when(
                                move || given(&item().description) && length().is_some(),
                                || text(" · "),
                            ))
                            .child(when(
                                move || length().is_some(),
                                move || text(move || length().unwrap_or_default()),
                            ))
                            .into_element()
                    }))
                },
            )),
    )
    .child(when(
        move || given(&item().actions),
        move || {
            crate::ui::attachment::attachment_actions().child(dynamic(move || {
                part(&item().actions, at, "actions", g.render.get())
                    .unwrap_or_else(|| view().hidden().into_element())
            }))
        },
    ))
    .child(when(
        move || !video && matches!(state(), MediaStatus::Pending | MediaStatus::Deferred),
        move || {
            // Where its controls go.
            with_id(view(), untracked(|| g.id("frame", at)))
                .relative()
                .h_9()
                .basis(relative(1.0))
                .overflow_hidden()
                .rounded(px(number::radius_lg()))
                .child(dynamic(move || {
                    placeholder(
                        MediaKind::Audio,
                        state(),
                        item,
                        title,
                        false,
                        false,
                        words,
                        on_load,
                    )
                }))
        },
    ))
    .child(when(
        move || !video && state() == MediaStatus::Done,
        move || {
            view()
                .basis(relative(1.0))
                .role(AccessibilityRole::Group)
                .label(title)
                .child(media::media_bar_with(
                    media,
                    labels,
                    hint,
                    MediaBarLook {
                        inline: true,
                        inset: 0.0,
                        height: 36.0,
                        test_id: "media-bar",
                    },
                ))
        },
    ))
    .child(when(
        move || given(&item().transcript),
        move || {
            view()
                .basis(relative(1.0))
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .hit_slop(touch_slop(true))
                        .relative()
                        .self_start()
                        .expanded(move || Some(transcript_open.get()))
                        .on_press(move || transcript_open.update(|o| *o = !*o))
                        .child(text(move || words().labels.transcript))
                        .child(
                            icon(IconName::ArrowDown01, 14.0)
                                .accessible(false)
                                .style_with(move |s| {
                                    if transcript_open.get() {
                                        s.rotate(deg(180.0))
                                    } else {
                                        s
                                    }
                                }),
                        ),
                )
                .child(
                    nsh_base::collapsible()
                        .open(move || transcript_open.get())
                        .reveal(true)
                        .content(
                            scroll()
                                .mt_1()
                                .max_h_60()
                                .style_with(|s| {
                                    s.text_size(px(number::text_sm()))
                                        .line_height(LineHeight::Points(px(number::leading_sm())))
                                        .text_color(color::muted_foreground())
                                })
                                .child(dynamic(move || {
                                    part(&item().transcript, at, "transcript", g.render.get())
                                        .unwrap_or_else(|| view().hidden().into_element())
                                })),
                        ),
                )
        },
    ))
    .into_element()
}

/// agentui's `Picture`: the image the viewer shows, which says so when it
/// cannot load. Of a known size, as large as it is shown before it loads
/// (`min(width, 100%, 75vh × ratio)`).
fn picture(item: MediaItem, failed_label: SharedString) -> AnyElement {
    let failed = signal(false);
    let loaded = signal(false);
    let known = match (item.width, item.height) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Some((w, h)),
        _ => None,
    };
    let natural = signal(None::<(f64, f64)>);
    let dims = move || known.or_else(|| natural.get());
    let room = signal(0.0f32);
    let alt = item.alt.clone();
    let src = item.src.clone().unwrap_or_default();
    let stand = [
        (item.placeholder.clone(), "gallery-viewer-placeholder"),
        (item.thumbnail.clone(), "gallery-viewer-thumbnail"),
    ];
    view()
        .w_full()
        .flex_row()
        .justify_center()
        .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
        .child(
            when(
                move || failed.get(),
                move || {
                    let alt = alt.clone();
                    let failed_label = failed_label.clone();
                    view()
                        .test_id("gallery-image-failed")
                        .role(AccessibilityRole::Image)
                        .label(move || alt.clone())
                        .w_full()
                        .aspect_ratio(16.0 / 9.0)
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .p_2()
                        .style_with(move |s| {
                            let s = stage(s)
                                .text_size(px(number::text_sm()))
                                .line_height(LineHeight::Points(px(number::leading_sm())))
                                .text_color(color::muted_foreground());
                            s.max_h(px((window().height.0 * 0.75).max(0.0)))
                        })
                        .child(icon(IconName::ImageNotFound01, 24.0).accessible(false))
                        .child(text(failed_label).text_center().accessible(false))
                },
            )
            .otherwise(move || {
                let alt = item.alt.clone();
                let src = src.clone();
                let stand = stand.clone();
                view()
                    .relative()
                    .max_w(relative(1.0))
                    .style_with(move |s| {
                        let vh = window().height.0 * 0.75;
                        match dims() {
                            Some((w, h)) => {
                                let shown = (w as f32).min(room.get()).min(vh * (w / h) as f32);
                                s.w(px(shown)).aspect_ratio((w / h) as f32)
                            }
                            None => s.max_h(px(vh)),
                        }
                    })
                    .children(stand.map(|(layer, id)| {
                        let shown = layer.is_some();
                        when(
                            move || shown && !loaded.get(),
                            move || {
                                image(ImageSrc::from(layer.clone().unwrap_or_default()))
                                    .test_id(id)
                                    .accessible(false)
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .object_fit(ResizeMode::Cover)
                            },
                        )
                    }))
                    .child(
                        image(ImageSrc::from(src))
                            .test_id("gallery-viewer-image")
                            .role(AccessibilityRole::Image)
                            .label(move || alt.clone())
                            .object_fit(ResizeMode::Contain)
                            .style_with(move |s| {
                                if dims().is_some() {
                                    s.size_full()
                                } else {
                                    s.max_w(relative(1.0))
                                }
                            })
                            .on_load(move |size: &Size<DevicePixels>| {
                                let (w, h) = (f64::from(size.width.0), f64::from(size.height.0));
                                if w > 0.0 && h > 0.0 && known.is_none() {
                                    natural.set(Some((w, h)));
                                }
                                loaded.set(true);
                            })
                            .on_error(move |_: &str| failed.set(true)),
                    )
            }),
        )
        .into_element()
}

/// agentui's `MediaGallery`: media in a message, images, videos and
/// recordings, in their order.
#[component(methods = MediaGalleryMethods)]
pub fn MediaGallery(props: MediaGalleryProps, cx: Scope<MediaGalleryEvent>) -> impl IntoElement {
    let width = signal(0.0f32);
    let image_decodes = stored(Vec::<(f64, crate::answer::Reply<()>)>::new());
    let next_decode = stored(0.0f64);
    let decode_bridge = stored(if props.answers_by_methods.get_untracked() {
        Some(ImageDecodeBridge(std::rc::Rc::new(move |src| {
            let (reply, replied) = crate::answer::reply::<()>();
            let id = next_decode.get() + 1.0;
            next_decode.replace(id);
            let mut pending = image_decodes.replace(Vec::new());
            if pending.len() >= 32 {
                let (_, stale) = pending.remove(0);
                stale.ok(());
            }
            pending.push((id, reply));
            image_decodes.replace(pending);
            cx.emit(MediaGalleryEvent::ImageDecode { id, src });
            replied
        })))
    } else {
        None
    });
    let g = Gallery {
        items: props.items,
        labels: props.labels,
        more_template: props.more_template,
        position_template: props.position_template,
        failed_kinds: props.failed_kinds,
        load_kinds: props.load_kinds,
        width,
        render: props.render_part,
        test_id: props.test_id,
        column: props.column,
        decode_bridge,
        cx,
    };
    // One plays at a time: the conversation's, else the gallery's own (created lazily when a player mounts).
    let shared_group = use_context::<PlayingContext>().map(|c| c.0);
    let own_group: Stored<Option<OnePlaying>> = stored(shared_group);
    let players: Stored<Option<HashMap<usize, (Media, f64)>>> = stored(None);
    cx.methods(MediaGalleryMethods {
        players,
        image_decodes,
    });

    // Single pass over `props.items` for thumbnails mode, overflow badge, and rows.
    #[derive(Clone, PartialEq)]
    struct Plan {
        thumbnails: bool,
        rows: Vec<Row>,
        overflow: Option<(usize, usize)>,
    }
    let plan = computed(move || {
        let layout = props.layout.get();
        let max = props.max.get().max(1.0) as usize;
        props.items.with(|v| {
            let mut image_count = 0usize;
            for item in v {
                if item.is_image() {
                    image_count += 1;
                }
            }
            let thumbnails = image_count > 1 && layout == MediaGalleryLayout::Grid;
            let shown = if thumbnails { max } else { image_count };
            let rows = rows_of(v, shown);
            let rest = image_count.saturating_sub(shown);
            let overflow = if rest > 0 {
                let mut seen = 0usize;
                let mut last_at = None;
                for (at, item) in v.iter().enumerate() {
                    if item.is_image() {
                        seen += 1;
                        if seen == shown {
                            last_at = Some(at);
                            break;
                        }
                    }
                }
                last_at.map(|at| (at, rest))
            } else {
                None
            };
            Plan {
                thumbnails,
                rows,
                overflow,
            }
        })
    });
    // Separate memos so adding thumbnails within `max` keeps `overflow == None`
    // and `all_thumbs == true` without invalidating existing thumbnails.
    let overflow = computed(move || plan.with(|p| p.overflow));
    let all_thumbs = computed(move || {
        plan.with(|p| p.thumbnails && p.rows.len() == 1 && matches!(p.rows[0], Row::Images(_)))
    });
    let thumb_w = computed(move || match g.span(3.0) {
        Some(w) => Length::from(px(w)),
        None => Length::Definite(relative(0.25)),
    });

    let index = signal(None::<usize>);
    let opened = signal(false);
    let opener = stored(None::<ElementRef>);

    let open = move |at: usize, button: ElementRef| {
        if props.has_open.get_untracked() {
            let i = props.items.with_untracked(|v| {
                v.iter()
                    .enumerate()
                    .filter(|(_, item)| item.is_image())
                    .position(|(idx, _)| idx == at)
                    .unwrap_or(0)
            });
            cx.emit(MediaGalleryEvent::Open(i as f64));
            return;
        }
        opener.replace(Some(button));
        let pos = props.items.with_untracked(|v| {
            v.iter()
                .enumerate()
                .filter(|(_, item)| item.is_image() && item.opens())
                .position(|(idx, _)| idx == at)
        });
        index.set(pos);
    };
    let thumb_view = move |entry: ReadSignal<ThumbEntry>, _| {
        if entry.with_untracked(|e| e.simple) {
            thumbnail_item_fast(g, entry, thumb_w, overflow, open)
        } else {
            let at = entry.with_untracked(|e| e.at);
            image_item(
                g,
                at,
                true,
                || None,
                move || {
                    overflow
                        .get()
                        .and_then(|(last, rest)| (last == at).then_some(rest))
                        .unwrap_or(0)
                },
                move |button| open(at, button),
            )
        }
    };
    let row = move |row: ReadSignal<Row>, _: ReadSignal<usize>| -> AnyElement {
        match row.get_untracked() {
            Row::Player(at) => {
                let group = own_group.with(|g| g.get_or_insert_with(OnePlaying::default).clone());
                player_item(
                    g,
                    at,
                    group,
                    players,
                    move |at, current, duration| {
                        cx.emit(MediaGalleryEvent::TimeUpdate {
                            index: at as f64,
                            current_time: current,
                            duration,
                        })
                    },
                    move |at| cx.emit(MediaGalleryEvent::Ended(at as f64)),
                )
            }
            Row::Images(_) => {
                let is_thumb = plan.with_untracked(|p| p.thumbnails);
                if is_thumb {
                    view()
                        .flex_row()
                        .min_w_0()
                        .flex_wrap()
                        .items_start()
                        .gap_4()
                        .child(each(
                            move || {
                                row.with(|r| match r {
                                    Row::Images(list) => props.items.with(|v| {
                                        list.iter()
                                            .filter_map(|&at| {
                                                v.get(at)
                                                    .map(|item| ThumbEntry::from_item(item, at))
                                            })
                                            .collect::<Vec<_>>()
                                    }),
                                    Row::Player(_) => Vec::new(),
                                })
                            },
                            move |entry: &ThumbEntry| entry.key.clone(),
                            thumb_view,
                        ))
                        .into_element()
                } else {
                    view()
                        .flex_row()
                        .min_w_0()
                        .flex_wrap()
                        .items_start()
                        .gap_4()
                        .child(each(
                            move || match row.get() {
                                Row::Images(list) => list,
                                Row::Player(_) => Vec::new(),
                            },
                            move |at: &usize| {
                                props.items.with(|v| {
                                    let idx = (*at).min(v.len().saturating_sub(1));
                                    v.get(idx)
                                        .map(|item| ItemKey::of(item, *at, false))
                                        .unwrap_or(ItemKey::At(*at, None, false))
                                })
                            },
                            move |at: ReadSignal<usize>, _| {
                                let at = at.get_untracked();
                                let count = move || match row.get() {
                                    Row::Images(list) => list.len(),
                                    Row::Player(_) => 1,
                                };
                                image_item(
                                    g,
                                    at,
                                    false,
                                    move || {
                                        if count() == 1 {
                                            None
                                        } else if count() == 2 {
                                            Some(6.0)
                                        } else {
                                            Some(4.0)
                                        }
                                    },
                                    || 0,
                                    move |button| open(at, button),
                                )
                            },
                        ))
                        .into_element()
                }
            }
        }
    };

    with_id(view(), untracked(|| props.test_id.get()))
        .flex_col()
        .min_w_0()
        .gap_3()
        .on_layout(move |b: &Bounds<Points>| {
            if (b.size.width.0 - width.get_untracked()).abs() > 0.01 {
                width.set(b.size.width.0);
            }
        })
        .child(
            when(all_thumbs, move || {
                view()
                    .flex_row()
                    .min_w_0()
                    .flex_wrap()
                    .items_start()
                    .gap_4()
                    .child(each(
                        move || {
                            let max = props.max.get().max(1.0) as usize;
                            props.items.with(|v| {
                                v.iter()
                                    .enumerate()
                                    .take(max)
                                    .map(|(at, item)| ThumbEntry::from_item(item, at))
                                    .collect::<Vec<_>>()
                            })
                        },
                        move |entry: &ThumbEntry| entry.key.clone(),
                        thumb_view,
                    ))
            })
            .otherwise(move || {
                each(
                    move || plan.with(|p| p.rows.clone()),
                    move |r: &Row| match r {
                        Row::Player(at) => RowKey::Player(props.items.with(|v| {
                            v.get(*at)
                                .map(|item| ItemKey::of(item, *at, false))
                                .unwrap_or(ItemKey::At(*at, None, false))
                        })),
                        Row::Images(list) => {
                            RowKey::Images(list[0], plan.with_untracked(|p| p.thumbnails))
                        }
                    },
                    row,
                )
            }),
        )
        // The viewer is made when first opened (agentui's closed Dialog
        // renders nothing), then kept for its closing motion.
        .child(when(
            move || opened.get() || index.get().is_some(),
            move || {
                opened.set(true);
                let viewed = computed(move || {
                    props.items.with(|v| {
                        v.iter()
                            .enumerate()
                            .filter(|(_, i)| i.is_image() && i.opens())
                            .map(|(at, _)| at)
                            .collect::<Vec<_>>()
                    })
                });
                let current = computed(move || {
                    index
                        .get()
                        .and_then(|i| viewed.with(|v| v.get(i).copied()))
                        .and_then(|at| props.items.with(|v| v.get(at).cloned()))
                });
                let go = move |step: isize| {
                    let n = viewed.with(Vec::len) as isize;
                    if n > 0 {
                        index.update(|at| {
                            if let Some(i) = at {
                                *i = ((*i as isize + step + n) % n) as usize;
                            }
                        });
                    }
                };
                let viewer = element_ref();
                dialog()
                    .open(move || Some(current.get().is_some()))
                    .size(DialogSize::Default)
                    .close_label(move || g.words().labels.close)
                    .class(Some(SharedString::from("gap-3 sm:max-w-5xl")))
                    .on_open(move || viewer.focus())
                    .on_open_change(move |open: &bool| {
                        if !*open {
                            index.set(None);
                            // Back to the image it was opened from.
                            if let Some(button) = opener.get() {
                                button.focus();
                            }
                        }
                    })
                    .child(dynamic(move || {
                        let Some(item) = current.get() else {
                            return view().hidden().into_element();
                        };
                        let Some(src) = item.src.clone() else {
                            return view().hidden().into_element();
                        };
                        // The arrows go through them (the other way round
                        // right to left).
                        untracked(move || {
                            if viewed.with(Vec::len) > 1 {
                                let keys = KeyOptions::default();
                                on_key_with("left", keys, move |_| {
                                    go(if nsh_core::element::layout_rtl() {
                                        1
                                    } else {
                                        -1
                                    })
                                });
                                on_key_with("right", keys, move |_| {
                                    go(if nsh_core::element::layout_rtl() {
                                        -1
                                    } else {
                                        1
                                    })
                                });
                            }
                        });
                        let title = if item.alt.is_empty() {
                            g.words_untracked().labels.image
                        } else {
                            item.alt.clone()
                        };
                        let failed = g.words_untracked().failed(MediaKind::Image);
                        let src_for =
                            computed(move || current.get().and_then(|i| i.src).unwrap_or_default());
                        view()
                            .element_ref(&viewer)
                            .focusable(true)
                            .outline_none()
                            .flex_col()
                            .gap_3()
                            .min_w_0()
                            .child(
                                // Its actions beside the close button, as tall
                                // and as high; the row as high as it.
                                view()
                                    .flex_row()
                                    .mt(px(-8.0))
                                    .h_8()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1()
                                    .pe_8()
                                    .child(
                                        dialog_title()
                                            .text(Some(title))
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .font_weight(FontWeight::NORMAL)
                                            .style_with(|s| {
                                                s.text_size(px(number::text_sm()))
                                                    .line_height(LineHeight::Points(px(
                                                        number::leading_sm(),
                                                    )))
                                                    .text_color(color::muted_foreground())
                                            }),
                                    )
                                    .children(image_actions(
                                        move || src_for.get(),
                                        true,
                                        move || g.words(),
                                    )),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .min_h_0()
                                    .items_center()
                                    .justify_center()
                                    .overflow_hidden()
                                    .rounded(px(number::radius_md()))
                                    .bg(color::muted())
                                    .child(picture(item, failed)),
                            )
                            .child(when(
                                move || viewed.with(Vec::len) > 1,
                                move || {
                                    let step =
                                        move |label: fn(&Words) -> SharedString,
                                              name: IconName,
                                              by: isize| {
                                            button()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::IconSm)
                                                .hit_slop(touch_slop(false))
                                                .relative()
                                                .accessibility_label(move || {
                                                    Some(label(&g.words()))
                                                })
                                                .on_press(move || go(by))
                                                .child(icon(name, 16.0).style_with(|s| {
                                                    if nsh_core::element::layout_rtl() {
                                                        s.rotate(deg(180.0))
                                                    } else {
                                                        s
                                                    }
                                                }))
                                        };
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(step(
                                            |w| w.labels.previous.clone(),
                                            IconName::ArrowLeft01,
                                            -1,
                                        ))
                                        .child(
                                            text(move || {
                                                g.words().position(
                                                    index.get().unwrap_or(0) + 1,
                                                    viewed.with(Vec::len),
                                                )
                                            })
                                            .accessibility_live_region(|| LiveRegion::Polite)
                                            .tabular_nums()
                                            .style_with(|s| {
                                                s.text_color(color::muted_foreground())
                                            }),
                                        )
                                        .child(step(
                                            |w| w.labels.next.clone(),
                                            IconName::ArrowRight01,
                                            1,
                                        ))
                                },
                            ))
                            .into_element()
                    }))
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(w: Option<f64>, h: Option<f64>) -> MediaItem {
        MediaItem {
            src: Some("a.png".into()),
            alt: "A".into(),
            width: w,
            height: h,
            ..MediaItem::default()
        }
    }

    #[test]
    fn shapes() {
        // Wide: no taller than 240, no wider than it is.
        let (w, r) = shape(&image(Some(1600.0), Some(900.0)), None);
        assert!((w - 240.0 * 16.0 / 9.0).abs() < 1e-9 && (r - 16.0 / 9.0).abs() < 1e-9);
        assert_eq!(shape(&image(Some(64.0), Some(36.0)), None).0, 64.0);
        // Taller than wide: as tall as 320.
        let (w, _) = shape(&image(Some(1024.0), Some(1536.0)), None);
        assert!((w - 320.0 * 1024.0 / 1536.0).abs() < 1e-9);
        // Unknown: square at 240; then its natural size.
        assert_eq!(shape(&image(None, None), None), (240.0, 1.0));
        assert_eq!(shape(&image(None, None), Some((160.0, 90.0))).0, 160.0);
        let shaped = MediaItem {
            aspect_ratio: Some(1.0),
            ..MediaItem::default()
        };
        assert_eq!(shape(&shaped, None), (240.0, 1.0));
    }

    #[test]
    fn spans_and_clocks() {
        assert_eq!(span(752.0, 6.0), 368.0);
        assert_eq!(span(752.0, 9.0), 560.0);
        assert_eq!(span(752.0, 3.0), 176.0);
        assert_eq!(clock(Some(3725.0)).as_deref(), Some("1:02:05"));
        assert_eq!(clock(Some(65.0)).as_deref(), Some("1:05"));
        assert_eq!(clock(Some(f64::INFINITY)), None);
        assert_eq!(clock(None), None);
    }

    #[test]
    fn statuses_and_rows() {
        let pending = MediaItem::default();
        assert_eq!(pending.status(), MediaStatus::Pending);
        assert!(!pending.opens());
        assert_eq!(image(None, None).status(), MediaStatus::Done);
        let audio = MediaItem {
            kind: Some(MediaKind::Audio),
            ..MediaItem::default()
        };
        let items = vec![
            image(None, None),
            image(None, None),
            audio.clone(),
            image(None, None),
        ];
        assert_eq!(
            rows_of(&items, 6),
            vec![
                Row::Images(vec![0, 1]),
                Row::Player(2),
                Row::Images(vec![3])
            ]
        );
        // Past `max`, images are left out; players stay.
        assert_eq!(
            rows_of(&items, 1),
            vec![Row::Images(vec![0]), Row::Player(2)]
        );
        assert_eq!(key_of(&items[0], 0), "0:a.png");
    }

    #[test]
    fn words() {
        let w = Words {
            labels: MediaGalleryLabels::default(),
            more: None,
            position: Some("Picture \u{1} from \u{2}".into()),
            failed: Some(vec![
                "No image".into(),
                "No video".into(),
                "No sound".into(),
            ]),
            load: None,
        };
        assert_eq!(w.more(3), "3 more");
        assert_eq!(w.position(2, 9), "Picture 2 from 9");
        assert_eq!(w.failed(MediaKind::Audio), "No sound");
        assert_eq!(w.load(MediaKind::Audio), "Load recording");
        assert_eq!(w.labels.open_image, "Open in new tab");
    }

    #[test]
    fn src_set_picks_smallest_candidate_meeting_target_width_or_density() {
        let ss = "thumb.jpg 320w, medium.jpg 800w, full.jpg 2400w";
        assert_eq!(pick_src_set(ss, 112.0, 2.0).as_deref(), Some("thumb.jpg"));
        assert_eq!(pick_src_set(ss, 342.0, 2.0).as_deref(), Some("medium.jpg"));
        assert_eq!(pick_src_set(ss, 600.0, 2.0).as_deref(), Some("full.jpg"));
        assert_eq!(pick_src_set(ss, 2000.0, 2.0).as_deref(), Some("full.jpg"));

        let dx = "low.png 1x, high.png 2x, ultra.png 3x";
        assert_eq!(pick_src_set(dx, 100.0, 1.0).as_deref(), Some("low.png"));
        assert_eq!(pick_src_set(dx, 100.0, 2.0).as_deref(), Some("high.png"));

        let data_ss = "data:image/png;base64,AAA 200w, data:image/png;base64,BBB 800w";
        assert_eq!(
            pick_src_set(data_ss, 100.0, 1.0).as_deref(),
            Some("data:image/png;base64,AAA")
        );
        assert_eq!(
            pick_src_set(data_ss, 300.0, 2.0).as_deref(),
            Some("data:image/png;base64,BBB")
        );
    }
}

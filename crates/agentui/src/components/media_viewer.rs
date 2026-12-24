//! MediaViewer: agentui's `src/components/media-viewer.tsx`, written by hand
//!: an image, a video
//! or a recording in a viewer's frame, by its `kind`. The playback is
//! `crate::viewers::media` (part 1); this module is agentui's `ImageView`
//! (fitted or zoomed, its versions, compared with the original, copied,
//! back and forth among the app's images, pinched and swiped) and
//! `MediaViewer` itself, which puts each view's parts in its `ViewerFrame`.
//! agentui scrolls a zoomed image both ways in one `overflow-auto` div;
//! nsh's scroll views scroll one way, so a vertical scroll holds a
//! horizontal one. Marking (`onMark`, `marks`, `highlight`) is agentui's
//! ImageEditor inside the viewer and waits on that port.
// tsx2rs-override: src/components/media-viewer.tsx#MediaViewer
// source-sha256: de783aedf2ba57a696d2a446e9460e4e49a54cdeb53a940b3bb1ca8fbc39136a
// source-rev: 00d0a93

use std::collections::HashMap;

use nsh_core::{
    Checked, LineHeight, TouchEvent, TouchPhase, WheelDelta,
    element::StyleRefinement,
    element::{ImageSrc, ResizeMode},
    prelude::*,
};

use super::{
    copy_button::{CopyBridge, CopyButtonLabels, copy_button},
    image_comparison::{ComparedImage, ImageComparisonLabels, image_comparison},
    image_editor::{
        ImageEditorEvent, ImageEditorLabels, ImageMark, ImageSize, ImageSizeBridge, image_editor,
    },
    viewer::{
        Position, ViewerFrameTitlebar, ViewerLabels, ViewerPathSegment, viewer_frame, viewer_tool,
        viewer_zoom,
    },
};
use crate::scroll::scroll;
use crate::{
    func::Func,
    node::{Node, Nodes},
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        dropdown_menu::{
            DropdownMenuAlign, dropdown_menu, dropdown_menu_radio_group, dropdown_menu_radio_item,
        },
        icon::{IconName, glyph_stroked},
    },
    viewers::media::{self, Media, PlaybackLabels, TranscriptCue},
};

/// agentui's `position` label: where it is of its length.
pub type SayPosition = dyn Fn(&str, &str) -> SharedString;

/// What a media viewer shows (agentui's `MediaKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MediaKind {
    /// An image.
    #[default]
    Image,
    /// A video.
    Video,
    /// A recording.
    Audio,
}

/// An earlier version of an image (agentui's `MediaViewerImageVersion`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MediaViewerImageVersion {
    /// Its `src`.
    pub src: SharedString,
    /// Its `alt`: what it shows.
    pub alt: SharedString,
    /// Its name in the strip; by default "Original", then "Version 1"…
    pub label: Option<SharedString>,
    /// When it was, e.g. "12:01".
    pub when: Option<SharedString>,
    /// A smaller copy for its thumbnail.
    pub thumbnail: Option<SharedString>,
    /// Marks to show on it while not marking, e.g. those sent from it.
    #[prop(skip_none)]
    pub marks: Option<Vec<ImageMark>>,
    /// A mask of what changed in it, as the image's `highlight`.
    #[prop(skip_none)]
    pub highlight: Option<SharedString>,
}

/// agentui's `MediaViewerLabels` (its own words; the frame's are
/// [`ViewerLabels`], `frame_labels`). The functions keep agentui's defaults
/// from TSX, whose face says them as text.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MediaViewerLabels {
    /// Its `play`.
    #[prop(default = MediaViewerLabels::default().play)]
    pub play: SharedString,
    /// Its `pause`.
    #[prop(default = MediaViewerLabels::default().pause)]
    pub pause: SharedString,
    /// Its `mute`.
    #[prop(default = MediaViewerLabels::default().mute)]
    pub mute: SharedString,
    /// Its `unmute`.
    #[prop(default = MediaViewerLabels::default().unmute)]
    pub unmute: SharedString,
    /// Its `fullScreen`.
    #[prop(default = MediaViewerLabels::default().full_screen)]
    pub full_screen: SharedString,
    /// Its `seek`: the seek bar's name.
    #[prop(default = MediaViewerLabels::default().seek)]
    pub seek: SharedString,
    /// Its `position`: "0:12 of 0:48".
    #[prop(default = MediaViewerLabels::default().position)]
    pub position: Func<SayPosition>,
    /// Its `speed`: "Speed 1×".
    #[prop(default = MediaViewerLabels::default().speed)]
    pub speed: Func<dyn Fn(f64) -> SharedString>,
    /// Its `loop`.
    #[prop(default = MediaViewerLabels::default().r#loop)]
    pub r#loop: SharedString,
    /// Its `copyTranscript`.
    #[prop(default = MediaViewerLabels::default().copy_transcript)]
    pub copy_transcript: SharedString,
    /// Its `copied`.
    #[prop(default = MediaViewerLabels::default().copied)]
    pub copied: SharedString,
    /// Its `copyFailed`.
    #[prop(default = MediaViewerLabels::default().copy_failed)]
    pub copy_failed: SharedString,
    /// Its `transcript`.
    #[prop(default = MediaViewerLabels::default().transcript)]
    pub transcript: SharedString,
    /// Its `failed`: what is said when it cannot be shown or played.
    #[prop(default = MediaViewerLabels::default().failed)]
    pub failed: Func<dyn Fn(MediaKind) -> SharedString>,
    /// Its `compare`.
    #[prop(default = MediaViewerLabels::default().compare)]
    pub compare: SharedString,
    /// Its `versions`.
    #[prop(default = MediaViewerLabels::default().versions)]
    pub versions: SharedString,
    /// Its `original`.
    #[prop(default = MediaViewerLabels::default().original)]
    pub original: SharedString,
    /// Its `version`: "Version 2".
    #[prop(default = MediaViewerLabels::default().version)]
    pub version: Func<dyn Fn(usize) -> SharedString>,
    /// Its `previousImage`.
    #[prop(default = MediaViewerLabels::default().previous_image)]
    pub previous_image: SharedString,
    /// Its `nextImage`.
    #[prop(default = MediaViewerLabels::default().next_image)]
    pub next_image: SharedString,
    /// Its `copyImage`.
    #[prop(default = MediaViewerLabels::default().copy_image)]
    pub copy_image: SharedString,
    /// Its `before`: "Before 12:01".
    #[prop(default = MediaViewerLabels::default().before)]
    pub before: Func<dyn Fn(&str) -> SharedString>,
    /// Its `after`: "After 12:04".
    #[prop(default = MediaViewerLabels::default().after)]
    pub after: Func<dyn Fn(&str) -> SharedString>,
    /// Its `comparison`: the comparison's words.
    #[prop(default)]
    pub comparison: ImageComparisonLabels,
    /// Its `editor`: the image editor's words, marking.
    #[prop(default)]
    pub editor: ImageEditorLabels,
}

impl Default for MediaViewerLabels {
    fn default() -> Self {
        use std::rc::Rc;
        Self {
            play: "Play".into(),
            pause: "Pause".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            full_screen: "Full screen".into(),
            seek: "Seek".into(),
            position: Func(Rc::new(|c: &str, d: &str| format!("{c} of {d}").into())),
            speed: Func(Rc::new(|r: f64| {
                format!("Speed {}×", media::number_text(r)).into()
            })),
            r#loop: "Loop".into(),
            copy_transcript: "Copy transcript".into(),
            copied: "Copied".into(),
            copy_failed: "Could not copy".into(),
            transcript: "Transcript".into(),
            failed: Func(Rc::new(|k: MediaKind| {
                match k {
                    MediaKind::Image => "This image cannot be shown",
                    MediaKind::Video => "This video cannot be played",
                    MediaKind::Audio => "This recording cannot be played",
                }
                .into()
            })),
            compare: "Compare with the original".into(),
            versions: "Versions".into(),
            original: "Original".into(),
            version: Func(Rc::new(|v: usize| format!("Version {v}").into())),
            previous_image: "Previous image".into(),
            next_image: "Next image".into(),
            copy_image: "Copy image".into(),
            before: Func(Rc::new(|w: &str| format!("Before {w}").into())),
            after: Func(Rc::new(|w: &str| format!("After {w}").into())),
            comparison: ImageComparisonLabels::default(),
            editor: ImageEditorLabels::default(),
        }
    }
}

impl MediaViewerLabels {
    fn localized(props: &MediaViewerProps) -> Memo<Self> {
        let labels = props.labels;
        let updates = crate::func::LabelUpdates::new();
        let functions = props.format_labels;
        computed(move || {
            let mut words = labels.get();
            if let Some(formats) = functions.get() {
                if let Some(format) = formats.formatter(updates, "position") {
                    let default = words.position;
                    words.position = Func(std::rc::Rc::new(move |current: &str, total: &str| {
                        format(current.into(), total.into(), default(current, total))
                    }));
                }
                if let Some(format) = formats.formatter(updates, "speed") {
                    let default = words.speed;
                    words.speed = Func(std::rc::Rc::new(move |rate: f64| {
                        format(rate.to_string(), String::new(), default(rate))
                    }));
                }
                for (name, field) in [("before", &mut words.before), ("after", &mut words.after)] {
                    if let Some(format) = formats.formatter(updates, name) {
                        let default = field.clone();
                        *field = Func(std::rc::Rc::new(move |when: &str| {
                            format(when.into(), String::new(), default(when))
                        }));
                    }
                }
            }
            words
        })
    }

    /// The playback's words, `failed` said for `kind`.
    fn playback(&self, kind: MediaKind, failed: Option<SharedString>) -> PlaybackLabels {
        let position = self.position.clone();
        let speed = self.speed.clone();
        PlaybackLabels {
            play: self.play.clone(),
            pause: self.pause.clone(),
            mute: self.mute.clone(),
            unmute: self.unmute.clone(),
            full_screen: self.full_screen.clone(),
            seek: self.seek.clone(),
            position: std::rc::Rc::new(move |c, d| position(c, d)),
            speed: std::rc::Rc::new(move |r| (*speed)(r)),
            r#loop: self.r#loop.clone(),
            copy_transcript: self.copy_transcript.clone(),
            copied: self.copied.clone(),
            copy_failed: self.copy_failed.clone(),
            transcript: self.transcript.clone(),
            failed: failed.unwrap_or_else(|| (self.failed)(kind)),
        }
    }
}

/// The props of [`MediaViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaViewerProps {
    /// Playback and comparison formatters provided by the adapter.
    pub format_labels: Prop<Option<crate::func::FormatLabels>>,
    /// agentui's `kind`.
    #[prop(default)]
    pub kind: Prop<MediaKind>,
    /// agentui's `src`.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// An image's `alt`.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// An image's `width` in pixels, if known before it loads.
    pub width: Prop<Option<f64>>,
    /// An image's `height`.
    pub height: Prop<Option<f64>>,
    /// An image's `placeholder`: its stand-in till it has loaded.
    pub placeholder: Prop<Option<SharedString>>,
    /// An image's `versions`, oldest first, the first the original.
    #[prop(default)]
    pub versions: Prop<Vec<MediaViewerImageVersion>>,
    /// This version's `label`.
    pub label: Prop<Option<SharedString>>,
    /// When this version was (`when`).
    pub when: Prop<Option<SharedString>>,
    /// This version's `thumbnail`.
    pub thumbnail: Prop<Option<SharedString>>,
    /// The version shown (`version`), from 0; by default the latest.
    pub version: Prop<Option<f64>>,
    /// Comparing the version shown with the original (`comparing`): the app's.
    pub comparing: Prop<Option<bool>>,
    /// Whether it has transparent parts (`transparent`): a checkerboard unless `false`.
    pub transparent: Prop<Option<bool>>,
    /// A video's `poster`.
    pub poster: Prop<Option<SharedString>>,
    /// A video's WebVTT `captions` tracks.
    #[prop(default)]
    pub captions: Prop<Vec<media::MediaCaptions>>,
    /// Its length in seconds, if known before it loads (MediaBar's `duration`;
    /// port-only on the viewer).
    pub duration: Prop<Option<f64>>,
    /// A recording's `title` over its waveform; by default its `name`.
    pub title: Prop<Option<SharedString>>,
    /// A recording's `description`.
    pub description: Prop<Option<SharedString>>,
    /// A recording's `peaks`, each from 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// A recording's `transcript`.
    #[prop(default)]
    pub transcript: Prop<Vec<TranscriptCue>>,
    /// Whether the app copies the transcript (`onCopyTranscript`; the TSX face sets it).
    #[prop(default)]
    pub has_copy_transcript: Prop<bool>,
    /// The app's facts after the viewer's (`details`).
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// agentui's `labels`: the media words.
    #[prop(default)]
    pub labels: Prop<MediaViewerLabels>,
    /// agentui's `labels`: the frame's words.
    #[prop(default)]
    pub frame_labels: Prop<ViewerLabels>,
    /// `labels.failed(kind)` as text (port-only: TSX gives no function label).
    pub failed_label: Prop<Option<SharedString>>,
    /// The frame's `name`.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The frame's `path`.
    #[prop(default)]
    pub path: Prop<Vec<ViewerPathSegment>>,
    /// The frame's `position` among the app's.
    pub position: Prop<Option<Position>>,
    /// The frame's `download` (a URL).
    pub download: Prop<Option<SharedString>>,
    /// Whether the app listens to `onBack`.
    #[prop(default)]
    pub has_back: Prop<bool>,
    /// Whether the app listens to `onForward`.
    #[prop(default)]
    pub has_forward: Prop<bool>,
    /// Whether the app listens to `onPrevious`.
    #[prop(default)]
    pub has_previous: Prop<bool>,
    /// Whether the app listens to `onNext`.
    #[prop(default)]
    pub has_next: Prop<bool>,
    /// Whether the app listens to `onAddToChat`.
    #[prop(default)]
    pub has_add_to_chat: Prop<bool>,
    /// Whether the app listens to `onDownload`.
    #[prop(default)]
    pub has_download: Prop<bool>,
    /// The frame's `toolbar` (default `true`).
    #[prop(default = true)]
    pub toolbar: Prop<bool>,
    /// The frame's `menu`.
    pub menu: Prop<Option<Slot>>,
    /// The frame's `actions`.
    pub actions: Prop<Option<Slot>>,
    /// The frame's `start`.
    pub start: Prop<Option<Slot>>,
    /// The frame's `icon`; by default the kind's.
    pub icon: Prop<Option<Slot>>,
    /// The frame's `tools`, in place of the viewer's.
    pub tools: Prop<Option<Slot>>,
    /// The frame's `lead`, in place of the viewer's.
    pub lead: Prop<Option<Slot>>,
    /// The frame's `footer`, in place of the viewer's.
    pub footer: Prop<Option<Slot>>,
    /// Whether the app takes marks of the version shown (agentui's `onMark`
    /// given; the `Mark` event; the TSX face sets it).
    #[prop(default)]
    pub has_mark: Prop<bool>,
    /// Port-only: the app answers a `Mark` by the methods (`mark_done`,
    /// `mark_failed`), not its reply (a TSX handler; the face sets it).
    #[prop(default)]
    pub answers_by_methods: Prop<bool>,
    /// The mark button's icon, the app's (the editor's `markIcon`).
    pub mark_icon: Prop<Option<Slot>>,
    /// This version's marks to show while not marking.
    pub marks: Prop<Option<Vec<ImageMark>>>,
    /// A mask of what changed in this version (the editor's `highlight`).
    pub highlight: Prop<Option<SharedString>>,
}

/// The events of a [`MediaViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaViewerEvent {
    /// Another version is shown (`onVersionChange`).
    #[args(version)]
    VersionChange(f64),
    /// Comparing began or ended (`onComparingChange`).
    #[args(comparing)]
    ComparingChange(bool),
    /// The reader sends marks of the version shown (`onMark`): answer the
    /// `reply` once done (crate::answer); a failure's message shows.
    Mark {
        /// The marks, in the version's pixels.
        marks: Vec<ImageMark>,
        /// The version's size.
        size: ImageSize,
        /// Which version, from 0, the original.
        version: f64,
        /// The answer the editor awaits.
        reply: crate::answer::Reply<()>,
    },
    /// The app copies the transcript (`onCopyTranscript`): answer its
    /// `reply` (crate::answer) once copied; a failure, or an answer never
    /// given by a handler that threw (TSX: the face calls `copy_failed`),
    /// leaves it unsaid.
    CopyTranscript {
        /// The transcript's lines.
        text: SharedString,
        /// The answer the viewer awaits.
        reply: crate::answer::Reply<()>,
    },
    /// The medium loaded, its length known (`mediaProps.onLoadedMetadata`).
    #[args(duration)]
    MediaLoad(f64),
    /// The frame's `onBack`.
    Back,
    /// The frame's `onForward`.
    Forward,
    /// The frame's `onSelectSegment`.
    #[args(index)]
    SelectSegment(f64),
    /// The frame's `onAddToChat`.
    AddToChat,
    /// The frame's `onDownload`.
    Download,
    /// Port-only (TSX face): the user pressed Copy image; answer via
    /// `copy_image_result`.
    #[args(id, src)]
    CopyImage(f64, SharedString),
    /// Port-only (TSX face): ask JS `Image.getSize` for a remote image's
    /// dimensions; answer via `image_size_result` or `image_size_failed`.
    #[args(id, src)]
    ImageSize(f64, SharedString),
    /// The app's image before (`onPrevious`).
    Previous,
    /// The app's image after (`onNext`).
    Next,
}

/// The reply to a [`MediaViewerEvent::ImageSize`] request: the width and height.
type SizeReply = crate::answer::Reply<(f64, f64)>;

/// A [`MediaViewer`]'s methods: its medium's (agentui's `mediaProps.ref`).
pub struct MediaViewerMethods {
    media: Stored<Option<Media>>,
    copied: Signal<Option<bool>>,
    copying: Stored<Option<crate::answer::Reply<()>>>,
    copy_images: Stored<Vec<(f64, crate::answer::Reply<()>)>>,
    image_sizes: Stored<Vec<(f64, SizeReply)>>,
    marking: Stored<Option<crate::answer::Reply<()>>>,
}

#[methods]
impl MediaViewerMethods {
    /// Goes to `seconds` in the video or recording.
    pub fn seek(&self, seconds: f64) {
        if let Some(m) = self.media.get() {
            m.seek(seconds, m.duration.get_untracked());
        }
    }

    /// Plays the video or recording.
    pub fn play(&self) {
        if let Some(m) = self.media.get() {
            m.playing.set(true);
        }
    }

    /// The app's copy of the transcript succeeded (a TSX handler answering by
    /// the methods): the button says "Copied".
    pub fn copy_done(&self) {
        if let Some(reply) = self.copying.replace(None) {
            reply.ok(());
        }
    }

    /// The app's copy of the transcript failed or threw (a TSX handler
    /// answering by the methods): "Copied" is never shown.
    pub fn copy_failed(&self) {
        if let Some(reply) = self.copying.replace(None) {
            reply.fail("");
        }
        self.copied.set(None);
    }

    /// Answers a [`MediaViewerEvent::CopyImage`] request `id` (`ok`: written).
    pub fn copy_image_result(&self, id: f64, ok: bool) {
        let mut pending = self.copy_images.replace(Vec::new());
        let mut found = None;
        pending.retain(|(k, r)| {
            if *k == id && found.is_none() {
                found = Some(r.clone());
                false
            } else {
                true
            }
        });
        self.copy_images.replace(pending);
        if let Some(reply) = found {
            if ok {
                reply.ok(());
            } else {
                reply.fail("");
            }
        }
    }

    /// Answers a [`MediaViewerEvent::ImageSize`] request `id` with pixel dimensions.
    pub fn image_size_result(&self, id: f64, width: f64, height: f64) {
        let mut pending = self.image_sizes.replace(Vec::new());
        let mut found = None;
        pending.retain(|(k, r)| {
            if *k == id && found.is_none() {
                found = Some(r.clone());
                false
            } else {
                true
            }
        });
        self.image_sizes.replace(pending);
        if let Some(reply) = found {
            if width > 0.0 && height > 0.0 {
                reply.ok((width, height));
            } else {
                reply.fail("");
            }
        }
    }

    /// Answers a [`MediaViewerEvent::ImageSize`] request `id` as failed.
    pub fn image_size_failed(&self, id: f64) {
        let mut pending = self.image_sizes.replace(Vec::new());
        let mut found = None;
        pending.retain(|(k, r)| {
            if *k == id && found.is_none() {
                found = Some(r.clone());
                false
            } else {
                true
            }
        });
        self.image_sizes.replace(pending);
        if let Some(reply) = found {
            reply.fail("");
        }
    }

    /// The app's work on the marks is done (a TSX handler, which answers
    /// by the methods): they are cleared.
    pub fn mark_done(&self) {
        if let Some(reply) = self.marking.replace(None) {
            reply.ok(());
        }
    }

    /// The app's work on the marks failed with `message` (empty: the
    /// editor's own words).
    pub fn mark_failed(&self, message: SharedString) {
        if let Some(reply) = self.marking.replace(None) {
            reply.fail(message);
        }
    }

    /// Pauses it.
    pub fn pause(&self) {
        if let Some(m) = self.media.get() {
            m.playing.set(false);
        }
    }
}

// As far as a pinch zooms: the viewer's least and most.
const MIN_ZOOM: f64 = 0.1;
const MAX_ZOOM: f64 = 8.0;

/// agentui's `fit`: the scale that fits `(w, h)` in `room`, never above 1.
pub(crate) fn fit_scale(w: Option<f64>, h: Option<f64>, room: (f64, f64)) -> f64 {
    match (w, h) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 && room.0 > 0.0 => {
            1f64.min((room.0 / w).max(0.01)).min((room.1 / h).max(0.01))
        }
        _ => 1.0,
    }
}

/// agentui's `keepUnder`, in one axis: the scroll offset that puts the
/// image's point `u` (0 to 1 across it, `drawn` long) under the finger at
/// `finger` in a place `room` long, the image centred while it is smaller.
pub(crate) fn keep_under(u: f64, finger: f64, drawn: f64, room: f64) -> f64 {
    let start = ((room - drawn) / 2.0).max(0.0);
    (start + u * drawn - finger).clamp(0.0, (drawn - room).max(0.0))
}

/// A version of the image with its name.
#[derive(Debug, Clone, PartialEq, Default)]
struct Shown {
    src: SharedString,
    alt: SharedString,
    label: SharedString,
    when: Option<SharedString>,
    thumbnail: Option<SharedString>,
    marks: Option<Vec<ImageMark>>,
    highlight: Option<SharedString>,
}

/// agentui's `checkerboard` (`bg-background bg-checkerboard`): squares of 8
/// points in the text colour at 5% over the page's, the place's size (nsh's
/// SVG draws no `<pattern>`: the squares are written out, once per size).
pub(crate) fn checkerboard(room: Signal<Size<Points>>) -> impl IntoElement {
    let markup = computed(move || {
        let r = room.get();
        let (w, h) = (
            r.width.0.max(1.0).ceil() as u32,
            r.height.0.max(1.0).ceil() as u32,
        );
        let mut m = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\"><path fill=\"currentColor\" d=\""
        );
        for y in (0..h).step_by(8) {
            for x in (0..w).step_by(8) {
                if (x / 8 + y / 8) % 2 == 0 {
                    m.push_str(&format!("M{x} {y}h8v8h-8z"));
                }
            }
        }
        m.push_str("\"/></svg>");
        SharedString::from(m)
    });
    svg(move || ImageSrc::svg_markup(&markup.get()))
        .test_id("media-viewer-checkerboard")
        .absolute()
        .inset_0()
        .accessible(false)
        .pointer_events(PointerEvents::None)
        .style_with(|s| s.text_color(color::foreground().opacity(0.05)))
}

fn kind_icon(kind: MediaKind) -> IconName {
    match kind {
        MediaKind::Image => IconName::Image01,
        MediaKind::Video => IconName::Video01,
        MediaKind::Audio => IconName::MusicNote01,
    }
}

/// agentui's `MediaViewer`.
#[component(methods = MediaViewerMethods)]
pub fn MediaViewer(props: MediaViewerProps, cx: Scope<MediaViewerEvent>) -> impl IntoElement {
    let current = stored(None::<Media>);
    let copied = signal(None::<bool>);
    let copying = stored(None::<crate::answer::Reply<()>>);
    let copy_images = stored(Vec::<(f64, crate::answer::Reply<()>)>::new());
    let next_copy_image = stored(0.0f64);
    let image_sizes = stored(Vec::<(f64, crate::answer::Reply<(f64, f64)>)>::new());
    let next_image_size = stored(0.0f64);
    let marking = stored(None::<crate::answer::Reply<()>>);
    cx.methods(MediaViewerMethods {
        media: current,
        copied,
        copying,
        copy_images,
        image_sizes,
        marking,
    });
    let mut size_bridge = None;
    if props.answers_by_methods.get_untracked() {
        provide_context(CopyBridge(std::rc::Rc::new(move |_value, _html, image| {
            let (reply, replied) = crate::answer::reply::<()>();
            if let Some(src) = image {
                let id = next_copy_image.get() + 1.0;
                next_copy_image.replace(id);
                let mut pending = copy_images.replace(Vec::new());
                if pending.len() >= 16 {
                    let (_, stale) = pending.remove(0);
                    stale.fail("");
                }
                pending.push((id, reply));
                copy_images.replace(pending);
                cx.emit(MediaViewerEvent::CopyImage(id, src));
            } else {
                reply.fail("");
            }
            replied
        })));
        let bridge = ImageSizeBridge(std::rc::Rc::new(move |src| {
            let (reply, replied) = crate::answer::reply::<(f64, f64)>();
            let id = next_image_size.get() + 1.0;
            next_image_size.replace(id);
            let mut pending = image_sizes.replace(Vec::new());
            if pending.len() >= 32 {
                let (_, stale) = pending.remove(0);
                stale.fail("");
            }
            pending.push((id, reply));
            image_sizes.replace(pending);
            cx.emit(MediaViewerEvent::ImageSize(id, src));
            replied
        }));
        provide_context(bridge.clone());
        size_bridge = Some(bridge);
    }
    let size_bridge = stored(size_bridge);
    let kind = computed(move || props.kind.get());
    // Another kind is another view (agentui's three components), its state fresh.
    dynamic(move || match kind.get() {
        MediaKind::Image => {
            current.replace(None);
            image_view(props, cx, marking, size_bridge)
        }
        k => playback_view(props, cx, k, current, copied, copying),
    })
}

/// The frame with what every view passes through (`{...frame}`).
macro_rules! frame {
    ($props:expr, $cx:expr) => {{
        let (props, cx): (MediaViewerProps, Scope<MediaViewerEvent>) = ($props, $cx);
        // agentui's `h-full` shrinks in a column, as CSS's flex items do.
        viewer_frame()
            .flex_shrink(1.0)
            .name(props.name)
            .path(props.path)
            .position(props.position)
            .download(props.download)
            .has_back(props.has_back)
            .has_forward(props.has_forward)
            .has_add_to_chat(props.has_add_to_chat)
            .has_download(props.has_download)
            .toolbar(props.toolbar)
            .menu(props.menu.place(|e| e))
            .actions(props.actions.place(|e| e))
            .start(props.start.place(|e| e))
            .icon(props.icon.place(|e| e))
            .tools(props.tools.place(|e| e))
            .lead(props.lead.place(|e| e))
            .footer(props.footer.place(|e| e))
            .on_back(move || cx.emit(MediaViewerEvent::Back))
            .on_forward(move || cx.emit(MediaViewerEvent::Forward))
            .on_select_segment(move |i: &f64| cx.emit(MediaViewerEvent::SelectSegment(*i)))
            .on_add_to_chat(move || cx.emit(MediaViewerEvent::AddToChat))
            .on_download(move || cx.emit(MediaViewerEvent::Download))
            .on_previous(move || cx.emit(MediaViewerEvent::Previous))
            .on_next(move || cx.emit(MediaViewerEvent::Next))
    }};
}

/// agentui's `VideoView` and `AudioView`, over `crate::viewers::media`.
fn playback_view(
    props: MediaViewerProps,
    cx: Scope<MediaViewerEvent>,
    kind: MediaKind,
    current: Stored<Option<Media>>,
    copied: Signal<Option<bool>>,
    copying: Stored<Option<crate::answer::Reply<()>>>,
) -> AnyElement {
    let m = Media::new();
    current.replace(Some(m));
    let hint = untracked(|| props.duration.get());
    let localized = MediaViewerLabels::localized(&props);
    let labels = move || localized.get().playback(kind, props.failed_label.get());
    // The app's load event (agentui's `mediaProps.onLoadedMetadata`).
    effect(move || {
        let d = m.duration.get();
        if d.is_finite() {
            untracked(|| cx.emit(MediaViewerEvent::MediaLoad(d)));
        }
    });
    let video = kind == MediaKind::Video;
    let more = if video {
        Node::none()
    } else {
        let own: Option<media::CopyTranscript> = None;
        let app = std::rc::Rc::new(move |text: SharedString| {
            let (reply, replied) = crate::answer::reply::<()>();
            if props.answers_by_methods.get_untracked() {
                copying.replace(Some(reply.clone()));
            }
            cx.emit(MediaViewerEvent::CopyTranscript { text, reply });
            replied
        }) as media::CopyTranscript;
        let transcript = move || props.transcript.get();
        let copy_own = media::copy_transcript(transcript, labels, own, copied);
        let copy_app = media::copy_transcript(transcript, labels, Some(app), copied);
        Node::new(move || {
            let (a, b) = (copy_app.clone(), copy_own.clone());
            dynamic(move || {
                if props.has_copy_transcript.get() {
                    a.place()
                } else {
                    b.place()
                }
            })
        })
    };
    let controls = media::media_controls(m, labels, more);
    let icon = Node::new(move || glyph_stroked(move || kind_icon(kind), None, "2").size(px(16.0)));
    frame!(props, cx)
        .has_previous(props.has_previous)
        .has_next(props.has_next)
        .labels(props.frame_labels)
        .facts(move || {
            if video {
                media::video_facts(m, hint, props.details.get())
            } else {
                media::audio_facts(m, hint, props.details.get())
            }
        })
        .slot_nodes(move || {
            Nodes::of([
                ("icon", Some(icon.clone())),
                ("controls", (!m.failed.get()).then(|| controls.clone())),
            ])
        })
        .child(dynamic(move || {
            if m.failed.get() {
                return media::unsupported(
                    kind_icon(kind),
                    move || labels().failed,
                    move || props.name.get(),
                );
            }
            if video {
                media::video_stage(
                    m,
                    move || props.src.get(),
                    move || props.poster.get(),
                    move || props.captions.get(),
                    move || props.name.get(),
                    labels,
                    hint,
                )
            } else {
                media::audio_body(
                    m,
                    move || props.src.get(),
                    move || props.title.get().unwrap_or_else(|| props.name.get()),
                    move || props.description.get(),
                    move || props.peaks.get(),
                    move || props.transcript.get(),
                    labels,
                    hint,
                )
            }
        }))
        .into_element()
}

/// agentui's `ImageVersions`: the versions in a row under the image, a
/// thumbnail and its name each, the one shown checked as a radio; the
/// arrows move between them.
fn versions_strip(
    versions: Memo<Vec<Shown>>,
    shown: Memo<usize>,
    show: impl Fn(usize) + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
) -> AnyElement {
    let refs = stored(HashMap::<usize, ElementRef>::new());
    let focused = signal(false);
    let go = move |to: isize| {
        let n = versions.with_untracked(Vec::len) as isize;
        if n == 0 {
            return;
        }
        let next = ((to % n + n) % n) as usize;
        show(next);
        if let Some(r) = refs.with(|m| m.get(&next).cloned()) {
            r.focus();
        }
    };
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            for (k, by) in [("left", -1), ("up", -1), ("right", 1), ("down", 1)] {
                on_key_with(k, keys, move |_| go(shown.get_untracked() as isize + by));
            }
        });
    });
    scroll()
        .horizontal()
        .test_id("media-viewer-versions")
        .role(AccessibilityRole::Radiogroup)
        .label(label)
        .flex_shrink_0()
        .border_t(px(1.0))
        .style_with(|s| s.border_color(color::border()))
        .child(view().flex_row().gap_3().px_3().py_3().child(each(
            move || (0..versions.with(Vec::len)).collect::<Vec<_>>(),
            |i: &usize| *i,
            move |i, _| {
                let i = i.get_untracked();
                let me = element_ref();
                refs.with(|m| {
                    m.insert(i, me);
                });
                let on = move || shown.get() == i;
                let hovered = signal(false);
                let v = move || versions.with(|v| v.get(i).cloned().unwrap_or_default());
                view()
                    .test_id("media-viewer-version")
                    .element_ref(&me)
                    .role(AccessibilityRole::Radio)
                    .label(move || v().label)
                    .accessibility_state(move || AccessibilityState {
                        checked: Some(if on() { Checked::True } else { Checked::False }),
                        ..Default::default()
                    })
                    .focusable(on)
                    .w_14()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .rounded_md()
                    .outline_none()
                    .focus_visible(crate::style::focus_ring_only)
                    .on_focus(move || focused.set(true))
                    .on_blur(move || focused.set(false))
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                    // Pressed, it has the focus (a browser's for a button),
                    // its arrows then the strip's.
                    .on_press(move || {
                        show(i);
                        request_animation_frame(move |_| me.focus());
                    })
                    .child(
                        image(move || {
                            let v = v();
                            ImageSrc::from(v.thumbnail.unwrap_or(v.src))
                        })
                        .object_fit(ResizeMode::Cover)
                        .size_12()
                        .rounded_md()
                        .style_with(move |s| {
                            let s = s.ring(px(if on() { 2.0 } else { 1.0 }));
                            if on() {
                                s.ring_color(color::foreground())
                            } else {
                                s.ring_color(color::border())
                            }
                        }),
                    )
                    .child(
                        text(move || v().label)
                            .truncate()
                            .max_w(relative(1.0))
                            .style_with(move |s| {
                                let s = s
                                    .text_size(px(number::text_xs()))
                                    .line_height(LineHeight::Points(px(number::leading_xs())));
                                let s = if on() {
                                    s.font_weight(FontWeight::MEDIUM)
                                } else {
                                    s
                                };
                                s.text_color(if on() || hovered.get() {
                                    color::foreground()
                                } else {
                                    color::muted_foreground()
                                })
                            }),
                    )
            },
        )))
        .into_element()
}

/// agentui's `ImageVersionsMenu`: in a titlebar's row, the version shown in
/// words, a menu of them all picking another.
fn versions_menu(
    versions: Memo<Vec<Shown>>,
    shown: Memo<usize>,
    show: impl Fn(usize) + Copy + 'static,
    label: impl Fn() -> SharedString + Copy + 'static,
) -> AnyElement {
    let name = move || {
        versions.with(|v| {
            v.get(shown.get())
                .map(|s| s.label.clone())
                .unwrap_or_default()
        })
    };
    dropdown_menu()
        .align(DropdownMenuAlign::Start)
        .class(Some(SharedString::from("min-w-48")))
        .trigger(
            button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .test_id("media-viewer-versions")
                .accessibility_label(move || Some(format!("{}, {}", label(), name()).into()))
                .h_8()
                .gap_1()
                .px_3()
                .font_weight(FontWeight::NORMAL)
                .child(text(name).max_w_32().truncate())
                .child(
                    glyph_stroked(|| IconName::ArrowDown01, None, "2")
                        .size(px(14.0))
                        .style_with(|s| s.tint_color(color::muted_foreground())),
                ),
        )
        .child(
            dropdown_menu_radio_group()
                .value(move || Some(SharedString::from(shown.get().to_string())))
                .on_value_change(move |v: &SharedString| {
                    if let Ok(i) = v.parse::<usize>() {
                        show(i)
                    }
                })
                .child(each(
                    move || (0..versions.with(Vec::len)).collect::<Vec<_>>(),
                    |i: &usize| *i,
                    move |i, _| {
                        let i = i.get_untracked();
                        let v = move || versions.with(|v| v.get(i).cloned().unwrap_or_default());
                        dropdown_menu_radio_item()
                            .value(i.to_string())
                            .child(
                                image(move || {
                                    let v = v();
                                    ImageSrc::from(v.thumbnail.unwrap_or(v.src))
                                })
                                .object_fit(ResizeMode::Cover)
                                .size_8()
                                .rounded_sm()
                                .style_with(|s| s.ring(px(1.0)).ring_color(color::border())),
                            )
                            .child(text(move || v().label).truncate())
                    },
                )),
        )
        .into_element()
}

/// agentui's `ImageView`.
fn image_view(
    props: MediaViewerProps,
    cx: Scope<MediaViewerEvent>,
    marking: Stored<Option<crate::answer::Reply<()>>>,
    size_bridge: Stored<Option<ImageSizeBridge>>,
) -> AnyElement {
    let localized = MediaViewerLabels::localized(&props);
    let labels = move || localized.get();
    // All its versions, the original first, this one last.
    let versions = computed(move || {
        let l = labels();
        let mut all: Vec<Shown> = props
            .versions
            .get()
            .into_iter()
            .map(|v| Shown {
                src: v.src,
                alt: v.alt,
                label: v.label.unwrap_or_default(),
                when: v.when,
                thumbnail: v.thumbnail,
                marks: v.marks,
                highlight: v.highlight,
            })
            .collect();
        all.push(Shown {
            src: props.src.get(),
            alt: props.alt.get(),
            label: props.label.get().unwrap_or_default(),
            when: props.when.get(),
            thumbnail: props.thumbnail.get(),
            marks: props.marks.get(),
            highlight: props.highlight.get(),
        });
        for (i, v) in all.iter_mut().enumerate() {
            if v.label.is_empty() {
                v.label = if i == 0 {
                    l.original.clone()
                } else {
                    (l.version)(i)
                };
            }
        }
        all
    });
    let latest = computed(move || versions.with(Vec::len) - 1);
    let own_version = signal(untracked(|| latest.get()));
    let shown = computed(move || {
        let want = props
            .version
            .get()
            .map_or(own_version.get() as f64, |v| v.max(0.0));
        (want as usize).min(latest.get())
    });
    let version = move || versions.with(|v| v.get(shown.get()).cloned().unwrap_or_default());
    let src = computed(move || version().src);
    let show = move |next: usize| {
        own_version.set(next);
        cx.emit(MediaViewerEvent::VersionChange(next as f64));
    };
    let own_comparing = signal(false);
    let comparing =
        computed(move || shown.get() > 0 && props.comparing.get().unwrap_or(own_comparing.get()));

    // `None` fits it.
    let zoom = signal(None::<f64>);
    let natural = signal(None::<(f64, f64)>);
    let failed = signal(false);
    // The image another took the place of, fading out over it.
    let leaving = signal(None::<(SharedString, f64, f64)>);
    let faded = signal(false);
    let source = stored(untracked(|| src.get()));
    let bridge_pending = stored(false);
    let bridged_load = stored(None::<(SharedString, f64, f64)>);
    let learn = move |from: SharedString, w: f64, h: f64| {
        if from == src.get_untracked()
            && w > 0.0
            && h > 0.0
            && natural.get_untracked() != Some((w, h))
        {
            natural.set(Some((w, h)));
        }
    };
    effect(move || {
        let now = src.get();
        untracked(|| {
            bridge_pending.replace(false);
            bridged_load.replace(None);
            if source.get() != now {
                let was = source.replace(now.clone());
                leaving.set(natural.get().map(|(w, h)| (was, w, h)));
                faded.set(false);
                natural.set(None);
                failed.set(false);
                let t = set_timeout(std::time::Duration::from_millis(16), move || {
                    faded.set(true)
                });
                let done = set_timeout(
                    std::time::Duration::from_millis(crate::theme::motion::FADE as u64 + 32),
                    move || leaving.set(None),
                );
                cleanup(move || {
                    t.cancel();
                    done.cancel();
                });
            }
            // Its size, read as it loads.
            if let Some((w, h)) = super::image_comparison::inline_svg_size(&now) {
                learn(now, w, h);
                return;
            }
            // No address: agentui's `<img src="">` fails to load.
            if now.is_empty() {
                failed.set(true);
                return;
            }
            // Its bytes in its address: read here, as a browser decodes
            // them; bytes that are no image fail, as `<img>`'s do (the
            // editor's way).
            if now.starts_with("data:") {
                match nsh_core::image::decode_data_uri(&now)
                    .ok()
                    .and_then(|(_, bytes)| nsh_core::picker::image_size(&bytes))
                {
                    Some(size) => learn(now, f64::from(size.width.0), f64::from(size.height.0)),
                    None => failed.set(true),
                }
                return;
            }
            if let Some(bridge) = size_bridge.get() {
                bridge_pending.replace(true);
                let replied = (bridge.0)(now.clone());
                spawn(async move {
                    let answer = replied.await;
                    if now != src.get_untracked() {
                        return;
                    }
                    bridge_pending.replace(false);
                    match answer {
                        Ok((w, h)) => learn(now, w, h),
                        Err(_) => {
                            if let Some((from, w, h)) = bridged_load.replace(None)
                                && from == now
                            {
                                learn(from, w, h);
                            }
                        }
                    }
                });
                return;
            }
            let answer = image_size(now.to_string());
            spawn(async move {
                if let Ok(size) = answer.await {
                    learn(now, f64::from(size.width.0), f64::from(size.height.0));
                }
            });
        });
    });
    let found = signal(None::<bool>);
    effect(move || {
        let source = src.get();
        found.set(None);
        if props.transparent.get().is_some() || source.is_empty() {
            return;
        }
        let probe = spawn(async move {
            let Some(uri) = super::copy_button::resolve_image_data_uri(&source).await else {
                return;
            };
            let decode = move || {
                nsh_core::image::decode_data_uri(&uri)
                    .ok()
                    .and_then(|(_, bytes)| crate::viewers::raster::has_transparency(&bytes))
            };
            #[cfg(not(target_arch = "wasm32"))]
            let alpha = nsh_core::element::blocking(decode).await.ok().flatten();
            #[cfg(target_arch = "wasm32")]
            let alpha = decode();
            if source == src.get_untracked() {
                found.set(alpha);
            }
        });
        cleanup(move || probe.cancel());
    });
    let checkered = move || props.transparent.get().or_else(|| found.get()) != Some(false);
    let width = computed(move || {
        natural.get().map(|n| n.0).or_else(|| {
            (shown.get() == latest.get())
                .then(|| props.width.get())
                .flatten()
        })
    });
    let height = computed(move || {
        natural.get().map(|n| n.1).or_else(|| {
            (shown.get() == latest.get())
                .then(|| props.height.get())
                .flatten()
        })
    });

    let room = signal(Size::<Points>::default());
    let room_of = move || {
        let r = room.get();
        (f64::from(r.width.0), f64::from(r.height.0))
    };
    // Marked, or to be: the editor, on the version shown, unless comparing;
    // the scale it draws at is its own.
    let editing = computed(move || {
        !comparing.get()
            && (props.has_mark.get()
                || versions.with(|v| {
                    v.get(shown.get())
                        .is_some_and(|v| v.marks.is_some() || v.highlight.is_some())
                }))
    });
    let edited = signal(None::<f64>);
    let scale_of = move |w: Option<f64>, h: Option<f64>| {
        if editing.get() {
            return edited.get().unwrap_or(1.0);
        }
        match zoom.get() {
            None => fit_scale(w, h, room_of()),
            Some(z) => z,
        }
    };
    let scale = computed(move || scale_of(width.get(), height.get()));
    let drawn = computed(move || match (width.get(), height.get()) {
        (Some(w), Some(h)) => Some((w * scale.get(), h * scale.get())),
        _ => None,
    });
    let zoom_to = move |next: Option<f64>| zoom.set(next.map(|z| z.clamp(MIN_ZOOM, MAX_ZOOM)));
    let step = move |direction: f64| {
        zoom_to(Some(crate::viewers::zoom::next_zoom(
            scale.get_untracked(),
            direction,
            MIN_ZOOM,
            MAX_ZOOM,
        )))
    };
    // The editor's place, where it marks: swiped across too (agentui's
    // `editorPlace`); its width, for whether the editor scrolls sideways.
    let editor_room = signal(0.0f64);
    // Wider than its place: the arrows scroll it, not go to another.
    let scrolls = move || {
        let room = if editing.get() {
            editor_room.get()
        } else {
            room_of().0
        };
        drawn.get().is_some_and(|(w, _)| w > room + 1.0)
    };
    let can_previous = move || props.has_previous.get() && !failed.get();
    let can_next = move || props.has_next.get() && !failed.get();

    // The scrolls, where they are, and the point kept under the fingers.
    let across = element_ref();
    let down = element_ref();
    let offset = stored((0.0f64, 0.0f64));
    let pinned = stored(None::<(f64, f64, f64, f64, bool)>);
    let keep = move || {
        let Some((u, v, fx, fy, once)) = pinned.get() else {
            return;
        };
        let Some((dw, dh)) = drawn.get_untracked() else {
            return;
        };
        let (rw, rh) = room_of();
        let to = (keep_under(u, fx, dw, rw), keep_under(v, fy, dh, rh));
        offset.replace(to);
        across.scroll_to(point(px(to.0 as f32), px(0.0)), false);
        down.scroll_to(point(px(0.0), px(to.1 as f32)), false);
        if once {
            pinned.replace(None);
        }
    };
    effect(move || {
        scale.get();
        untracked(keep);
    });
    // Where a content point is on the image, 0 to 1 across it.
    let on_image = move |x: f64, y: f64| {
        let (dw, dh) = drawn.get_untracked()?;
        let (rw, rh) = room_of();
        let (l, t) = (((rw - dw) / 2.0).max(0.0), ((rh - dh) / 2.0).max(0.0));
        let (sx, sy) = offset.get();
        Some(((x - l) / dw, (y - t) / dh, x - sx, y - sy))
    };

    // Fingers on it (agentui's touch listeners): a pinch zooms about its
    // middle, a double tap fits or zooms to 200% there, a swipe across it
    // goes to the image before or after.
    let pinch = stored(None::<(f64, f64)>);
    let swipe = stored(None::<(f64, f64, f64)>);
    let tap = stored(None::<(f64, f64, f64)>);
    let fingers = move |t: &TouchEvent| -> Vec<(f64, f64, f64, f64, bool)> {
        t.points
            .iter()
            .map(|p| {
                (
                    f64::from(p.location.x.0),
                    f64::from(p.location.y.0),
                    f64::from(p.page.x.0),
                    f64::from(p.page.y.0),
                    p.changed,
                )
            })
            .collect()
    };
    let on_touch = move |t: &TouchEvent| {
        let all = fingers(t);
        // On the editor's place, it zooms itself: only swipes are the viewer's.
        let zoomable = drawn.get_untracked().is_some()
            && !comparing.get_untracked()
            && !editing.get_untracked();
        match t.phase {
            TouchPhase::Start => {
                if all.len() == 2 && zoomable {
                    let (a, b) = (all[0], all[1]);
                    let d = (a.2 - b.2).hypot(a.3 - b.3).max(1.0);
                    pinch.replace(Some((d, scale.get_untracked())));
                    pinned.replace(
                        on_image((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
                            .map(|(u, v, x, y)| (u, v, x, y, false)),
                    );
                    swipe.replace(None);
                    tap.replace(None);
                } else if all.len() == 1 && pinch.get().is_none() {
                    swipe.replace(Some((all[0].2, all[0].3, t.timestamp)));
                } else {
                    swipe.replace(None);
                }
            }
            TouchPhase::Move => {
                let Some((d0, s0)) = pinch.get() else {
                    return;
                };
                if all.len() < 2 {
                    return;
                }
                let (a, b) = (all[0], all[1]);
                if let Some((u, v, _, _, _)) = pinned.get()
                    && let Some((_, _, x, y)) = on_image((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
                {
                    pinned.replace(Some((u, v, x, y, false)));
                }
                let d = (a.2 - b.2).hypot(a.3 - b.3);
                let next = (s0 * d / d0).clamp(MIN_ZOOM, MAX_ZOOM);
                if (next - scale.get_untracked()).abs() < 1e-4 {
                    keep();
                } else {
                    zoom_to(Some(next));
                }
            }
            TouchPhase::End => {
                let left = all.iter().filter(|p| !p.4).count();
                if pinch.get().is_some() {
                    if left < 2 {
                        pinch.replace(None);
                        pinned.replace(None);
                    }
                    return;
                }
                let Some(f) = all.iter().find(|p| p.4).copied() else {
                    return;
                };
                let Some((x0, y0, t0)) = swipe.replace(None) else {
                    return;
                };
                if left > 0 {
                    return;
                }
                let (dx, dy, time) = (f.2 - x0, f.3 - y0, t.timestamp - t0);
                if dx.hypot(dy) < 10.0 && time < 300.0 {
                    if !zoomable {
                        return;
                    }
                    let again = tap.get().is_some_and(|(tx, ty, tt)| {
                        t.timestamp - tt < 300.0 && (f.2 - tx).hypot(f.3 - ty) < 30.0
                    });
                    tap.replace((!again).then_some((f.2, f.3, t.timestamp)));
                    if !again {
                        return;
                    }
                    if zoom.get_untracked().is_none() {
                        pinned.replace(on_image(f.0, f.1).map(|(u, v, x, y)| (u, v, x, y, true)));
                        zoom_to(Some(2.0));
                    } else {
                        zoom_to(None);
                    }
                    return;
                }
                if !scrolls() && dx.abs() > 48.0 && dx.abs() > 2.0 * dy.abs() && time < 600.0 {
                    if dx < 0.0 {
                        if can_next() {
                            cx.emit(MediaViewerEvent::Next);
                        }
                    } else if can_previous() {
                        cx.emit(MediaViewerEvent::Previous);
                    }
                }
            }
            TouchPhase::Cancel => {
                pinch.replace(None);
                swipe.replace(None);
                pinned.replace(None);
            }
        }
    };

    // Its keys while the stage has the focus: + − 0, and the arrows to the
    // app's others while it is not wider than its place.
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions::default();
            on_key_with("plus", keys, move |_| step(1.0));
            on_key_with("shift+plus", keys, move |_| step(1.0));
            on_key_with("minus", keys, move |_| step(-1.0));
            on_key_with("0", keys, move |_| zoom_to(None));
            on_key_with("left", keys, move |_| {
                if can_previous() && !scrolls() {
                    cx.emit(MediaViewerEvent::Previous);
                }
            });
            on_key_with("right", keys, move |_| {
                if can_next() && !scrolls() {
                    cx.emit(MediaViewerEvent::Next);
                }
            });
        });
    });

    // The version shown in the image editor (agentui's `ImageEditor` in a
    // viewer): the zoom the viewer's, its tools in the frame's bar of edits.
    // The editor's tools: in the frame's bar of edits, as its `edits` (the
    // frame's own target is not the editor's to reach: nsh's contexts are
    // its builder's, here the viewer's).
    let edit_target = crate::node::Target::new();
    let mark_icon_node = Node::new(move || props.mark_icon.place(|e| e));
    let titlebar_here = use_context::<ViewerFrameTitlebar>().map(|c| c.0);
    let docked_here =
        computed(move || props.toolbar.get() && titlebar_here.is_some_and(|m| m.get()));
    let editor = move |at: usize| {
        edited.set(None);
        {
            let latest_shown = at == latest.get_untracked();
            let v = versions.with_untracked(|v| v.get(at).cloned().unwrap_or_default());
            let el = image_editor()
                .src(v.src.clone())
                .alt(v.alt.clone())
                .has_mark(props.has_mark)
                .marks(v.marks.clone())
                .highlight(v.highlight.clone())
                .zoom_controlled(true)
                .zoom(move || zoom.get())
                .on_zoom_change(move |z: &Option<f64>| zoom.set(*z))
                .on_scale_change(move |e: &ImageEditorEvent| {
                    if let ImageEditorEvent::ScaleChange { scale, .. } = e {
                        edited.set(Some(*scale));
                    }
                })
                .viewer(true)
                .edit_slot(Some(edit_target))
                .edit_docked(move || docked_here.get())
                .checkered(checkered)
                .width(move || width.get())
                .height(move || height.get())
                .labels(move || {
                    let mut l = labels().editor;
                    l.failed = props
                        .failed_label
                        .get()
                        .unwrap_or_else(|| (labels().failed)(MediaKind::Image));
                    l
                })
                .on_mark(move |e: &ImageEditorEvent| {
                    let ImageEditorEvent::Mark { marks, size, reply } = e else {
                        return;
                    };
                    // A TSX app answers by the methods: the reply kept till then
                    // (else, dropped unanswered, it would say done at once).
                    if props.answers_by_methods.get_untracked() {
                        marking.replace(Some(reply.clone()));
                    }
                    cx.emit(MediaViewerEvent::Mark {
                        marks: marks.clone(),
                        size: *size,
                        version: at as f64,
                        reply: reply.clone(),
                    });
                })
                .flex_1()
                .min_h_0();
            let el = if latest_shown {
                el.thumbnail(props.thumbnail).placeholder(props.placeholder)
            } else {
                el
            };
            let mark_icon_node = mark_icon_node.clone();
            let el = el.slot_nodes(move || {
                Nodes::of([(
                    "markIcon",
                    props
                        .mark_icon
                        .with(Option::is_some)
                        .then(|| mark_icon_node.clone()),
                )])
            });
            view()
                .relative()
                .flex_col()
                .min_h_0()
                .flex_1()
                .on_layout(move |b: &Bounds<Points>| editor_room.set(f64::from(b.size.width.0)))
                .on_touch(on_touch)
                .child(el)
        }
    };
    let stage_ref = element_ref();
    let picture = move || {
        let content_w = move || drawn.get().map_or(room_of().0, |d| d.0.max(room_of().0));
        let content_h = move || drawn.get().map_or(room_of().1, |d| d.1.max(room_of().1));
        let latest_shown = move || shown.get() == latest.get();
        let sized = move |s: StyleRefinement| match drawn.get() {
            Some((w, h)) => s.w(px(w as f32)).h(px(h as f32)),
            None => s.max_w(px(room_of().0 as f32)),
        };
        // Port-only ids by layer: the placeholder's first.
        let stand_in = move |of: fn(&MediaViewerProps) -> Prop<Option<SharedString>>,
                             thumbnail: bool| {
            let at = move || usize::from(thumbnail && props.placeholder.with(Option::is_some));
            when(
                move || {
                    natural.get().is_none()
                        && drawn.get().is_some()
                        && latest_shown()
                        && of(&props).get().is_some()
                },
                move || {
                    image(move || ImageSrc::from(of(&props).get().unwrap_or_default()))
                        .test_id(&format!("media-viewer-stand-in:{}", at()))
                        .accessible(false)
                        .object_fit(ResizeMode::Cover)
                        .absolute()
                        .pointer_events(PointerEvents::None)
                        .style_with(sized)
                },
            )
        };
        view()
            .test_id("media-viewer-content")
            .relative()
            .items_center()
            .justify_center()
            .style_with(move |s| s.w(px(content_w() as f32)).h(px(content_h() as f32)))
            .on_touch(on_touch)
            .child(
                when(
                    move || comparing.get(),
                    move || {
                        view()
                            .style_with(move |s| match drawn.get() {
                                Some((w, h)) => s.w(px(w as f32)).h(px(h as f32)),
                                None => s.w(px(room_of().0 as f32)).h(px(320.0)),
                            })
                            .child(
                                image_comparison()
                                    .before(move || {
                                        versions.with(|v| ComparedImage {
                                            src: v[0].src.clone(),
                                            alt: v[0].alt.clone(),
                                        })
                                    })
                                    .after(move || {
                                        let v = version();
                                        ComparedImage {
                                            src: v.src,
                                            alt: v.alt,
                                        }
                                    })
                                    .labels(move || labels().comparison)
                                    .class(Some(SharedString::from("min-h-0 p-0"))),
                            )
                    },
                )
                .otherwise(move || {
                    view()
                        .relative()
                        .items_center()
                        .justify_center()
                        .child(stand_in(|p| p.placeholder, false))
                        .child(stand_in(|p| p.thumbnail, true))
                        .child(
                            image(move || ImageSrc::from(src.get()))
                                .test_id("media-viewer-image")
                                .label(move || version().alt)
                                .object_fit(ResizeMode::Contain)
                                .pointer_events(PointerEvents::None)
                                .style_with(sized)
                                .style_with(move |s| {
                                    if leaving.with(Option::is_some) {
                                        s.opacity(if faded.get() { 1.0 } else { 0.0 })
                                            .transition()
                                            .duration(crate::theme::motion::FADE)
                                    } else {
                                        s
                                    }
                                })
                                .on_load(move |size: &Size<DevicePixels>| {
                                    let from = src.get_untracked();
                                    let (w, h) =
                                        (f64::from(size.width.0), f64::from(size.height.0));
                                    if bridge_pending.get() {
                                        bridged_load.replace(Some((from, w, h)));
                                    } else {
                                        learn(from, w, h);
                                    }
                                })
                                .on_error(move |_: &str| failed.set(true)),
                        )
                }),
            )
            .child(when(
                move || leaving.with(Option::is_some) && !comparing.get(),
                move || {
                    let (from, w, h) = leaving.get_untracked().unwrap_or_default();
                    image(ImageSrc::from(from))
                        .accessible(false)
                        .absolute()
                        .pointer_events(PointerEvents::None)
                        .style_with(move |s| {
                            let k = scale_of(Some(w), Some(h));
                            s.w(px((w * k) as f32))
                                .h(px((h * k) as f32))
                                .opacity(if faded.get() { 0.0 } else { 1.0 })
                                .transition()
                                .duration(crate::theme::motion::FADE)
                        })
                },
            ))
    };
    let stage = move || {
        view().relative().flex_col().min_h_0().flex_1().child(
            view()
                .test_id("media-viewer-stage")
                .element_ref(&stage_ref)
                .relative()
                .min_h_0()
                .flex_1()
                .overflow_hidden()
                .role(AccessibilityRole::Group)
                .label(move || version().alt)
                .focusable(true)
                .outline_none()
                .focus_visible(crate::style::focus_ring_only)
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .on_press(move || stage_ref.focus())
                .on_layout(move |b: &Bounds<Points>| room.set(b.size))
                // Ctrl or Cmd with the wheel (a pinch on a trackpad in a browser) zooms.
                .on_wheel(move |e: &WheelEvent| {
                    if !e.modifiers.ctrl && !e.modifiers.cmd {
                        return;
                    }
                    let dy = match e.delta {
                        WheelDelta::Points(p) => p.y.0,
                        WheelDelta::Lines(p) => p.y,
                    };
                    step(if dy < 0.0 { 1.0 } else { -1.0 });
                })
                .on_pinch(move |e: &PinchEvent| {
                    let k = 1.0 + f64::from(e.delta.0);
                    zoom_to(Some(scale.get_untracked() * k));
                })
                .child(when(checkered, move || checkerboard(room)))
                .child(
                    scroll()
                        .element_ref(&down)
                        .absolute()
                        .inset_0()
                        .on_scroll(move |e: &ScrollEvent| {
                            offset.with(|o| o.1 = f64::from(e.offset.y.0))
                        })
                        .child(
                            scroll()
                                .horizontal()
                                .element_ref(&across)
                                .on_scroll(move |e: &ScrollEvent| {
                                    offset.with(|o| o.0 = f64::from(e.offset.x.0))
                                })
                                .child(picture()),
                        ),
                ),
        )
    };

    let titlebar = use_context::<ViewerFrameTitlebar>().map(|c| c.0);
    let in_titlebar = move || titlebar.is_some_and(|m| m.get());
    let many = move || versions.with(Vec::len) > 1;
    let versions_label = move || labels().versions;
    let lead = Node::new(move || {
        [
            when(in_titlebar, move || {
                versions_menu(versions, shown, show, versions_label)
            })
            .into_element(),
            viewer_tool()
                .label(move || labels().compare)
                .pressed(move || Some(comparing.get()))
                .disabled(move || shown.get() == 0)
                .on_press(move || {
                    let next = !comparing.get_untracked();
                    own_comparing.set(next);
                    cx.emit(MediaViewerEvent::ComparingChange(next));
                })
                .child(glyph_stroked(|| IconName::SquareSplitHorizontal, None, "2").size(px(16.0)))
                .into_element(),
        ]
    });
    let tools = Node::new(move || {
        when(
            move || !failed.get(),
            move || {
                view().self_center().child(
                    copy_button()
                        .value(SharedString::default())
                        .image(move || Some(src.get()))
                        .labels(move || {
                            let l = labels();
                            CopyButtonLabels {
                                copy: l.copy_image,
                                copied: l.copied,
                                failed: l.copy_failed,
                            }
                        }),
                )
            },
        )
    });
    let zoom_node = Node::new(move || {
        viewer_zoom()
            .zoom(move || scale.get())
            .fit(move || zoom.get().is_none())
            .has_fit(true)
            .labels(props.frame_labels)
            .on_zoom_change(move |v: &f64| zoom_to(Some(*v)))
            .on_fit(move || zoom_to(None))
    });
    let footer = Node::new(move || versions_strip(versions, shown, show, versions_label));
    let icon = Node::new(|| glyph_stroked(|| IconName::Image01, None, "2").size(px(16.0)));
    let facts = move || {
        if comparing.get() {
            let l = labels();
            let original = versions.with(|v| v[0].when.clone());
            [
                original.map(|w| (l.before)(&w)),
                version().when.map(|w| (l.after)(&w)),
            ]
            .into_iter()
            .flatten()
            .collect()
        } else {
            let mut f = Vec::new();
            if let (Some(w), Some(h)) = (width.get(), height.get()) {
                f.push(format!("{} × {}", media::number_text(w), media::number_text(h)).into());
            }
            f.extend(props.details.get());
            f
        }
    };

    frame!(props, cx)
        .has_previous(can_previous)
        .has_next(can_next)
        .status_bar(false)
        .labels(move || {
            // The image's words for back and forth, unless the app gave its own.
            let mut f = props.frame_labels.get();
            let d = ViewerLabels::default();
            let l = labels();
            if f.previous == d.previous {
                f.previous = l.previous_image;
            }
            if f.next == d.next {
                f.next = l.next_image;
            }
            f
        })
        .facts(facts)
        .edits(when(
            move || edit_target.filled(),
            move || edit_target.place(),
        ))
        .slot_nodes(move || {
            Nodes::of([
                ("icon", Some(icon.clone())),
                ("lead", many().then(|| lead.clone())),
                ("tools", Some(tools.clone())),
                (
                    "zoom",
                    (!failed.get() && (!editing.get() || edited.get().is_some()))
                        .then(|| zoom_node.clone()),
                ),
                ("footer", (many() && !in_titlebar()).then(|| footer.clone())),
            ])
        })
        .child(dynamic(move || {
            if failed.get() {
                media::unsupported(
                    IconName::Image01,
                    move || {
                        props
                            .failed_label
                            .get()
                            .unwrap_or_else(|| (labels().failed)(MediaKind::Image))
                    },
                    move || props.name.get(),
                )
            } else if editing.get() {
                // Its own marks and highlight shown again, per version.
                let at = shown.get();
                untracked(|| editor(at)).into_element()
            } else {
                stage().into_element()
            }
        }))
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_and_keeps_a_point_under_the_fingers() {
        // agentui's fit: never above 1, the smaller of the two ratios.
        assert_eq!(fit_scale(Some(1600.0), Some(1067.0), (800.0, 1000.0)), 0.5);
        assert_eq!(fit_scale(Some(100.0), Some(100.0), (800.0, 600.0)), 1.0);
        assert_eq!(fit_scale(None, Some(10.0), (800.0, 600.0)), 1.0);
        assert_eq!(fit_scale(Some(1e6), Some(1.0), (100.0, 100.0)), 0.01);
        // Centred while smaller: no scroll.
        assert_eq!(keep_under(0.5, 200.0, 300.0, 400.0), 0.0);
        // Twice its place: the middle under a finger at the middle.
        assert_eq!(keep_under(0.5, 200.0, 800.0, 400.0), 200.0);
        // Clamped to what can scroll.
        assert_eq!(keep_under(1.0, 0.0, 800.0, 400.0), 400.0);
        let l = MediaViewerLabels::default();
        assert_eq!((l.version)(2), "Version 2");
        assert_eq!((l.before)("12:01"), "Before 12:01");
        assert_eq!(
            (l.failed)(MediaKind::Audio),
            "This recording cannot be played"
        );
        assert_eq!(
            l.playback(MediaKind::Video, None).failed,
            "This video cannot be played"
        );
    }
}

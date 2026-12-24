//! A media viewer's playback (agentui's `media-viewer.tsx`: `useMedia`,
//! `MediaBar`, `MediaControls`, `VideoView`, `AudioView`), written by hand
//!. The media element
//! is nsh's `video` (a recording too, drawn as nothing: the platform's
//! player plays its sound), its state the signals of [`Media`], read from
//! its load, progress, end and error events as agentui reads the
//! element's. The views return a frame's parts (its content, its status
//! bar's controls, its facts), which `MediaViewer` puts in its
//! `ViewerFrame`.

use std::rc::Rc;

use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, LineHeight, MouseEvent,
    element::{ModalAnimation, ModalPresentation, ResizeMode, modal},
    keymap::When,
    prelude::*,
};

use crate::scroll::scroll;
use crate::{
    components::{viewer_status_button, viewer_tool, viewer_unsupported},
    node::{Node, Nodes},
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        dropdown_menu::{
            DropdownMenuAlign, dropdown_menu, dropdown_menu_radio_group, dropdown_menu_radio_item,
        },
        icon::{IconName, glyph_stroked},
        slider::slider,
    },
};

/// agentui's `formatDuration`: "0:48", "1:02:03"; "0:00" for none.
pub fn format_duration(seconds: f64) -> SharedString {
    if !seconds.is_finite() {
        return "0:00".into();
    }
    let whole = seconds.max(0.0).floor() as u64;
    let (hours, minutes, rest) = (whole / 3600, (whole % 3600) / 60, whole % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}").into()
    } else {
        format!("{minutes}:{rest:02}").into()
    }
}

/// agentui's playback speeds, in the order its button steps through them.
pub const RATES: [f64; 6] = [1.0, 1.25, 1.5, 2.0, 0.5, 0.75];

/// The playback words of agentui's `MediaViewerLabels` (the functions as
/// text a caller formats: `position`, `speed`).
#[derive(Clone)]
pub struct PlaybackLabels {
    /// agentui's `play`.
    pub play: SharedString,
    /// Its `pause`.
    pub pause: SharedString,
    /// Its `mute`.
    pub mute: SharedString,
    /// Its `unmute`.
    pub unmute: SharedString,
    /// Its `fullScreen`.
    pub full_screen: SharedString,
    /// Its `seek`: the seek bar's name.
    pub seek: SharedString,
    /// "0:12 of 0:48".
    pub position: PositionLabel,
    /// "Speed 1×".
    pub speed: std::rc::Rc<dyn Fn(f64) -> SharedString>,
    /// Its `loop`.
    pub r#loop: SharedString,
    /// Its `copyTranscript`.
    pub copy_transcript: SharedString,
    /// Its `copied`.
    pub copied: SharedString,
    /// Its `copyFailed`.
    pub copy_failed: SharedString,
    /// Its `transcript`: the transcript's name.
    pub transcript: SharedString,
    /// What is said when it cannot be played.
    pub failed: SharedString,
}

impl PlaybackLabels {
    /// agentui's defaults for a video (`video`) or a recording.
    pub fn agentui(video: bool) -> Self {
        Self {
            play: "Play".into(),
            pause: "Pause".into(),
            mute: "Mute".into(),
            unmute: "Unmute".into(),
            full_screen: "Full screen".into(),
            seek: "Seek".into(),
            position: std::rc::Rc::new(|c, d| format!("{c} of {d}").into()),
            speed: std::rc::Rc::new(|r| format!("Speed {}×", number_text(r)).into()),
            r#loop: "Loop".into(),
            copy_transcript: "Copy transcript".into(),
            copied: "Copied".into(),
            copy_failed: "Could not copy".into(),
            transcript: "Transcript".into(),
            failed: if video {
                "This video cannot be played".into()
            } else {
                "This recording cannot be played".into()
            },
        }
    }
}

/// A number as JS writes it: 1, 1.25.
pub fn number_text(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// agentui's `position` label: where it is of its length ("0:12 of 0:48").
pub type PositionLabel = std::rc::Rc<dyn Fn(&str, &str) -> SharedString>;

/// The app's own copy of a transcript (agentui's `onCopyTranscript`): the
/// answer it gives (crate::answer), `Ok` once it has copied. agentui says
/// "Copied" after the handler returns; a handler that throws leaves it
/// saying "Copy transcript".
pub type CopyTranscript = std::rc::Rc<dyn Fn(SharedString) -> crate::answer::Replied<()>>;

/// A captions track of a video (agentui's `captions` item).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MediaCaptions {
    /// Its WebVTT address (`data:text/vtt,...`, `data:text/vtt;base64,...`, or local path).
    pub src: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Its language.
    pub language: SharedString,
}

/// A parsed WebVTT cue.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionCue {
    /// When the cue starts, in seconds.
    pub start: f64,
    /// When the cue ends, in seconds.
    pub end: f64,
    /// Plain cue text (WebVTT inline tags stripped, line breaks kept).
    pub text: SharedString,
}

fn parse_vtt_time(raw: &str) -> Option<f64> {
    let raw = raw.trim().replace(',', ".");
    let parts: Vec<&str> = raw.split(':').collect();
    match parts.as_slice() {
        [m, s] => {
            let mins: f64 = m.parse().ok()?;
            let secs: f64 = s.parse().ok()?;
            Some(mins * 60.0 + secs)
        }
        [h, m, s] => {
            let hours: f64 = h.parse().ok()?;
            let mins: f64 = m.parse().ok()?;
            let secs: f64 = s.parse().ok()?;
            Some(hours * 3600.0 + mins * 60.0 + secs)
        }
        _ => None,
    }
}

fn strip_vtt_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Parses a WebVTT document into timed caption cues.
pub fn parse_webvtt(source: &str) -> Vec<CaptionCue> {
    let cleaned = source.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut cues = Vec::new();
    for block in cleaned.split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.trim().is_empty())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let first = lines[0].trim();
        if first.starts_with("WEBVTT")
            || first.starts_with("NOTE")
            || first.starts_with("STYLE")
            || first.starts_with("REGION")
        {
            continue;
        }
        let (timing_idx, timing) = if lines[0].contains("-->") {
            (0, lines[0])
        } else if lines.len() > 1 && lines[1].contains("-->") {
            (1, lines[1])
        } else {
            continue;
        };
        let Some((left, right)) = timing.split_once("-->") else {
            continue;
        };
        let Some(start) = parse_vtt_time(left) else {
            continue;
        };
        let end_tok = right.split_whitespace().next().unwrap_or("");
        let Some(end) = parse_vtt_time(end_tok) else {
            continue;
        };
        if end <= start {
            continue;
        }
        let body = lines[timing_idx + 1..]
            .iter()
            .map(|l| strip_vtt_tags(l.trim()))
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if !body.is_empty() {
            cues.push(CaptionCue {
                start,
                end,
                text: body.into(),
            });
        }
    }
    cues
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
        {
            out.push(val);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Loads WebVTT cues from a `data:` URI (base64 or percent-encoded) or local file path.
pub fn load_webvtt(src: &str) -> Vec<CaptionCue> {
    let src = src.trim();
    if src.is_empty() {
        return Vec::new();
    }
    if src.starts_with("data:") {
        if let Ok((_, bytes)) = nsh_core::image::decode_data_uri(src)
            && let Ok(text) = std::str::from_utf8(&bytes)
        {
            return parse_webvtt(text);
        }
        if let Some((_, body)) = src.split_once(',') {
            return parse_webvtt(&percent_decode(body));
        }
        return Vec::new();
    }
    let path = src.strip_prefix("file://").unwrap_or(src);
    if !path.starts_with("http://")
        && !path.starts_with("https://")
        && let Ok(content) = std::fs::read_to_string(path)
    {
        return parse_webvtt(&content);
    }
    Vec::new()
}

/// The active caption text at playback position `at` (seconds).
pub fn active_caption(cues: &[CaptionCue], at: f64) -> Option<SharedString> {
    let mut active: Vec<&str> = Vec::new();
    for cue in cues {
        if cue.start <= at && at < cue.end {
            active.push(&cue.text);
        }
    }
    if active.is_empty() {
        None
    } else {
        Some(active.join("\n").into())
    }
}

/// Overlay displaying timed WebVTT captions over a video stage, synced to
/// `media.current` and `media.caption_track`. Supports `data:` URIs, local
/// file paths, and remote `http(s)://` / `asset:/` WebVTT URLs fetched
/// asynchronously via `nsh_core::prelude::fetch`. Renders nothing when
/// captions are off (`caption_track == None`) or no cue matches.
pub fn captions_overlay(
    media: Media,
    tracks: impl Fn() -> Vec<MediaCaptions> + Copy + 'static,
    bottom: f32,
) -> AnyElement {
    let remote_cues = signal(None::<(SharedString, Vec<CaptionCue>)>);
    let active_src = computed(move || {
        let idx = media.caption_track.get()?;
        let list = tracks();
        list.get(idx).map(|t| t.src.clone())
    });
    effect(move || {
        let Some(src) = active_src.get() else {
            return;
        };
        let trimmed = src.trim();
        if !(trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("asset:/"))
        {
            return;
        }
        let already = remote_cues.with_untracked(|c| c.as_ref().is_some_and(|(u, _)| *u == src));
        if already {
            return;
        }
        let url = src.clone();
        spawn(async move {
            let parsed = match fetch(url.as_str()).await {
                Ok(resp) if resp.ok() => parse_webvtt(&resp.text()),
                _ => Vec::new(),
            };
            if active_src.get_untracked().as_ref() == Some(&url) {
                remote_cues.set(Some((url, parsed)));
            }
        });
    });
    let cues = computed(move || {
        let Some(src) = active_src.get() else {
            return Vec::new();
        };
        let trimmed = src.trim();
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("asset:/")
        {
            return remote_cues.with(|c| {
                c.as_ref()
                    .filter(|(u, _)| *u == src)
                    .map(|(_, list)| list.clone())
                    .unwrap_or_default()
            });
        }
        load_webvtt(&src)
    });
    let shown = computed(move || cues.with(|c| active_caption(c, media.current.get())));
    when(
        move || shown.with(Option::is_some),
        move || {
            view()
                .test_id("media-captions")
                .absolute()
                .left_4()
                .right_4()
                .bottom(px(bottom))
                .items_center()
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .max_w(relative(0.9))
                        .rounded(px(number::radius_md()))
                        .px_2p5()
                        .py_1()
                        .bg(Hsla::black().opacity(0.75))
                        .child(
                            text(move || shown.get().unwrap_or_default())
                                .text_center()
                                .style_with(|s| {
                                    s.text_color(Hsla::white())
                                        .text_size(px(number::text_sm()))
                                        .line_height(LineHeight::Points(px(number::leading_sm())))
                                }),
                        ),
                )
        },
    )
    .into_element()
}

/// A line of a transcript (agentui's `TranscriptCue`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TranscriptCue {
    /// When it starts, in seconds.
    pub start: f64,
    /// What is said.
    pub text: SharedString,
}

/// A media element's state and what changes it (agentui's `useMedia`).
#[derive(Clone, Copy)]
pub struct Media {
    /// Playing.
    pub playing: Signal<bool>,
    /// Where it is, in seconds.
    pub current: Signal<f64>,
    /// Its length; NaN until it is known.
    pub duration: Signal<f64>,
    /// Without sound.
    pub muted: Signal<bool>,
    /// Its speed.
    pub rate: Signal<f64>,
    /// Starting over at its end.
    pub looped: Signal<bool>,
    /// It could not be played.
    pub failed: Signal<bool>,
    /// Its picture's width in pixels (a video's).
    pub width: Signal<f64>,
    /// Its picture's height in pixels.
    pub height: Signal<f64>,
    /// The element, for seeking.
    pub player: ElementRef,
    /// The last place asked for (a player that is no element, nsh's
    /// `AudioPlayer`, seeks there: [`audio_player_for`]).
    pub sought: Signal<Option<f64>>,
    /// Selected captions track index (`None` = captions off; defaults to `Some(0)`).
    pub caption_track: Signal<Option<usize>>,
}

impl Media {
    /// Paused at the start, its length unknown.
    pub fn new() -> Self {
        Self {
            playing: signal(false),
            current: signal(0.0),
            duration: signal(f64::NAN),
            muted: signal(false),
            rate: signal(1.0),
            looped: signal(false),
            failed: signal(false),
            width: signal(0.0),
            height: signal(0.0),
            player: element_ref(),
            sought: signal(None),
            caption_track: signal(Some(0)),
        }
    }

    /// Its length if known, else `hint` (agentui's MediaBar `duration`).
    pub fn length(self, hint: Option<f64>) -> f64 {
        let d = self.duration.get();
        if d.is_finite() {
            d
        } else {
            hint.unwrap_or(0.0)
        }
    }

    /// Plays or pauses.
    pub fn toggle(self) {
        self.playing.update(|p| *p = !*p);
    }

    /// Goes to `seconds`, within its length (`end`: its known length).
    pub fn seek(self, seconds: f64, end: f64) {
        let end = if end > 0.0 { end } else { seconds };
        let to = seconds.min(end).max(0.0);
        self.current.set(to);
        self.player.seek(to);
        self.sought.set(Some(to));
    }

    /// Mutes or unmutes.
    pub fn mute(self) {
        self.muted.update(|m| *m = !*m);
    }

    /// The next of agentui's speeds.
    pub fn next_rate(self) {
        let now = self.rate.get_untracked();
        let at = RATES.iter().position(|r| *r == now).map_or(0, |i| i + 1);
        self.rate.set(RATES[at % RATES.len()]);
    }

    /// Loops or not.
    pub fn toggle_loop(self) {
        self.looped.update(|l| *l = !*l);
    }

    /// The element: nsh's video, its state bound to these signals and its
    /// events read into them.
    pub fn element(self, src: impl Fn() -> SharedString + 'static) -> Video {
        video(move || src().to_string())
            .element_ref(&self.player)
            .controls(false)
            .paused(move || !self.playing.get())
            .muted(move || self.muted.get())
            .rate(move || self.rate.get() as f32)
            .repeat(move || self.looped.get())
            .on_load(move |i: &VideoInfo| {
                self.duration.set(f64::from(i.duration));
                self.width.set(f64::from(i.size.width.0));
                self.height.set(f64::from(i.size.height.0));
                self.failed.set(false);
            })
            .on_progress(move |p: &VideoProgress| {
                self.current.set(f64::from(p.current_time));
                if p.duration.is_finite() && p.duration > 0.0 {
                    self.duration.set(f64::from(p.duration));
                }
            })
            .on_end(move || {
                if !self.looped.get_untracked() {
                    self.playing.set(false);
                }
            })
            .on_error(move |_: &str| self.failed.set(true))
    }
}

impl Default for Media {
    fn default() -> Self {
        Self::new()
    }
}

fn icon(name: IconName, side: f32) -> impl IntoElement {
    glyph_stroked(move || name, None, "2").size(px(side))
}

/// Space (and K) plays and pauses, the arrows go 5 seconds back or on,
/// while `focused` (agentui's `mediaKeys`); with `ends`, Home and End go
/// to the start and the end (agentui's waveform).
pub fn bind_keys(media: Media, focused: Signal<bool>, hint: Option<f64>, ends: bool) {
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(move || {
            let keys = KeyOptions::default();
            let end = move || media.length(hint);
            on_key_with("space", keys, move |_| media.toggle());
            on_key_with("k", keys, move |_| media.toggle());
            for (k, by) in [("left", -5.0), ("right", 5.0)] {
                on_key_with(k, keys, move |_| {
                    media.seek(media.current.get_untracked() + by, end())
                });
            }
            if ends {
                for (k, by) in [("down", -5.0), ("up", 5.0)] {
                    on_key_with(k, keys, move |_| {
                        media.seek(media.current.get_untracked() + by, end())
                    });
                }
                on_key_with("home", keys, move |_| media.seek(0.0, end()));
                on_key_with("end", keys, move |_| media.seek(end(), end()));
            }
        });
    });
}

/// How a [`media_bar_with`] looks: agentui's `variant` and its place.
#[derive(Clone, Copy)]
pub struct MediaBarLook {
    /// agentui's `variant="inline"`: a row of the content, the play button
    /// filled and round; else over the picture, the dark theme's colours.
    pub inline: bool,
    /// Over the picture: its inset from the sides and the bottom (agentui's
    /// `inset-x-3 bottom-3`, a gallery's `inset-x-2 bottom-2`).
    pub inset: f32,
    /// Its height (`h-10`; a gallery's `h-9`).
    pub height: f32,
    /// Its automation id (port-only).
    pub test_id: &'static str,
}

impl MediaBarLook {
    /// A viewer's bar: over the picture, `inset-x-3 bottom-3 h-10`.
    pub const VIEWER: Self = Self {
        inline: false,
        inset: 12.0,
        height: 40.0,
        test_id: "media-bar",
    };
}

/// Optional video controls for [`media_bar_with_extras`]: full screen
/// toggle, hover seek preview, and multi-track captions picker.
#[derive(Clone, Default)]
pub struct MediaBarExtras {
    /// Pressed on the Full screen button (agentui's `onFullScreen`).
    pub on_full_screen: Option<Rc<dyn Fn()>>,
    /// Source for the floating seek-bar hover frame preview (`SeekPreview`).
    pub preview_src: Option<Rc<dyn Fn() -> SharedString>>,
    /// Available captions tracks for the multi-track captions picker.
    pub captions: Option<Rc<dyn Fn() -> Vec<MediaCaptions>>>,
}

/// agentui's `MediaBar`, over a video: play, where it is, a seek bar,
/// sound; the dark theme's colours on translucent black.
pub fn media_bar(
    media: Media,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    hint: Option<f64>,
) -> AnyElement {
    media_bar_with_extras(
        media,
        labels,
        hint,
        MediaBarLook::VIEWER,
        MediaBarExtras::default(),
    )
}

/// agentui's `MediaBar` of either variant (`look`): play, where it is, a
/// seek bar, sound.
pub fn media_bar_with(
    media: Media,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    hint: Option<f64>,
    look: MediaBarLook,
) -> AnyElement {
    media_bar_with_extras(media, labels, hint, look, MediaBarExtras::default())
}

/// agentui's `MediaBar` with optional full screen button and seek-bar frame preview.
pub fn media_bar_with_extras(
    media: Media,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    hint: Option<f64>,
    look: MediaBarLook,
    extras: MediaBarExtras,
) -> AnyElement {
    let length = move || media.length(hint);
    let hover = signal(None::<f64>);
    let seek_width = stored(0.0f32);
    let has_preview = extras.preview_src.is_some();
    let preview_src = extras.preview_src;
    let on_full_screen = extras.on_full_screen;
    let captions = extras.captions;
    let bar = view()
        .test_id(look.test_id)
        .h(px(look.height))
        .flex_row()
        .items_center()
        .gap_1()
        .tabular_nums();
    let bar = if look.inline {
        bar.style_with(|s| {
            s.text_color(color::muted_foreground())
                .text_size(px(number::text_2xs()))
                .line_height(LineHeight::Points(px(number::leading_2xs())))
        })
    } else {
        bar.absolute()
            .left(px(look.inset))
            .right(px(look.inset))
            .bottom(px(look.inset))
            .px_2()
            .rounded_xl()
            .style_with(|s| {
                s.bg(Hsla::black().opacity(0.7))
                    .ring(px(1.0))
                    .ring_color(|| Hsla::white().opacity(0.1))
                    .text_color(color::foreground().dark)
                    .text_size(px(number::text_2xs()))
                    .line_height(LineHeight::Points(px(number::leading_2xs())))
            })
    };
    let seek_wrap = view()
        .relative()
        .mx_2()
        .flex_1()
        .items_center()
        .flex_row()
        .on_layout(move |b: &Bounds<Points>| {
            seek_width.replace(b.size.width.0);
        })
        .on_mouse_move(move |e: &MouseEvent| {
            if !has_preview {
                return;
            }
            let w = seek_width.get();
            if w > 0.0 {
                let mut f = f64::from((e.position.x.0 / w).clamp(0.0, 1.0));
                if nsh_core::element::layout_rtl() {
                    f = 1.0 - f;
                }
                hover.set(Some(f));
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            if has_preview {
                hover.set(None);
            }
        })
        .child(
            slider()
                .flex_1()
                .test_id("media-seek")
                .accessibility_label(move || Some(labels().seek))
                .min(0.0)
                .max(move || {
                    let l = length();
                    if l > 0.0 { l } else { 1.0 }
                })
                .step(0.1)
                .value(move || Some(vec![media.current.get()]))
                .on_value_change(move |v: &Vec<f64>| {
                    if let Some(&to) = v.first() {
                        media.seek(to, length())
                    }
                }),
        )
        .child(when(
            move || has_preview && hover.get().is_some() && length() > 0.0,
            move || {
                let preview_ref = element_ref();
                let psrc = preview_src.clone();
                effect(move || {
                    if let Some(f) = hover.get() {
                        let d = length();
                        if d > 0.0 {
                            preview_ref.seek(f * d);
                        }
                    }
                });
                view()
                    .test_id("media-bar-preview")
                    .accessible(false)
                    .pointer_events(PointerEvents::None)
                    .absolute()
                    .bottom(px(16.0))
                    .w(px(96.0))
                    .overflow_hidden()
                    .rounded(px(number::radius_md()))
                    .bg(Hsla::black())
                    .ring(px(1.0))
                    .ring_color(|| Hsla::white().opacity(0.15))
                    .style_with(move |s| {
                        let f = hover.get().unwrap_or(0.0) as f32;
                        let w = seek_width.get();
                        let x = if w > 0.0 {
                            (f * w - 48.0).clamp(0.0, (w - 96.0).max(0.0))
                        } else {
                            0.0
                        };
                        s.left(px(x))
                    })
                    .child(
                        video(move || psrc.as_ref().map(|f| f().to_string()).unwrap_or_default())
                            .element_ref(&preview_ref)
                            .controls(false)
                            .paused(true)
                            .muted(true)
                            .aspect_ratio(16.0 / 9.0)
                            .w_full()
                            .object_fit(ResizeMode::Cover),
                    )
                    .child(
                        text(move || {
                            let f = hover.get().unwrap_or(0.0);
                            format_duration(f * length())
                        })
                        .text_center()
                        .style_with(|s| {
                            s.text_color(Hsla::white())
                                .text_size(px(number::text_2xs()))
                                .line_height(LineHeight::Points(px(16.0)))
                        }),
                    )
            },
        ));
    bar.child(
        button()
            .variant(if look.inline {
                ButtonVariant::Default
            } else {
                ButtonVariant::Ghost
            })
            .size(ButtonSize::IconSm)
            .accessibility_label(move || {
                let l = labels();
                Some(if media.playing.get() { l.pause } else { l.play })
            })
            .on_press(move || media.toggle())
            .style_with(move |s| {
                if look.inline {
                    s.me_1().rounded_full()
                } else {
                    s
                }
            })
            .child(dynamic(move || {
                icon(
                    if media.playing.get() {
                        IconName::Pause
                    } else {
                        IconName::Play
                    },
                    16.0,
                )
                .into_element()
            })),
    )
    .child(text(move || format_duration(media.current.get())))
    .child(seek_wrap)
    .child(text(move || format_duration(length())))
    .child(
        viewer_tool()
            .label(move || {
                let l = labels();
                if media.muted.get() { l.unmute } else { l.mute }
            })
            .on_press(move || media.mute())
            .child(dynamic(move || {
                icon(
                    if media.muted.get() {
                        IconName::VolumeMute02
                    } else {
                        IconName::VolumeHigh
                    },
                    16.0,
                )
                .into_element()
            })),
    )
    .child(captions.map(|tracks_fn| {
        let tracks_check = tracks_fn.clone();
        let tracks_menu = tracks_fn;
        when(
            move || !(tracks_check)().is_empty(),
            move || {
                let tracks_items = tracks_menu.clone();
                dropdown_menu()
                    .align(DropdownMenuAlign::End)
                    .trigger(
                        viewer_tool()
                            .test_id("media-captions-button")
                            .label("Captions")
                            .pressed(move || Some(media.caption_track.get().is_some()))
                            .child(text("CC").style_with(|s| {
                                s.text_size(px(number::text_2xs()))
                                    .font_weight(FontWeight::MEDIUM)
                            })),
                    )
                    .child(
                        dropdown_menu_radio_group()
                            .value(move || {
                                Some(match media.caption_track.get() {
                                    None => SharedString::from("off"),
                                    Some(i) => SharedString::from(i.to_string()),
                                })
                            })
                            .on_value_change(move |v: &SharedString| {
                                if v.as_str() == "off" {
                                    media.caption_track.set(None);
                                } else if let Ok(i) = v.as_str().parse::<usize>() {
                                    media.caption_track.set(Some(i));
                                }
                            })
                            .child(dropdown_menu_radio_item().value("off").child(text("Off")))
                            .child(each(
                                move || {
                                    (tracks_items)().into_iter().enumerate().collect::<Vec<_>>()
                                },
                                |(i, _): &(usize, MediaCaptions)| *i,
                                move |entry, _| {
                                    let idx = entry.with_untracked(|(i, _)| *i);
                                    dropdown_menu_radio_item()
                                        .value(SharedString::from(idx.to_string()))
                                        .child(text(move || {
                                            entry.with(|(_, t)| {
                                                if !t.label.is_empty() {
                                                    t.label.clone()
                                                } else if !t.language.is_empty() {
                                                    t.language.clone()
                                                } else {
                                                    SharedString::from(format!("Track {}", idx + 1))
                                                }
                                            })
                                        }))
                                },
                            )),
                    )
            },
        )
    }))
    .child(on_full_screen.map(|fs| {
        viewer_tool()
            .label(move || labels().full_screen)
            .on_press(move || (fs)())
            .child(icon(IconName::FullScreen, 16.0))
    }))
    .into_element()
}

/// Plays `src` with nsh's `AudioPlayer` (the platform's player of long
/// audio, agentui's `<audio>`), its state bound to `media` as
/// [`Media::element`] binds a video's: playing, muted, speed and loop drive
/// it, its load, progress, end and failure are read into the signals, and
/// a [`Media::seek`] moves it. `preload` loads its length before it plays
/// (agentui's `preload="metadata"`). `on_progress` is told each position.
/// A new `src` makes a new player; the old one is closed.
pub fn audio_player_for(
    media: Media,
    src: impl Fn() -> Option<SharedString> + 'static,
    preload: bool,
    on_progress: impl Fn(f64, f64) + Copy + 'static,
    on_end: impl Fn() + Copy + 'static,
) {
    use nsh_core::audio::{AudioEvent, PlayerSettings};
    use std::{cell::RefCell, rc::Rc};
    effect(move || {
        let Some(src) = src().filter(|s| !s.is_empty()) else {
            return;
        };
        untracked(move || {
            let settings = move || {
                let mut s = PlayerSettings::default();
                s.volume = if media.muted.get() { 0.0 } else { 1.0 };
                s.rate = media.rate.get() as f32;
                s.looped = media.looped.get();
                s
            };
            let player = Rc::new(RefCell::new(audio_player(&src, untracked(settings))));
            media.failed.set(false);
            if preload {
                player.borrow().preload();
            }
            let events = player.clone();
            spawn(async move {
                loop {
                    let next = std::future::poll_fn(|cx| events.borrow_mut().poll_next(cx)).await;
                    let Some(event) = next else { break };
                    match event {
                        AudioEvent::Load { duration: Some(d) } => {
                            media.duration.set(d.as_secs_f64());
                        }
                        AudioEvent::Progress { position, duration } => {
                            let at = position.as_secs_f64();
                            media.current.set(at);
                            if let Some(d) = duration {
                                media.duration.set(d.as_secs_f64());
                            }
                            on_progress(at, media.duration.get_untracked());
                        }
                        AudioEvent::Ended => {
                            media.playing.set(false);
                            on_end();
                        }
                        AudioEvent::Failed { .. } => {
                            media.failed.set(true);
                            media.playing.set(false);
                        }
                        _ => {}
                    }
                }
            });
            let driven = player.clone();
            effect(move || {
                if media.playing.get() {
                    driven.borrow().play();
                } else {
                    driven.borrow().pause();
                }
            });
            let set = player.clone();
            effect(move || set.borrow().set_settings(settings()));
            let seek = player.clone();
            effect(move || {
                if let Some(to) = media.sought.get() {
                    seek.borrow()
                        .seek(std::time::Duration::from_secs_f64(to.max(0.0)));
                }
            });
            cleanup(move || player.borrow().close());
        });
    });
}

/// agentui's `MediaControls`: speed and loop at the start of the status
/// bar, and `more` after them.
pub fn media_controls(
    media: Media,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    more: Node,
) -> Node {
    Node::new(move || {
        let more = more.clone();
        [
            viewer_status_button()
                .accessibility_label(move || Some((labels().speed)(media.rate.get())))
                .on_press(move || media.next_rate())
                .min_w_8()
                .tabular_nums()
                .child(text(move || format!("{}×", number_text(media.rate.get()))))
                .into_element(),
            viewer_tool()
                .label(move || labels().r#loop)
                .pressed(move || Some(media.looped.get()))
                .on_press(move || media.toggle_loop())
                .child(icon(IconName::Repeat, 16.0))
                .into_element(),
            more.place(),
        ]
    })
}

/// agentui's facts of a video: its size and length, then the app's.
pub fn video_facts(
    media: Media,
    hint: Option<f64>,
    details: Vec<SharedString>,
) -> Vec<SharedString> {
    let mut facts = Vec::new();
    if media.width.get() > 0.0 {
        facts.push(format!("{} × {}", media.width.get(), media.height.get()).into());
    }
    let d = media.length(hint);
    if d > 0.0 {
        facts.push(format_duration(d));
    }
    facts.extend(details);
    facts
}

/// agentui's facts of a recording: its length, then the app's.
pub fn audio_facts(
    media: Media,
    hint: Option<f64>,
    details: Vec<SharedString>,
) -> Vec<SharedString> {
    let d = media.length(hint);
    std::iter::once(d)
        .filter(|d| *d > 0.0)
        .map(format_duration)
        .chain(details)
        .collect()
}

/// It cannot be played: agentui's ViewerUnsupported with the kind's icon.
pub fn unsupported(
    kind: IconName,
    title: impl Fn() -> SharedString + 'static,
    name: impl Fn() -> SharedString + 'static,
) -> AnyElement {
    let title = std::rc::Rc::new(title);
    let name = std::rc::Rc::new(name);
    viewer_unsupported()
        .slot_nodes(Nodes::of([
            ("icon", Some(Node::new(move || icon(kind, 16.0)))),
            (
                "title",
                Some(Node::new({
                    let title = title.clone();
                    move || {
                        text({
                            let title = title.clone();
                            move || title()
                        })
                    }
                })),
            ),
            (
                "description",
                Some(Node::new({
                    let name = name.clone();
                    move || {
                        text({
                            let name = name.clone();
                            move || name()
                        })
                    }
                })),
            ),
        ]))
        .into_element()
}

/// Full-screen video modal (nsh's `ModalPresentation::FullScreen`),
/// sharing `media` state, captions, keyboard playback keys, and Escape to
/// exit.
#[allow(clippy::too_many_arguments)]
pub fn video_fullscreen_modal(
    open: Signal<bool>,
    media: Media,
    src: Rc<dyn Fn() -> SharedString>,
    poster: Rc<dyn Fn() -> Option<SharedString>>,
    captions: impl Fn() -> Vec<MediaCaptions> + Copy + 'static,
    name: impl Fn() -> SharedString + Copy + 'static,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    hint: Option<f64>,
    with_preview: bool,
) -> AnyElement {
    when(
        move || open.get(),
        move || {
            let fs_focused = signal(true);
            bind_keys(media, fs_focused, hint, false);
            effect(move || {
                if !open.get() {
                    return;
                }
                untracked(|| {
                    on_key_with(
                        "escape",
                        KeyOptions {
                            when: When::Always,
                            ..KeyOptions::default()
                        },
                        move |_| open.set(false),
                    );
                });
            });
            let fs_stage = element_ref();
            let src_el = src.clone();
            let src_prev = src.clone();
            let poster_el = poster.clone();
            modal()
                .presentation(ModalPresentation::FullScreen)
                .animation(ModalAnimation::Fade)
                .on_cancel(move || open.set(false))
                .on_close(move || open.set(false))
                .child(
                    view()
                        .test_id("media-fullscreen")
                        .element_ref(&fs_stage)
                        .relative()
                        .size_full()
                        .items_center()
                        .justify_center()
                        .role(AccessibilityRole::Group)
                        .label(name)
                        .focusable(true)
                        .outline_none()
                        .bg(Hsla::black())
                        .on_focus(move || fs_focused.set(true))
                        .on_blur(move || fs_focused.set(false))
                        .on_layout(move |_: &Bounds<Points>| {
                            fs_stage.focus();
                            let at = media.current.get_untracked();
                            if at > 0.0 {
                                media.player.seek(at);
                            }
                        })
                        .on_press(move || media.toggle())
                        .child(
                            media
                                .element(move || (src_el)())
                                .poster(move || {
                                    (poster_el)().map(|p| p.to_string()).unwrap_or_default()
                                })
                                .size_full()
                                .object_fit(ResizeMode::Contain)
                                .pointer_events(PointerEvents::None),
                        )
                        .child(captions_overlay(media, captions, 64.0))
                        .child(media_bar_with_extras(
                            media,
                            labels,
                            hint,
                            MediaBarLook::VIEWER,
                            MediaBarExtras {
                                on_full_screen: Some(Rc::new(move || open.set(false))),
                                preview_src: with_preview.then_some(src_prev),
                                captions: Some(Rc::new(captions)),
                            },
                        )),
                )
        },
    )
    .into_element()
}

/// agentui's `VideoView`'s content: on black, focusable, its captions,
/// seek-bar preview, full screen modal, and controls over it.
#[allow(clippy::too_many_arguments)]
pub fn video_stage(
    media: Media,
    src: impl Fn() -> SharedString + 'static,
    poster: impl Fn() -> Option<SharedString> + 'static,
    captions: impl Fn() -> Vec<MediaCaptions> + Copy + 'static,
    name: impl Fn() -> SharedString + Copy + 'static,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    hint: Option<f64>,
) -> AnyElement {
    let focused = signal(false);
    bind_keys(media, focused, hint, false);
    let stage = element_ref();
    let full_screen = signal(false);
    let src: Rc<dyn Fn() -> SharedString> = Rc::new(src);
    let poster: Rc<dyn Fn() -> Option<SharedString>> = Rc::new(poster);
    let src_inline = src.clone();
    let src_preview = src.clone();
    let poster_inline = poster.clone();
    view()
        .test_id("media-playback")
        .element_ref(&stage)
        .relative()
        .min_h_0()
        .flex_1()
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Group)
        .label(name)
        .focusable(true)
        .outline_none()
        .bg(Hsla::black())
        .focus_visible(crate::style::focus_ring_only)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || stage.focus())
        .child(when(
            move || !full_screen.get(),
            move || {
                let src_inline = src_inline.clone();
                let poster_inline = poster_inline.clone();
                media
                    .element(move || (src_inline)())
                    .poster(move || (poster_inline)().map(|p| p.to_string()).unwrap_or_default())
                    .size_full()
                    .object_fit(ResizeMode::Contain)
                    .pointer_events(PointerEvents::None)
            },
        ))
        .child(captions_overlay(media, captions, 64.0))
        .child(media_bar_with_extras(
            media,
            labels,
            hint,
            MediaBarLook::VIEWER,
            MediaBarExtras {
                on_full_screen: Some(Rc::new(move || full_screen.set(true))),
                preview_src: Some(src_preview),
                captions: Some(Rc::new(captions)),
            },
        ))
        .child(video_fullscreen_modal(
            full_screen,
            media,
            src,
            poster,
            captions,
            name,
            labels,
            hint,
            true,
        ))
        .into_element()
}

/// agentui's `AudioView`'s content: its title, a waveform to seek on and
/// its transcript, the line being said lit.
#[allow(clippy::too_many_arguments)]
pub fn audio_body(
    media: Media,
    src: impl Fn() -> SharedString + 'static,
    title: impl Fn() -> SharedString + 'static,
    description: impl Fn() -> Option<SharedString> + Copy + 'static,
    peaks: impl Fn() -> Vec<f64> + Copy + 'static,
    transcript: impl Fn() -> Vec<TranscriptCue> + Copy + 'static,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    hint: Option<f64>,
) -> AnyElement {
    let length = move || media.length(hint);
    let progress = move || {
        let d = length();
        if d > 0.0 {
            media.current.get() / d
        } else {
            0.0
        }
    };
    let now = computed(move || {
        let at = media.current.get();
        transcript().iter().rposition(|c| c.start <= at)
    });
    let focused = signal(false);
    bind_keys(media, focused, hint, true);
    let wave = element_ref();
    let width = stored(0.0f32);
    let from = stored(0.0f32);
    let seek_at = move |x: f32| {
        let w = width.get();
        if w > 0.0 {
            let f = f64::from((x / w).clamp(0.0, 1.0));
            media.seek(f * length(), length());
        }
    };
    let action = |name: &str| AccessibilityActionDef {
        name: name.into(),
        label: None,
    };
    view()
        .flex_col()
        .min_h_0()
        .flex_1()
        // Its sound: an element of no size.
        .child(
            media
                .element(src)
                .absolute()
                .size_0()
                .opacity(0.0)
                .pointer_events(PointerEvents::None),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .px_6()
                .pt_6()
                .pb_4()
                .child(
                    button()
                        .size(ButtonSize::IconLg)
                        .size_11()
                        .rounded_full()
                        .accessibility_label(move || {
                            let l = labels();
                            Some(if media.playing.get() { l.pause } else { l.play })
                        })
                        .on_press(move || media.toggle())
                        .child(dynamic(move || {
                            icon(
                                if media.playing.get() {
                                    IconName::Pause
                                } else {
                                    IconName::Play
                                },
                                20.0,
                            )
                            .into_element()
                        })),
                )
                .child(
                    view()
                        .min_w_0()
                        .child(
                            text(title)
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_size(px(number::text_sm()))
                                        .line_height(LineHeight::Points(px(number::leading_sm())))
                                }),
                        )
                        .child(when(
                            move || description().is_some(),
                            move || {
                                text(move || description().unwrap_or_default())
                                    .truncate()
                                    .style_with(|s| {
                                        s.text_size(px(number::text_xs()))
                                            .line_height(LineHeight::Points(px(
                                                number::leading_xs(),
                                            )))
                                            .text_color(color::muted_foreground())
                                    })
                            },
                        )),
                ),
        )
        .child(
            view()
                .test_id("media-viewer-waveform")
                .element_ref(&wave)
                .mx_6()
                .h_14()
                .flex_row()
                .items_center()
                .gap_0p5()
                .rounded_sm()
                .focusable(true)
                .outline_none()
                .focus_visible(crate::style::focus_ring_only)
                .accessible(true)
                .role(AccessibilityRole::Adjustable)
                .label(move || labels().seek)
                .accessibility_value(move || {
                    let (c, d) = (media.current.get(), length());
                    Some(AccessibilityValue {
                        min: Some(0.0),
                        max: Some(d.round() as f32),
                        now: Some(c.round() as f32),
                        text: Some(
                            (labels().position)(&format_duration(c), &format_duration(d))
                                .to_string()
                                .into(),
                        ),
                    })
                })
                .accessibility_actions(vec![action("increment"), action("decrement")])
                .on_accessibility_action(move |name: &str| {
                    let by = if name == "increment" { 5.0 } else { -5.0 };
                    media.seek(media.current.get_untracked() + by, length());
                })
                .on_layout(move |b: &Bounds<Points>| {
                    width.replace(b.size.width.0);
                })
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                // A press focuses it, as a browser's pointer down does; the
                // drag is the responder's.
                .on_press(move || wave.focus())
                .claim_touches(TouchClaim::on_start())
                .on_responder_grant(move |e: &ResponderEvent| {
                    wave.focus();
                    from.replace(e.location.x.0 - e.gesture.delta.x.0);
                    seek_at(e.location.x.0);
                })
                .on_responder_move(move |e: &ResponderEvent| {
                    seek_at(from.get() + e.gesture.delta.x.0)
                })
                .child(dynamic(move || {
                    let n = peaks().len();
                    if n == 0 {
                        return view()
                            .relative()
                            .h_1()
                            .flex_1()
                            .overflow_hidden()
                            .rounded_full()
                            .bg(color::border())
                            .child(
                                view()
                                    .absolute()
                                    .top(px(0.0))
                                    .bottom(px(0.0))
                                    .left(px(0.0))
                                    .bg(color::foreground())
                                    .w(move || Length::from(relative(progress() as f32))),
                            )
                            .into_element();
                    }
                    view()
                        .flex_row()
                        .items_center()
                        .gap_0p5()
                        .flex_1()
                        .h_full()
                        .child(each(
                            move || (0..peaks().len()).collect::<Vec<usize>>(),
                            |i: &usize| *i,
                            move |i, _| {
                                let i = i.get_untracked();
                                let played = move || {
                                    let n = peaks().len().max(1) as f64;
                                    (i as f64 + 0.5) / n <= progress()
                                };
                                let lit = computed(played);
                                let peak = move || {
                                    let p = peaks().get(i).copied().unwrap_or(0.0);
                                    Length::from(relative(p.clamp(0.0, 1.0) as f32))
                                };
                                // agentui's `data-played`: a bar played, in the text's colour.
                                dynamic(move || {
                                    let on = lit.get();
                                    view()
                                        .accessible(false)
                                        .flex_1()
                                        .min_h(px(3.0))
                                        .rounded_xs()
                                        .h(peak)
                                        .test_id(if on {
                                            "media-peak-played"
                                        } else {
                                            "media-peak"
                                        })
                                        .bg(if on {
                                            color::foreground()
                                        } else {
                                            color::border()
                                        })
                                })
                            },
                        ))
                        .into_element()
                })),
        )
        .child(
            view()
                .accessible(false)
                .flex_row()
                .justify_between()
                .border_b(px(1.0))
                .px_6()
                .pt_1()
                .pb_4()
                .tabular_nums()
                .style_with(|s| {
                    s.border_color(color::border())
                        .text_color(color::muted_foreground())
                        .text_size(px(number::text_2xs()))
                        .line_height(LineHeight::Points(px(number::leading_2xs())))
                })
                .child(text(move || format_duration(media.current.get())))
                .child(text(move || format_duration(length()))),
        )
        .child(when(
            move || !transcript().is_empty(),
            move || {
                scroll()
                    .test_id("media-viewer-transcript")
                    .role(AccessibilityRole::List)
                    .label(move || labels().transcript)
                    .min_h_0()
                    .flex_1()
                    .p_2()
                    .child(each(
                        move || transcript().into_iter().enumerate().collect::<Vec<_>>(),
                        |(i, _): &(usize, TranscriptCue)| *i,
                        move |cue, _| {
                            let (i, c) = cue.get_untracked();
                            let current = move || now.get() == Some(i);
                            let hovered = signal(false);
                            let start = c.start;
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .label(format!("{} {}", format_duration(c.start), c.text))
                                .accessibility_state(move || AccessibilityState {
                                    selected: current(),
                                    current: current()
                                        .then_some(nsh_core::AccessibilityCurrent::Time),
                                    ..Default::default()
                                })
                                .flex_row()
                                .w_full()
                                .gap_3()
                                .rounded_lg()
                                .px_3()
                                .py_2()
                                .outline_none()
                                .focus_visible(crate::style::focus_ring_only)
                                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                                .on_press(move || media.seek(start, length()))
                                .style_with(move |s| {
                                    let lit = current() || hovered.get();
                                    let s = s
                                        .text_size(px(number::text_2sm()))
                                        .line_height(LineHeight::Points(px(20.0)))
                                        .text_color(if lit {
                                            color::foreground()
                                        } else {
                                            color::muted_foreground()
                                        });
                                    if current() {
                                        s.bg(color::muted())
                                    } else if hovered.get() {
                                        s.bg(color::muted().opacity(0.5))
                                    } else {
                                        s
                                    }
                                })
                                .child(
                                    text(format_duration(c.start))
                                        .w_9()
                                        .flex_shrink_0()
                                        .style_with(move |s| {
                                            // A step darker on a grey row, to read.
                                            let lit = current() || hovered.get();
                                            s.font_family(crate::ui::text::mono_family())
                                                .text_size(px(number::text_2xs()))
                                                .text_color(if lit {
                                                    color::muted_foreground()
                                                } else {
                                                    color::subtle_foreground()
                                                })
                                        }),
                                )
                                .child(text(c.text.clone()))
                        },
                    ))
            },
        ))
        .into_element()
}

/// agentui's transcript copy button (a status button): copies the lines,
/// says "Copied" or "Could not copy" (the clipboard refused) for 1.5
/// seconds, in `copied`. `own` copies through the app's handler (agentui's
/// `onCopyTranscript`): "Copied" once it answers `Ok`, nothing otherwise.
pub fn copy_transcript(
    transcript: impl Fn() -> Vec<TranscriptCue> + Copy + 'static,
    labels: impl Fn() -> PlaybackLabels + Copy + 'static,
    own: Option<CopyTranscript>,
    copied: Signal<Option<bool>>,
) -> Node {
    effect(move || {
        if copied.get().is_none() {
            return;
        }
        let t = set_timeout(std::time::Duration::from_millis(1500), move || {
            copied.set(None)
        });
        cleanup(move || t.cancel());
    });
    let text_of = move || {
        transcript()
            .iter()
            .map(|c| format!("{} {}", format_duration(c.start), c.text))
            .collect::<Vec<_>>()
            .join("\n")
    };
    Node::new(move || {
        let own = own.clone();
        when(
            move || !transcript().is_empty(),
            move || {
                let own = own.clone();
                viewer_status_button()
                    .on_press(move || {
                        let t = text_of();
                        match &own {
                            Some(f) => {
                                let done = f(t.into());
                                spawn(async move {
                                    if done.await.is_ok() {
                                        copied.set(Some(true));
                                    }
                                });
                            }
                            None => {
                                spawn(async move {
                                    let wrote = set_clipboard(t).await;
                                    copied.set(Some(!matches!(wrote, ClipboardWrite::Failed)));
                                });
                            }
                        }
                    })
                    .child(dynamic(move || match copied.get() {
                        Some(true) => icon(IconName::Tick02, 16.0).into_element(),
                        Some(false) => glyph_stroked(|| IconName::CancelCircle, None, "2")
                            .size(px(16.0))
                            .style_with(|s| s.tint_color(color::destructive()))
                            .into_element(),
                        None => icon(IconName::Copy01, 16.0).into_element(),
                    }))
                    .child(text(move || {
                        let l = labels();
                        match copied.get() {
                            Some(true) => l.copied,
                            Some(false) => l.copy_failed,
                            None => l.copy_transcript,
                        }
                    }))
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_as_agentui_writes_them() {
        assert_eq!(format_duration(f64::NAN), "0:00");
        assert_eq!(format_duration(48.9), "0:48");
        assert_eq!(format_duration(3723.0), "1:02:03");
        assert_eq!(format_duration(-3.0), "0:00");
        assert_eq!(number_text(1.25), "1.25");
        assert_eq!(number_text(2.0), "2");
    }

    #[test]
    fn webvtt_cues_parse_timestamps_tags_and_active_ranges() {
        let vtt = "\u{feff}WEBVTT\n\nNOTE ignore this\n\n1\n00:01.500 --> 00:04.000 align:center\n<v Sam>Hello <i>world</i></v>\nSecond line\n\n01:02:03.250 --> 01:02:05.000\nLater cue\n";
        let cues = parse_webvtt(vtt);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start, 1.5);
        assert_eq!(cues[0].end, 4.0);
        assert_eq!(cues[0].text, "Hello world\nSecond line");
        assert_eq!(cues[1].start, 3723.25);
        assert_eq!(cues[1].end, 3725.0);
        assert_eq!(active_caption(&cues, 1.0), None);
        assert_eq!(
            active_caption(&cues, 2.0).as_deref(),
            Some("Hello world\nSecond line")
        );
        assert_eq!(active_caption(&cues, 4.0), None);
        let data = "data:text/vtt,WEBVTT%0A%0A00:00.000%20--%3E%2000:05.000%0AData%20caption";
        let from_data = load_webvtt(data);
        assert_eq!(from_data.len(), 1);
        assert_eq!(from_data[0].text, "Data caption");
    }
}

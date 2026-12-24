//! BrowserRemotePage: agentui's `src/components/browser-remote.tsx`,
//! written by hand: a remote browser's page as the app streams it.
//! Its latest frame (a picture, or the app's own view: agentui's canvas or
//! video) shown once it can be drawn whole, the last kept till then; the
//! reader's pointer, wheel and keys sent in the page's CSS pixels; text
//! through a hidden field at the page's caret, so an input method composes
//! there; its cursor; the page's own select popups and script dialogs,
//! drawn as agentui draws them. No network: the app carries the protocol.
// tsx2rs-override: src/components/browser-remote.tsx#BrowserRemotePage
// source-sha256: 7d71e5f63191d43946369a11c9fe07cc2d55e46109774bc584b80ea99d0de7e1
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    LineHeight, PasteBehavior, PasteEvent, PointerType, TouchEvent, TouchPhase, WheelDelta,
    element::{Composition, ImageSrc},
    keymap::Modifiers,
    prelude::*,
};

use crate::scroll::scroll;
use crate::{
    node::Content,
    theme::{color, number},
    ui::{
        alert_dialog::{
            AlertDialogSize, alert_dialog, alert_dialog_action, alert_dialog_cancel,
            alert_dialog_description, alert_dialog_footer, alert_dialog_header, alert_dialog_title,
        },
        button::{ButtonSize, ButtonVariant, button},
        icon::{IconName, glyph_stroked},
        spinner::spinner,
    },
};

/// A box on the page, in its CSS pixels from its viewport's corner
/// (agentui's `BrowserRemoteBox`).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct BrowserRemoteBox {
    /// From the left.
    pub x: f64,
    /// From the top.
    pub y: f64,
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
}

/// The page's viewport as the remote browser drew it (agentui's
/// `BrowserRemoteFrame`): a picture (`src`), or the app's own view
/// (`surface`: agentui's canvas or video, put in the page, never drawn on),
/// at the viewport's size.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteFrame {
    /// A data or blob URL of the picture.
    pub src: Option<SharedString>,
    /// The app's view (a TSX app's JSX comes back through
    /// `render_surface`).
    pub surface: Option<Content>,
    /// Which surface it is (port-only): the same key, the same view kept.
    pub surface_key: Option<SharedString>,
    /// Whether the surface has a frame to show (port-only: agentui reads a
    /// video's `readyState`; a canvas is drawn already). Until then the
    /// last frame stays.
    pub ready: Option<bool>,
    /// The viewport's width, in the page's CSS pixels.
    pub width: f64,
    /// Its height.
    pub height: f64,
}

/// An option of a native select the page opened.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteOption {
    /// Its words.
    pub label: SharedString,
    /// Its value.
    pub value: SharedString,
    /// Not to be chosen.
    pub disabled: Option<bool>,
    /// Chosen now.
    pub selected: Option<bool>,
}

/// A native select's popup, open on the page.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteSelect {
    /// The select's box, the popup under it.
    #[prop(rename = "box")]
    pub r#box: BrowserRemoteBox,
    /// Its options.
    pub options: Vec<BrowserRemoteOption>,
    /// Several may be chosen.
    pub multiple: Option<bool>,
}

/// What a page script's dialog is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BrowserRemoteDialogType {
    /// `alert`.
    #[default]
    Alert,
    /// `confirm`.
    Confirm,
    /// `prompt`.
    Prompt,
    /// `beforeunload`: leaving.
    #[prop(rename = "beforeunload")]
    BeforeUnload,
}

/// A dialog the page's script opened.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteDialog {
    /// Its kind.
    #[prop(rename = "type")]
    pub r#type: BrowserRemoteDialogType,
    /// What it says.
    pub message: SharedString,
    /// A prompt's text at first.
    pub default_text: Option<SharedString>,
}

/// A page a remote browser draws, as the app streams it (agentui's
/// `BrowserRemote`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemote {
    /// The latest frame; none yet: a spinner.
    pub frame: Option<BrowserRemoteFrame>,
    /// The page's cursor, a CSS keyword ("pointer", "text").
    pub cursor: Option<SharedString>,
    /// The focused field's caret, where text typed in an IME composes.
    pub caret: Option<BrowserRemoteBox>,
    /// A select it opened.
    pub select: Option<BrowserRemoteSelect>,
    /// A dialog it opened.
    pub dialog: Option<BrowserRemoteDialog>,
}

/// The modifiers held (agentui's `BrowserModifiers`).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct BrowserModifiers {
    /// Alt (Option).
    pub alt: bool,
    /// Control.
    pub ctrl: bool,
    /// Meta (Command).
    pub meta: bool,
    /// Shift.
    pub shift: bool,
}

impl From<Modifiers> for BrowserModifiers {
    fn from(m: Modifiers) -> Self {
        Self {
            alt: m.alt,
            ctrl: m.ctrl,
            meta: m.cmd,
            shift: m.shift,
        }
    }
}

/// A file pasted: its name, type and bytes (agentui's `File`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteFile {
    /// Its name.
    pub name: SharedString,
    /// Its MIME type.
    #[prop(rename = "type")]
    pub r#type: SharedString,
    /// Its size in bytes.
    pub size: f64,
    /// Its bytes.
    pub data: Vec<u8>,
}

/// The reader's input on a remote page, for the app to send to its browser
/// (agentui's `BrowserRemoteInput`: its union as one struct, `type` telling
/// them apart, each kind's fields set). Points in the page's CSS pixels.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteInput {
    /// `pointer`, `wheel`, `key`, `composition`, `text`, `paste`, `resize`,
    /// `select`, `select-cancel` or `dialog`.
    #[prop(rename = "type")]
    pub r#type: SharedString,
    /// A pointer's (`move`, `down`, `up`), a key's (`down`, `up`), a
    /// composition's (`start`, `update`, `end`).
    #[prop(skip_none)]
    pub action: Option<SharedString>,
    /// A pointer's or a wheel's place.
    #[prop(skip_none)]
    pub x: Option<f64>,
    /// Its place from the top.
    #[prop(skip_none)]
    pub y: Option<f64>,
    /// The button pressed or let go, 0 the main; -1 for a move.
    #[prop(skip_none)]
    pub button: Option<f64>,
    /// The buttons held.
    #[prop(skip_none)]
    pub buttons: Option<f64>,
    /// 1 a click, 2 a double click; 0 for a move.
    #[prop(skip_none)]
    pub click_count: Option<f64>,
    /// `mouse`, `touch` or `pen`.
    #[prop(skip_none)]
    pub pointer_type: Option<SharedString>,
    /// A wheel's.
    #[prop(skip_none)]
    pub delta_x: Option<f64>,
    /// A wheel's.
    #[prop(skip_none)]
    pub delta_y: Option<f64>,
    /// 0 pixels, 1 lines.
    #[prop(skip_none)]
    pub delta_mode: Option<f64>,
    /// A key's logical key.
    #[prop(skip_none)]
    pub key: Option<SharedString>,
    /// A key's physical code.
    #[prop(skip_none)]
    pub code: Option<SharedString>,
    /// A key held down's repeat.
    #[prop(skip_none)]
    pub repeat: Option<bool>,
    /// The text a key types, a composition's, text from no key, a paste's
    /// plain text, a prompt's answer.
    #[prop(skip_none)]
    pub text: Option<SharedString>,
    /// A paste's HTML.
    #[prop(skip_none)]
    pub html: Option<SharedString>,
    /// A paste's files.
    #[prop(skip_none)]
    pub files: Option<Vec<BrowserRemoteFile>>,
    /// The room's size (a resize).
    #[prop(skip_none)]
    pub width: Option<f64>,
    /// Its height.
    #[prop(skip_none)]
    pub height: Option<f64>,
    /// The screen's pixels per point.
    #[prop(skip_none)]
    pub device_pixel_ratio: Option<f64>,
    /// A select's choice.
    #[prop(skip_none)]
    pub values: Option<Vec<SharedString>>,
    /// A dialog's answer.
    #[prop(skip_none)]
    pub accept: Option<bool>,
    /// The modifiers held (pointer, wheel, key).
    #[prop(skip_none)]
    pub modifiers: Option<BrowserModifiers>,
}

impl BrowserRemoteInput {
    fn of(kind: &str) -> Self {
        Self {
            r#type: SharedString::from(kind.to_string()),
            ..Self::default()
        }
    }
}

/// "example.com says": a dialog's title.
pub type SayPageSays = dyn Fn(&str) -> SharedString;

/// agentui's `BrowserRemoteLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct BrowserRemoteLabels {
    /// Its `pageSays`.
    #[prop(default = BrowserRemoteLabels::default().page_says)]
    pub page_says: crate::func::Func<SayPageSays>,
    /// Its `ok`.
    #[prop(default = BrowserRemoteLabels::default().ok)]
    pub ok: SharedString,
    /// Its `cancel`.
    #[prop(default = BrowserRemoteLabels::default().cancel)]
    pub cancel: SharedString,
    /// Its `leave`.
    #[prop(default = BrowserRemoteLabels::default().leave)]
    pub leave: SharedString,
    /// Its `stay`.
    #[prop(default = BrowserRemoteLabels::default().stay)]
    pub stay: SharedString,
    /// Its `leaveTitle`.
    #[prop(default = BrowserRemoteLabels::default().leave_title)]
    pub leave_title: SharedString,
    /// Its `done`: a multiple select's button.
    #[prop(default = BrowserRemoteLabels::default().done)]
    pub done: SharedString,
    /// Its `connecting`: before the first frame.
    #[prop(default = BrowserRemoteLabels::default().connecting)]
    pub connecting: SharedString,
}

impl Default for BrowserRemoteLabels {
    fn default() -> Self {
        Self {
            page_says: crate::func::Func(Rc::new(|host: &str| {
                if host.is_empty() {
                    "This page says".into()
                } else {
                    format!("{host} says").into()
                }
            })),
            ok: "OK".into(),
            cancel: "Cancel".into(),
            leave: "Leave".into(),
            stay: "Stay".into(),
            leave_title: "Leave this page?".into(),
            done: "Done".into(),
            connecting: "Connecting".into(),
        }
    }
}

/// A surface asked of the app's `render_surface` (a TSX app's JSX).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserRemoteSurface {
    /// Its key (the frame's `surface_key`).
    pub key: SharedString,
}

/// The props of [`BrowserRemotePage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserRemotePageProps {
    /// agentui's `title`: the page's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// agentui's `host`, for a dialog's title.
    #[prop(default)]
    pub host: Prop<SharedString>,
    /// agentui's `remote`.
    #[prop(default)]
    pub remote: Prop<BrowserRemote>,
    /// agentui's `page`: the page's id, in its automation id
    /// (`browser-remote:<page>`).
    pub page: Prop<Option<SharedString>>,
    /// agentui's `inert`: while the agent drives it, its input waits.
    #[prop(default)]
    pub inert: Prop<bool>,
    /// Whether the app gives the selection for a copy or a cut (agentui's
    /// `copySelection`; the `CopySelection` event).
    #[prop(default)]
    pub has_copy_selection: Prop<bool>,
    /// The keys that are the app's (agentui's `shortcut`), as keystrokes
    /// ("mod+k"): not sent (port-only: a Rust app's; a TSX app's function
    /// is the face's).
    #[prop(default)]
    pub shortcuts: Prop<Vec<SharedString>>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<BrowserRemoteLabels>,
    /// `labels.pageSays(host)` as text (port-only: from TSX).
    pub page_says: Prop<Option<SharedString>>,
    /// Renders a TSX app's surface.
    pub render_surface: Prop<Option<Renderer<BrowserRemoteSurface>>>,
}

/// The events of a [`BrowserRemotePage`].
#[allow(
    clippy::large_enum_variant,
    reason = "an event crosses to JS by value (no Box form)"
)]
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserRemotePageEvent {
    /// The reader's input, for the app to send (`onInput`).
    #[args(input)]
    Input(BrowserRemoteInput),
    /// A copy (⌘C, Ctrl+C) or a cut (⌘X): the app answers with the
    /// selection by the `write_copy` method, giving back `copy` (agentui's
    /// `copySelection`, whose promises the face awaits). A later copy's
    /// answer wins over an earlier one's.
    CopySelection {
        /// `copy` or `cut`.
        action: SharedString,
        /// Which copy it is.
        copy: f64,
    },
}

/// A [`BrowserRemotePage`]'s methods.
pub struct BrowserRemotePageMethods {
    copies: Signal<u64>,
}

// Copy requests start at one. Compare the JS number before any integer
// conversion so a fractional or invalid reply cannot match a live request.
pub(super) fn accepts_image_reply(latest: u64, copy: f64, uri: &str) -> bool {
    latest != 0 && copy == latest as f64 && uri.starts_with("data:image/")
}

#[methods]
impl BrowserRemotePageMethods {
    /// Writes the latest remote selection's image.
    pub fn write_image(&self, copy: f64, uri: SharedString) {
        if accepts_image_reply(self.copies.get_untracked(), copy, &uri) {
            set_clipboard_image(uri.to_string());
        }
    }

    /// The selection of copy `copy`: its text, then its HTML with it.
    /// Nothing without text; a later copy's is not overwritten.
    pub fn write_copy(&self, copy: f64, text: Option<SharedString>, html: Option<SharedString>) {
        let Some(text) = text.filter(|t| !t.is_empty()) else {
            return;
        };
        if copy as u64 != self.copies.get_untracked() {
            return;
        }
        drop(set_clipboard(text.to_string()));
        if let Some(html) = html.filter(|h| !h.is_empty()) {
            let mut item = ClipboardItem::default();
            item.text = text.to_string();
            item.html = Some(html.to_string());
            drop(set_clipboard_item(item));
        }
    }
}

/// A CSS cursor keyword as nsh's cursor; others the default.
fn cursor_of(name: &str) -> Cursor {
    match name {
        "auto" => Cursor::Auto,
        "pointer" => Cursor::Pointer,
        "text" | "vertical-text" => Cursor::Text,
        "wait" => Cursor::Wait,
        "progress" => Cursor::Progress,
        "help" => Cursor::Help,
        "crosshair" | "cell" => Cursor::Crosshair,
        "move" | "all-scroll" => Cursor::Move,
        "grab" => Cursor::Grab,
        "grabbing" => Cursor::Grabbing,
        "not-allowed" | "no-drop" => Cursor::NotAllowed,
        "zoom-in" => Cursor::ZoomIn,
        "zoom-out" => Cursor::ZoomOut,
        "col-resize" | "e-resize" | "w-resize" | "ew-resize" => Cursor::ColResize,
        "row-resize" | "n-resize" | "s-resize" | "ns-resize" => Cursor::RowResize,
        "nwse-resize" | "nw-resize" | "se-resize" => Cursor::NwseResize,
        "nesw-resize" | "ne-resize" | "sw-resize" => Cursor::NeswResize,
        "none" => Cursor::None,
        _ => Cursor::Default,
    }
}

/// A point of the page's room in the page's CSS pixels: the frame is as
/// wide as the room, at the viewport's ratio; none outside it.
pub fn page_point(x: f32, y: f32, room_width: f32, frame: (f64, f64)) -> Option<(f64, f64)> {
    if room_width <= 0.0 || frame.0 <= 0.0 || frame.1 <= 0.0 {
        return None;
    }
    let k = frame.0 / f64::from(room_width);
    let (px, py) = (f64::from(x) * k, f64::from(y) * k);
    (px >= 0.0 && px <= frame.0 && py >= 0.0 && py <= frame.1).then_some((px, py))
}

/// The text a key types: "\r" for Enter, a printable key's character,
/// none with Command or Control (agentui's `text`).
fn typed(key: &str, command: bool) -> Option<SharedString> {
    if command {
        return None;
    }
    if key == "Enter" {
        return Some("\r".into());
    }
    (key.chars().count() == 1).then(|| SharedString::from(key.to_string()))
}

/// Whether a keystroke ("mod+k", "ctrl+shift+p") is this key.
fn is_stroke(stroke: &str, key: &str, m: Modifiers) -> bool {
    let mut want = (false, false, false, false);
    let mut name = "";
    for part in stroke.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "mod" => {
                if cfg!(target_os = "macos") {
                    want.3 = true
                } else {
                    want.0 = true
                }
            }
            "ctrl" | "control" => want.0 = true,
            "alt" | "option" => want.1 = true,
            "shift" => want.2 = true,
            "cmd" | "meta" | "command" => want.3 = true,
            _ => name = part,
        }
    }
    name.eq_ignore_ascii_case(key) && want == (m.ctrl, m.alt, m.shift, m.cmd)
}

/// agentui's `BrowserRemotePage`.
#[component(methods = BrowserRemotePageMethods)]
pub fn BrowserRemotePage(
    props: BrowserRemotePageProps,
    cx: Scope<BrowserRemotePageEvent>,
) -> impl IntoElement {
    let copies = signal(0u64);
    cx.methods(BrowserRemotePageMethods { copies });
    let remote = computed(move || props.remote.get());
    let labels = move || props.labels.get();
    let send = move |input: BrowserRemoteInput| cx.emit(BrowserRemotePageEvent::Input(input));
    let blocked = move || {
        props.inert.get_untracked()
            || remote.with_untracked(|r| r.dialog.is_some() || r.select.is_some())
    };

    // The frame shown: the latest once it can be drawn whole (a picture
    // decoded, a surface ready), the last kept till then; none while the
    // app has none.
    let shown = signal(None::<BrowserRemoteFrame>);
    effect(move || {
        let Some(frame) = remote.with(|r| r.frame.clone()) else {
            shown.set(None);
            return;
        };
        if frame.width <= 0.0 || frame.height <= 0.0 {
            return;
        }
        if frame.surface.is_some() {
            if frame.ready != Some(false) {
                shown.set(Some(frame));
            }
            return;
        }
        let Some(src) = frame.src.clone() else { return };
        // A picture: once its bytes are read (decoded), or at once where its
        // size cannot be read here (nsh's image draws it as it loads).
        if src.starts_with("data:") {
            if nsh_core::image::decode_data_uri(&src).is_ok() {
                shown.set(Some(frame));
            }
            return;
        }
        let answer = image_size(src.to_string());
        let current = remote;
        spawn(async move {
            let _ = answer.await;
            if current.with_untracked(|r| r.frame.as_ref() == Some(&frame)) {
                shown.set(Some(frame));
            }
        });
    });

    // Display scale can change without a layout event, even at a fixed size.
    let room = signal((0.0f32, 0.0f32));
    let reported = stored(None);
    effect(move || {
        let (width, height) = room.get();
        let ratio = pixel_ratio();
        let geometry = (width, height, ratio);
        if width == 0.0 || height == 0.0 || reported.get() == Some(geometry) {
            return;
        }
        let report = move || {
            reported.replace(Some(geometry));
            send(BrowserRemoteInput {
                width: Some(f64::from(width)),
                height: Some(f64::from(height)),
                device_pixel_ratio: Some(f64::from(ratio)),
                ..BrowserRemoteInput::of("resize")
            });
        };
        if reported.get().is_none() {
            untracked(report);
        } else {
            let timer = set_timeout(std::time::Duration::from_millis(150), report);
            cleanup(move || timer.cancel());
        }
    });
    let at = move |x: f32, y: f32| {
        shown.with_untracked(|f| {
            f.as_ref()
                .and_then(|f| page_point(x, y, room.get_untracked().0, (f.width, f.height)))
        })
    };
    let pointer = move |action: &str,
                        x: f32,
                        y: f32,
                        button: f64,
                        buttons: f64,
                        clicks: f64,
                        kind: &str,
                        m: Modifiers| {
        if blocked() {
            return;
        }
        let Some((px, py)) = at(x, y) else { return };
        send(BrowserRemoteInput {
            action: Some(action.to_string().into()),
            x: Some(px),
            y: Some(py),
            button: Some(button),
            buttons: Some(buttons),
            click_count: Some(clicks),
            pointer_type: Some(kind.to_string().into()),
            modifiers: Some(m.into()),
            ..BrowserRemoteInput::of("pointer")
        });
    };
    let field = element_ref();
    let focus_field = move || {
        if !props.inert.get_untracked() {
            field.focus();
        }
    };
    let clicks = stored(0.0f64);
    // What the last press was made with: a finger's (or a pen's) come as
    // touches, a mouse's as presses (nsh reports a finger as both).
    let by_mouse = stored(true);
    // A finger or a button down on the page: its moves and its lifting are
    // the page's (not one that went down on a dialog closed under it).
    let finger = stored(false);

    // Keys: the page's, but a copy, a cut or a paste and the app's own.
    let taken: Stored<Vec<SharedString>> = stored(Vec::new());
    let composing = signal(false);
    let key = move |action: &str, e: &KeyEvent| {
        if action == "up" {
            let code = e.code.clone();
            let was = taken.with(|t| {
                let before = t.len();
                t.retain(|c| *c != code);
                before != t.len()
            });
            if was {
                return;
            }
        }
        if blocked() || composing.get_untracked() {
            return;
        }
        if props
            .shortcuts
            .get_untracked()
            .iter()
            .any(|s| is_stroke(s, &e.key, e.modifiers))
        {
            return;
        }
        let command = e.modifiers.cmd || e.modifiers.ctrl;
        if action == "down" && command && !e.modifiers.alt {
            let letter = e.key.to_lowercase();
            if letter == "v" {
                taken.with(|t| t.push(e.code.clone()));
                return;
            }
            if (letter == "c" || letter == "x") && props.has_copy_selection.get_untracked() {
                taken.with(|t| t.push(e.code.clone()));
                copies.update(|c| *c += 1);
                cx.emit(BrowserRemotePageEvent::CopySelection {
                    action: if letter == "x" { "cut" } else { "copy" }.into(),
                    copy: copies.get_untracked() as f64,
                });
                return;
            }
        }
        send(BrowserRemoteInput {
            action: Some(action.to_string().into()),
            key: Some(e.key.clone()),
            code: Some(e.code.clone()),
            repeat: Some(e.repeat),
            text: if action == "down" {
                typed(&e.key, command)
            } else {
                None
            },
            modifiers: Some(e.modifiers.into()),
            ..BrowserRemoteInput::of("key")
        });
    };

    // A copy or a cut while the field has the focus: the field's own ⌘C and
    // ⌘X are not the page's (agentui prevents them), so they are bound over it.
    let field_focused = signal(false);
    let copy = move |cut: bool| {
        if blocked() || !props.has_copy_selection.get_untracked() {
            return;
        }
        let (letter, code) = if cut { ("x", "KeyX") } else { ("c", "KeyC") };
        let m = Modifiers {
            cmd: cfg!(target_os = "macos"),
            ctrl: !cfg!(target_os = "macos"),
            ..Modifiers::default()
        };
        if props
            .shortcuts
            .get_untracked()
            .iter()
            .any(|s| is_stroke(s, letter, m))
        {
            return;
        }
        taken.with(|t| t.push(code.into()));
        copies.update(|c| *c += 1);
        cx.emit(BrowserRemotePageEvent::CopySelection {
            action: if cut { "cut" } else { "copy" }.into(),
            copy: copies.get_untracked() as f64,
        });
    };
    effect(move || {
        if !field_focused.get() || props.inert.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                when: nsh_core::keymap::When::Always,
                ..KeyOptions::default()
            };
            for (stroke, cut) in [
                ("mod+c", false),
                ("ctrl+c", false),
                ("mod+x", true),
                ("ctrl+x", true),
            ] {
                on_key_with(stroke, keys, move |_| copy(cut));
            }
        });
    });
    let page_says = move || {
        props
            .page_says
            .get()
            .unwrap_or_else(|| (labels().page_says)(&props.host.get()))
    };
    let root_id = untracked(|| match props.page.get() {
        Some(p) => format!("browser-remote:{p}"),
        None => "browser-remote".into(),
    });
    let scale = move || {
        let w = shown.with(|f| f.as_ref().map_or(0.0, |f| f.width));
        if w > 0.0 {
            room.get().0 / w as f32
        } else {
            0.0
        }
    };

    view()
        .test_id(&root_id)
        .relative()
        .size_full()
        // In a column it shares the room (CSS's height of a flex item shrinks).
        .flex_shrink(1.0)
        .min_h_0()
        .overflow_hidden()
        .bg(Hsla::white())
        .outline_none()
        .label(move || props.title.get())
        .style_with(move |s| {
            s.cursor(remote.with(|r| r.cursor.as_deref().map_or(Cursor::Default, cursor_of)))
        })
        .on_layout(move |b: &Bounds<Points>| {
            let size = (b.size.width.0, b.size.height.0);
            if room.get_untracked() != size {
                room.set(size);
            }
        })
        .on_press_down(move |e: &PressEvent| {
            if !by_mouse.get() {
                return;
            }
            // One that begins on a dialog or select over it is not the page's.
            finger.replace(!blocked());
            focus_field();
            let n = f64::from(e.clicks.max(1));
            clicks.replace(n);
            pointer(
                "down",
                e.position.x.0,
                e.position.y.0,
                0.0,
                1.0,
                n,
                "mouse",
                e.modifiers,
            );
        })
        .on_press_up(move |e: &PressEvent| {
            if !by_mouse.get() || !finger.replace(false) {
                return;
            }
            pointer(
                "up",
                e.position.x.0,
                e.position.y.0,
                0.0,
                0.0,
                clicks.get(),
                "mouse",
                e.modifiers,
            );
        })
        .on_press(move || {})
        .on_mouse_move(move |e: &MouseEvent| {
            if e.pointer_type != PointerType::Mouse {
                return;
            }
            let held = if e.pressed_button.is_some() { 1.0 } else { 0.0 };
            pointer(
                "move",
                e.position.x.0,
                e.position.y.0,
                -1.0,
                held,
                0.0,
                "mouse",
                e.modifiers,
            );
        })
        .on_wheel(move |e: &WheelEvent| {
            if blocked() {
                return;
            }
            let Some((x, y)) = at(e.position.x.0, e.position.y.0) else {
                return;
            };
            let (dx, dy, mode) = match e.delta {
                WheelDelta::Points(p) => (f64::from(p.x.0), f64::from(p.y.0), 0.0),
                WheelDelta::Lines(l) => (f64::from(l.x), f64::from(l.y), 1.0),
            };
            send(BrowserRemoteInput {
                x: Some(x),
                y: Some(y),
                delta_x: Some(dx),
                delta_y: Some(dy),
                delta_mode: Some(mode),
                modifiers: Some(e.modifiers.into()),
                ..BrowserRemoteInput::of("wheel")
            });
        })
        .on_touch(move |e: &TouchEvent| {
            let Some(t) = e.points.iter().find(|p| p.changed) else {
                return;
            };
            by_mouse.replace(t.pointer_type == PointerType::Mouse);
            if t.pointer_type == PointerType::Mouse {
                return;
            }
            let kind = if t.pointer_type == PointerType::Pen {
                "pen"
            } else {
                "touch"
            };
            let action = match e.phase {
                TouchPhase::Start => {
                    finger.replace(!blocked());
                    focus_field();
                    "down"
                }
                TouchPhase::Move if finger.get() => "move",
                TouchPhase::End | TouchPhase::Cancel if finger.replace(false) => "up",
                _ => return,
            };
            let (buttons, clicks) = match action {
                "down" => (1.0, 1.0),
                "move" => (1.0, 0.0),
                _ => (0.0, 1.0),
            };
            pointer(
                action,
                t.location.x.0,
                t.location.y.0,
                0.0,
                buttons,
                clicks,
                kind,
                e.modifiers,
            );
        })
        // The frame: a picture across the room at the viewport's ratio.
        .child(when(
            move || shown.with(|f| f.as_ref().is_some_and(|f| f.surface.is_none())),
            move || {
                view()
                    .test_id("remote-frame")
                    .absolute()
                    .left_0()
                    .top_0()
                    .w_full()
                    .pointer_events(PointerEvents::None)
                    .style_with(move |s| {
                        let ratio = shown.with(|f| f.as_ref().map_or(1.0, |f| f.height / f.width));
                        s.h(px(room.get().0 * ratio as f32))
                    })
                    .child(
                        image(move || {
                            ImageSrc::from(shown.with(|f| {
                                f.as_ref().and_then(|f| f.src.clone()).unwrap_or_default()
                            }))
                        })
                        .test_id("remote-picture")
                        .label(move || props.title.get())
                        .size_full(),
                    )
            },
        ))
        // The app's surfaces: the one shown, and the incoming one under it
        // (unseen) till it is ready, so its first frame can come.
        .child(each(
            move || {
                let mut list: Vec<(SharedString, bool)> = Vec::new();
                let now = shown.with(|f| f.as_ref().and_then(surface_key));
                let next = remote.with(|r| r.frame.as_ref().and_then(surface_key));
                if let Some(k) = now.clone() {
                    list.push((k, true));
                }
                if let Some(k) = next
                    && Some(&k) != now.as_ref()
                {
                    list.push((k, false));
                }
                list
            },
            |(k, _): &(SharedString, bool)| k.clone(),
            move |entry: ReadSignal<(SharedString, bool)>, _| {
                let key = entry.get_untracked().0;
                let made = {
                    let key = key.clone();
                    move || {
                        remote
                            .with_untracked(|r| r.frame.clone())
                            .filter(|f| surface_key(f).as_ref() == Some(&key))
                            .or_else(|| shown.get_untracked())
                    }
                };
                let frame = made();
                let latest = {
                    let key = key.clone();
                    move || {
                        remote.with(|r| r.frame.as_ref().and_then(surface_key)) == Some(key.clone())
                    }
                };
                view()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w_full()
                    .pointer_events(PointerEvents::None)
                    // Its automation id (port-only): the latest frame's surface,
                    // or the one before it, still shown.
                    .child(dynamic(move || {
                        view()
                            .absolute()
                            .inset_0()
                            .accessible(false)
                            .test_id(if latest() {
                                "remote-surface"
                            } else {
                                "remote-surface-previous"
                            })
                            .into_element()
                    }))
                    .style_with(move |s| {
                        let (w, h) = frame.as_ref().map_or((1.0, 1.0), |f| (f.width, f.height));
                        let s = s.h(px(room.get().0 * (h / w) as f32));
                        if entry.get().1 {
                            s.opacity(1.0)
                        } else {
                            s.opacity(0.0)
                        }
                    })
                    .child(match made().and_then(|f| f.surface) {
                        Some(Content::None) => untracked(|| props.render_surface.get())
                            .map(|r| {
                                r.render(
                                    format!("surface:{key}"),
                                    BrowserRemoteSurface { key: key.clone() },
                                )
                                .size_full()
                                .into_element()
                            })
                            .unwrap_or_else(|| view().into_element()),
                        Some(c) => c.place(),
                        None => view().into_element(),
                    })
            },
        ))
        .child(when(
            move || shown.with(Option::is_none),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .role(AccessibilityRole::Progressbar)
                    .label(move || labels().connecting)
                    .bg(color::background())
                    .child(spinner().style_with(|s| s.text_color(color::muted_foreground())))
            },
        ))
        // The field at the page's caret: the keys, an input method's text,
        // a paste.
        .child(
            view()
                .absolute()
                .style_with(move |s| {
                    let k = scale();
                    match remote.with(|r| r.caret) {
                        Some(c) if k > 0.0 => s
                            .left(px(c.x as f32 * k))
                            .top(px(c.y as f32 * k))
                            .w(px(1.0))
                            .h(px((c.height.max(1.0) as f32 * k).max(1.0))),
                        _ => s.left_0().top_0().w(px(1.0)).h(px(1.0)),
                    }
                })
                .child(
                    nsh_core::element::input()
                        .element_ref(&field)
                        .test_id("remote-input")
                        .label(move || props.title.get())
                        .size_full()
                        .opacity(0.0)
                        .caret(false)
                        .auto_correct(false)
                        .paste_behavior(PasteBehavior::Report)
                        .focusable(move || !props.inert.get())
                        .capture_keys(move || {
                            if props.inert.get() || composing.get() {
                                KeyCapture::None
                            } else {
                                KeyCapture::All
                            }
                        })
                        .on_focus(move || field_focused.set(true))
                        .on_blur(move || field_focused.set(false))
                        .on_key_down(move |e: &KeyEvent| key("down", e))
                        .on_key_up(move |e: &KeyEvent| key("up", e))
                        .on_composition_change(move |c: &Composition| {
                            if props.inert.get_untracked() {
                                return;
                            }
                            if c.composing {
                                if !composing.get_untracked() {
                                    composing.set(true);
                                    send(BrowserRemoteInput {
                                        action: Some("start".into()),
                                        text: Some("".into()),
                                        ..BrowserRemoteInput::of("composition")
                                    });
                                }
                                send(BrowserRemoteInput {
                                    action: Some("update".into()),
                                    text: Some(c.text.clone().into()),
                                    ..BrowserRemoteInput::of("composition")
                                });
                            } else if composing.get_untracked() {
                                composing.set(false);
                                send(BrowserRemoteInput {
                                    action: Some("end".into()),
                                    text: Some(c.text.clone().into()),
                                    ..BrowserRemoteInput::of("composition")
                                });
                                field.set_selection(0, u32::MAX);
                                field.insert_text("");
                            }
                        })
                        .on_change(move |value: &str| {
                            // What composes is the composition's; what came
                            // of no key, text.
                            if composing.get_untracked() || value.is_empty() {
                                return;
                            }
                            if !blocked() {
                                send(BrowserRemoteInput {
                                    text: Some(value.to_string().into()),
                                    ..BrowserRemoteInput::of("text")
                                });
                            }
                            field.set_selection(0, value.len() as u32);
                            field.insert_text("");
                        })
                        .on_paste(move |e: &PasteEvent| {
                            if props.inert.get_untracked() {
                                return;
                            }
                            if e.text.is_empty() && e.html.is_empty() && e.files.is_empty() {
                                return;
                            }
                            send(BrowserRemoteInput {
                                text: Some(e.text.clone().into()),
                                html: (!e.html.is_empty()).then(|| e.html.clone().into()),
                                files: Some(
                                    e.files
                                        .iter()
                                        .map(|f| BrowserRemoteFile {
                                            name: f.name.clone().into(),
                                            r#type: f.mime.clone().into(),
                                            size: f.len as f64,
                                            data: f.data.clone(),
                                        })
                                        .collect(),
                                ),
                                ..BrowserRemoteInput::of("paste")
                            });
                        }),
                ),
        )
        .child(dynamic(move || {
            let Some(select) = remote.with(|r| r.select.clone()) else {
                return view().hidden().into_element();
            };
            if shown.with(Option::is_none) {
                return view().hidden().into_element();
            }
            remote_select(select, scale, labels, send)
        }))
        .child(dynamic(move || {
            let Some(dialog) = remote.with(|r| r.dialog.clone()) else {
                return view().hidden().into_element();
            };
            remote_dialog(dialog, page_says, labels, send)
        }))
}

fn surface_key(f: &BrowserRemoteFrame) -> Option<SharedString> {
    f.surface.as_ref()?;
    Some(f.surface_key.clone().unwrap_or_else(|| "surface".into()))
}

/// agentui's `RemoteSelect`: a native select's popup as agentui draws one,
/// under its box. A press outside or Escape cancels; a single select
/// answers with the option pressed, a multiple one with Done.
fn remote_select(
    select: BrowserRemoteSelect,
    scale: impl Fn() -> f32 + Copy + 'static,
    labels: impl Fn() -> BrowserRemoteLabels + Copy + 'static,
    send: impl Fn(BrowserRemoteInput) + Copy + 'static,
) -> AnyElement {
    let anchor = element_ref();
    let answered = stored(false);
    let answer = move |values: Option<Vec<SharedString>>| {
        if answered.replace(true) {
            return;
        }
        send(match values {
            Some(values) => BrowserRemoteInput {
                values: Some(values),
                ..BrowserRemoteInput::of("select")
            },
            None => BrowserRemoteInput::of("select-cancel"),
        });
    };
    let multiple = select.multiple == Some(true);
    let chosen = signal(
        select
            .options
            .iter()
            .filter(|o| o.selected == Some(true))
            .map(|o| o.value.clone())
            .collect::<Vec<_>>(),
    );
    let b = select.r#box;
    let options = select.options.clone();
    let focused_one = stored(false);
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .element_ref(&anchor)
                .accessible(false)
                .absolute()
                .pointer_events(PointerEvents::None)
                .style_with(move |s| {
                    let k = scale();
                    s.left(px(b.x as f32 * k))
                        .top(px(b.y as f32 * k))
                        .w(px(b.width as f32 * k))
                        .h(px(b.height as f32 * k))
                }),
        )
        .child(
            overlay()
                .anchor(&anchor)
                .placement(nsh_core::overlay::Placement::Bottom)
                .align(nsh_core::overlay::Align::Start)
                .offset(px(4.0))
                .on_press_outside(move |_: &Point<Points>| answer(None))
                .on_cancel(move || answer(None))
                .child(
                    scroll()
                        .test_id("browser-remote-select")
                        .p_1()
                        .ring(px(1.0))
                        .style_with(move |s| {
                            s.rounded(px(number::radius_lg()))
                                .bg(color::popover())
                                .text_color(color::popover_foreground())
                                .ring_color(color::foreground().opacity(0.1))
                                .shadow(crate::theme::shadow::FLOAT.layers())
                                .min_w(px(b.width as f32 * scale()))
                        })
                        .child(view().role(AccessibilityRole::Listbox).flex_col().children(
                            options.into_iter().map(move |o| {
                                let value = o.value.clone();
                                let disabled = o.disabled == Some(true);
                                let is = {
                                    let value = value.clone();
                                    move || chosen.with(|c| c.contains(&value))
                                };
                                let choose = {
                                    let value = value.clone();
                                    move || {
                                        if disabled {
                                            return;
                                        }
                                        if !multiple {
                                            return answer(Some(vec![value.clone()]));
                                        }
                                        chosen.update(|c| {
                                            if let Some(at) = c.iter().position(|v| *v == value) {
                                                c.remove(at);
                                            } else {
                                                c.push(value.clone());
                                            }
                                        });
                                    }
                                };
                                let is2 = is.clone();
                                let me = element_ref();
                                // The chosen option, else the first one that may
                                // be, takes the focus as it opens (base-ui's
                                // `initialFocus`): Escape and the arrows are its.
                                if !disabled && !focused_one.replace(true)
                                    || o.selected == Some(true) && !disabled
                                {
                                    after_answer(move || me.focus());
                                }
                                view()
                                    .element_ref(&me)
                                    .role(AccessibilityRole::Option)
                                    .label(o.label.clone())
                                    .accessibility_state(move || AccessibilityState {
                                        selected: is(),
                                        disabled,
                                        ..AccessibilityState::default()
                                    })
                                    .focusable(!disabled)
                                    .disabled(disabled)
                                    .flex_row()
                                    .min_h_8()
                                    .items_center()
                                    .gap_2()
                                    .px_2()
                                    .outline_none()
                                    .style_with(move |s| {
                                        let s = s
                                            .rounded(px(number::radius_md()))
                                            .text_size(px(number::text_sm()))
                                            .line_height(LineHeight::Points(px(
                                                number::leading_sm(),
                                            )));
                                        if disabled {
                                            s.opacity(0.5).pointer_events(PointerEvents::None)
                                        } else {
                                            s
                                        }
                                    })
                                    .hover(|s| s.style_with(|s| s.bg(color::accent())))
                                    .focus_visible(|s| s.style_with(|s| s.bg(color::accent())))
                                    .on_press(choose)
                                    .child(text(o.label.clone()).flex_1().min_w_0().truncate())
                                    .child(
                                        glyph_stroked(|| IconName::Tick02, None, "2")
                                            .size(px(16.0))
                                            .flex_shrink_0()
                                            .accessible(false)
                                            .style_with(
                                                move |s| {
                                                    if is2() { s } else { s.opacity(0.0) }
                                                },
                                            ),
                                    )
                                    .into_element()
                            }),
                        ))
                        .child(when(
                            move || multiple,
                            move || {
                                view()
                                    .flex_row()
                                    .justify_end()
                                    .border_t_1()
                                    .p_1()
                                    .pt_2()
                                    .style_with(|s| s.border_color(color::border()))
                                    .child(
                                        button()
                                            .size(ButtonSize::Sm)
                                            .on_press(move || answer(Some(chosen.get_untracked())))
                                            .child(text(move || labels().done)),
                                    )
                            },
                        )),
                ),
        )
        .into_element()
}

/// agentui's `RemoteDialog`: a page script's dialog as agentui draws one;
/// closing it any other way answers no.
fn remote_dialog(
    dialog: BrowserRemoteDialog,
    page_says: impl Fn() -> SharedString + Copy + 'static,
    labels: impl Fn() -> BrowserRemoteLabels + Copy + 'static,
    send: impl Fn(BrowserRemoteInput) + Copy + 'static,
) -> AnyElement {
    let answered = stored(false);
    let kind = dialog.r#type;
    let leaving = kind == BrowserRemoteDialogType::BeforeUnload;
    let text_now = signal(dialog.default_text.clone().unwrap_or_default());
    let answer = move |accept: bool| {
        if answered.replace(true) {
            return;
        }
        send(BrowserRemoteInput {
            accept: Some(accept),
            text: (kind == BrowserRemoteDialogType::Prompt && accept)
                .then(|| text_now.get_untracked()),
            ..BrowserRemoteInput::of("dialog")
        });
    };
    let message = dialog.message.clone();
    let field_label = dialog.message.clone();
    alert_dialog()
        .open(Some(true))
        .size(AlertDialogSize::Sm)
        .test_id(Some(SharedString::from("browser-remote-dialog")))
        .on_open_change(move |open: &bool| {
            if !*open {
                answer(false)
            }
        })
        .child(
            alert_dialog_header()
                .child(alert_dialog_title().child(text(move || {
                    if leaving {
                        labels().leave_title
                    } else {
                        page_says()
                    }
                })))
                .child(alert_dialog_description().child(text(message.clone()))),
        )
        .child(when(
            move || kind == BrowserRemoteDialogType::Prompt,
            move || {
                let label = field_label.clone();
                crate::ui::input::input()
                    .test_id("remote-prompt")
                    .accessibility_label(move || {
                        Some(if label.is_empty() {
                            page_says()
                        } else {
                            label.clone()
                        })
                    })
                    .value(move || Some(text_now.get()))
                    .on_value_change(move |v: &SharedString| text_now.set(v.clone()))
                    .on_submit(move |_: &SharedString| answer(true))
            },
        ))
        .child(
            alert_dialog_footer()
                .child(when(
                    move || kind != BrowserRemoteDialogType::Alert,
                    move || {
                        alert_dialog_cancel()
                            .on_press(move || answer(false))
                            .child(text(move || {
                                if leaving {
                                    labels().stay
                                } else {
                                    labels().cancel
                                }
                            }))
                    },
                ))
                .child(
                    alert_dialog_action()
                        .variant(ButtonVariant::Default)
                        .on_press(move || answer(true))
                        .child(text(
                            move || if leaving { labels().leave } else { labels().ok },
                        )),
                ),
        )
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_image_requires_the_current_request_and_an_image_data_uri() {
        let image = "data:image/png;base64,AA==";
        assert!(accepts_image_reply(2, 2.0, image));
        assert!(!accepts_image_reply(2, 1.0, image));
        assert!(!accepts_image_reply(2, 2.5, image));
        assert!(!accepts_image_reply(0, 0.0, image));
        assert!(!accepts_image_reply(2, 2.0, "data:text/plain,hello"));
        assert!(!accepts_image_reply(
            2,
            2.0,
            "https://example.com/image.png"
        ));
    }

    #[test]
    fn points_on_the_page() {
        // A 400-point room shows an 800 × 480 viewport at half size.
        assert_eq!(
            page_point(100.0, 130.0, 400.0, (800.0, 480.0)),
            Some((200.0, 260.0))
        );
        // Under the picture (letterbox space): none.
        assert_eq!(page_point(100.0, 300.0, 400.0, (800.0, 480.0)), None);
        assert_eq!(page_point(1.0, 1.0, 0.0, (800.0, 480.0)), None);
    }

    #[test]
    fn keys_and_cursors() {
        assert_eq!(typed("Enter", false).as_deref(), Some("\r"));
        assert_eq!(typed("a", false).as_deref(), Some("a"));
        assert_eq!(typed("a", true), None);
        assert_eq!(typed("ArrowLeft", false), None);
        assert_eq!(cursor_of("pointer"), Cursor::Pointer);
        assert_eq!(cursor_of("url(https://example.com/c.png)"), Cursor::Default);
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        assert!(is_stroke("ctrl+k", "k", ctrl));
        assert!(!is_stroke("ctrl+k", "j", ctrl));
        assert!(!is_stroke("ctrl+shift+k", "k", ctrl));
    }

    #[test]
    fn labels() {
        let l = BrowserRemoteLabels::default();
        assert_eq!((l.page_says)("example.com"), "example.com says");
        assert_eq!((l.page_says)(""), "This page says");
    }
}

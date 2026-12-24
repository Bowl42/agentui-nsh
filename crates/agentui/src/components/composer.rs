//! Composer: agentui's `src/components/composer.tsx`, written by hand on
//! nsh-base's RichEditor:
//! Lexical's editor and its plugins have no rule, so the composer is this
//! module. agentui's parts: `Composer` (the form and its frame, and the
//! value, status and actions its parts share), `ComposerEditor` (the
//! text), `ComposerAttachments` (the files above it), `ComposerToolbar`
//! (the row under it), `ComposerButton` (a tool) and `ComposerSubmit`
//! (send, stop).
//!
//! Its keys are agentui's: Return sends where `submit_on_enter` (desktop
//! by default), Shift+Return breaks the line, ⌘/Ctrl+Return sends to
//! interrupt, Escape stops a running response. Keys an input method takes
//! while it composes never reach these (nsh's view hands the plugins no
//! key during a composition), so CJK input never sends mid-composition.
//! The text grows from one line to eight, then scrolls; after a send the
//! editor has the focus.
// tsx2rs-override: src/components/composer.tsx#Composer
// source-sha256: 98159701b9143adc5e8df0be05d8dc56c82e078af528a7194234a5354cf3b042
// source-rev: 00d0a93
// tsx2rs-override: src/components/composer.tsx#ComposerForm
// source-sha256: bea76e66ac5b55bffd570bc7b95f66480be0be780ebe14dc42f9f771faff4026
// source-rev: 00d0a93
// tsx2rs-override: src/components/composer.tsx#ComposerEditor
// source-sha256: f5f7c0c6938f8015435697fd60227d7fd3bbca04d0702e0e5f01706b5f8f7c0f
// source-rev: 00d0a93
// tsx2rs-override: src/components/composer.tsx#ComposerToolbar
// source-sha256: ccc22e327dacb6df10a37bf73dc3a509e9f7bc06b2c4ad320b8625010dbd8012
// source-rev: 00d0a93
// tsx2rs-override: src/components/composer.tsx#ComposerButton
// source-sha256: 3c1e7096272b885b6ed46b38006cf47a882d9ad1e2bdb764880d9a908ab769b7
// source-rev: 00d0a93
// tsx2rs-override: src/components/composer.tsx#ComposerSubmit
// source-sha256: 55921ddc7a1d57f802e2bf5a771095dd8eeb7011fe37814d937b93127ed634e3
// source-rev: 00d0a93

use std::collections::VecDeque;
use std::future::poll_fn;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use nsh_base::rich_editor::{
    commands::{BoxCommand, base_keymap, command},
    extensions::{
        history::{HistoryOptions, history, redo, undo},
        keymap::keymap,
        kit, starter, suggestion,
    },
    model::Schema,
    state::{
        Decoration, DecorationSet, EditorState, EditorStateConfig, KeyEvent, Plugin, PluginKey,
        PluginSpec, Transaction,
    },
    view::{
        EditorSession, NodeView, NodeViewCx, NodeViews, RichEditor, RichEditorApi,
        RichEditorClasses, RichEditorEvent, RichEditorPastedFiles, rich_editor,
    },
};
use nsh_core::{
    JsonValue as Value,
    element::Accessible,
    element::{Idiom, StyleRefinement},
    prelude::*,
};

mod attachments;
mod chips;
mod drop_files;
mod expand;
mod links;
mod message;
mod shelf;
mod takeover;
mod voice;
pub use attachments::*;
pub use chips::{ComposerLink, ComposerQuote};
pub use message::*;
pub use shelf::*;
pub use takeover::*;
pub use voice::*;

use crate::scroll::scroll;
use crate::{
    theme::color,
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        icon::{IconName, glyph_stroked},
    },
};

/// A file in the composer's value (agentui's `ComposerAttachment`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerAttachment {
    /// Its id, the app's.
    pub id: SharedString,
    /// Its name, shown on its chip.
    pub name: SharedString,
    /// Its MIME type, when known.
    #[prop(skip_none)]
    pub mime: Option<SharedString>,
    /// An image's address: its tile's picture.
    #[prop(skip_none)]
    pub preview: Option<SharedString>,
    /// A few words after its name ("12 pages").
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// Its upload, while it uploads or after it failed (agentui's
    /// `attachmentState`); none, done.
    #[prop(skip_none)]
    pub upload: Option<ComposerUpload>,
}

/// Where a file's upload is (agentui's `ComposerAttachmentState`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerUpload {
    /// From 0 to 1; none while it uploads with no way to tell how far.
    #[prop(skip_none)]
    pub progress: Option<f64>,
    /// Why it failed ("Too large · 48 MB").
    #[prop(skip_none)]
    pub error: Option<SharedString>,
    /// What it is doing in place of "Uploading", a step after the upload
    /// ("Processing"; port-only, the TSX library's `processing`).
    #[prop(skip_none)]
    pub status: Option<SharedString>,
}

/// One part of a composer's value: text, or a file (agentui's union of a
/// string and its chips; one struct, as it crosses to JS).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerPart {
    /// Text, its lines broken by `\n`.
    #[prop(skip_none)]
    pub text: Option<SharedString>,
    /// A file.
    #[prop(skip_none)]
    pub attachment: Option<ComposerAttachment>,
    /// A mention: a chip in the text.
    #[prop(skip_none)]
    pub mention: Option<ComposerMention>,
    /// A link: a chip in the text.
    #[prop(skip_none)]
    pub link: Option<ComposerLink>,
    /// A quote: a chip in the text.
    #[prop(skip_none)]
    pub quote: Option<ComposerQuote>,
}

impl ComposerPart {
    /// A part of text.
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self {
            text: Some(text.into()),
            ..Default::default()
        }
    }

    /// A file.
    pub fn attachment(attachment: ComposerAttachment) -> Self {
        Self {
            attachment: Some(attachment),
            ..Default::default()
        }
    }

    /// A mention.
    pub fn mention(mention: ComposerMention) -> Self {
        Self {
            mention: Some(mention),
            ..Default::default()
        }
    }
}

/// A mention in the text (agentui's `ComposerMention`): a file, a person,
/// a command, its trigger before its label (`@app.ts`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerMention {
    /// Its id, the app's.
    pub id: SharedString,
    /// What it shows after its trigger.
    pub label: SharedString,
    /// Its trigger (`@`, `#`, `/`).
    pub trigger: SharedString,
}

/// What the trigger lists offer (agentui's `ComposerSuggestion`): a
/// mention to insert, a command to run (`executes`), or a group that
/// opens on its own items (`opens`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerSuggestion {
    /// Its id, the inserted mention's.
    pub id: SharedString,
    /// What it shows and inserts.
    pub label: SharedString,
    /// The trigger whose list it is in.
    pub trigger: SharedString,
    /// At the row's end, in grey (a path, a cost).
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// A second line, smaller.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Its icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// The heading it is listed under.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
    /// Its own items: chosen, it opens on them.
    #[prop(skip_none)]
    pub opens: Option<Vec<ComposerSuggestion>>,
    /// Chosen, it runs (the `SuggestionExecute` event) and inserts nothing.
    #[prop(default)]
    pub executes: bool,
}

/// Whether the app's search for suggestions is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerSuggestionStatus {
    /// Its items are the list.
    #[default]
    Ready,
    /// Searching.
    Loading,
    /// The search failed.
    Failed,
}

/// The title of a trigger's list (`@`: "Files", `/`: "Commands").
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerSuggestionTitle {
    /// The trigger.
    pub trigger: SharedString,
    /// Its list's title.
    pub title: SharedString,
}

/// What the composer holds, in order (agentui's `ComposerValue`).
pub type ComposerValue = Vec<ComposerPart>;

/// The text of a value, its files left out, a mention its trigger and
/// label (agentui's `composerText` but for files).
pub fn composer_text(value: &[ComposerPart]) -> String {
    let mut out = String::new();
    for p in value {
        if let Some(t) = &p.text {
            out.push_str(t);
        } else if let Some(m) = &p.mention {
            out.push_str(&m.trigger);
            out.push_str(&m.label);
        } else if let Some(l) = &p.link {
            out.push_str(&l.url);
        } else if let Some(q) = &p.quote {
            out.push_str(&chips::quote_text(q));
        }
    }
    out
}

/// The message as Markdown for the expanded Preview tab (agentui's
/// `markdownOf`): links as `[title](url)` and files as their names.
pub fn composer_markdown(value: &[ComposerPart]) -> String {
    let mut out = String::new();
    for p in value {
        if let Some(t) = &p.text {
            out.push_str(t);
        } else if let Some(m) = &p.mention {
            out.push_str(&m.trigger);
            out.push_str(&m.label);
        } else if let Some(l) = &p.link {
            let label = l.title.as_deref().unwrap_or(&l.url);
            out.push('[');
            out.push_str(label);
            out.push_str("](");
            out.push_str(&l.url);
            out.push(')');
        } else if let Some(q) = &p.quote {
            out.push_str(&chips::quote_text(q));
        } else if let Some(a) = &p.attachment {
            out.push_str(&a.name);
        }
    }
    out
}

/// What the editor holds of a value: its text and mentions (files are
/// the row's), adjacent text joined.
fn in_editor(value: &[ComposerPart], file: impl Fn(&ComposerAttachment) -> bool) -> ComposerValue {
    let mut out: ComposerValue = Vec::new();
    for p in value {
        if let Some(t) = &p.text {
            if t.is_empty() {
                continue;
            }
            if let Some(last) = out.last_mut().and_then(|l| l.text.as_mut()) {
                *last = format!("{last}{t}").into();
                continue;
            }
            out.push(ComposerPart::text(t.clone()));
        } else if p.mention.is_some()
            || p.link.is_some()
            || p.quote.is_some()
            || p.attachment.as_ref().is_some_and(&file)
        {
            out.push(p.clone());
        }
    }
    out
}

/// Whether a value has nothing to send: no text but spaces, and no chips.
fn is_empty(value: &[ComposerPart]) -> bool {
    !value.iter().any(|p| {
        p.attachment.is_some()
            || p.mention.is_some()
            || p.link.is_some()
            || p.quote.is_some()
            || p.text.as_ref().is_some_and(|t| !t.trim().is_empty())
    })
}

/// What a response is doing (agentui's `ComposerStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerStatus {
    /// Nothing runs: it sends.
    #[default]
    Ready,
    /// A response runs: it stops it, or sends a follow-up.
    Running,
    /// The response is stopping.
    Stopping,
}

/// What a message sent while a response runs does (agentui's `followUp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerFollowUp {
    /// Sent as it is.
    #[default]
    Send,
    /// Queued after the response.
    Queue,
    /// Steers the running response.
    Steer,
}

/// A send (agentui's `onSubmit(value, event, options)`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerSubmission {
    /// What is sent.
    pub value: ComposerValue,
    /// ⌘/Ctrl held: interrupt the running response.
    pub interrupt: bool,
    /// What it does while a response runs.
    pub follow_up: ComposerFollowUp,
    /// A talk take's words, sent as they were said (agentui's `talk`).
    pub talk: bool,
}

/// A controlled draft paired atomically with its revision
/// (React Native's `mostRecentEventCount`, matching `nsh`'s
/// `InputValue { text, count }`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerRevisionedValue {
    /// The controlled draft parts.
    pub value: ComposerValue,
    /// Wrapping `u32` revision allocated solely by [`Composer`] and delivered
    /// via [`ComposerEvent::ValueChange`]. Echo the latest revision received
    /// from the composer; never increment or allocate revisions in the parent.
    pub revision: u32,
}

/// Where files go (agentui's `ComposerAttachments` `placement`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerPlacement {
    /// In the row over the text (default).
    #[default]
    Row,
    /// In the text, as chips where the caret is; files dropped on the
    /// toolbar, or given to `attach`, still go in the row.
    Inline,
}

/// Where toolbar popups anchor (agentui's `popups`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerPopups {
    /// Over the composer frame (default).
    #[default]
    Composer,
    /// Over each popup's trigger button.
    Trigger,
}

/// What a paste does (nsh's `pasteBehavior`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerPasteBehavior {
    /// Its text goes in; its files are the `AddFiles` event (default).
    #[default]
    Insert,
    /// Nothing goes in: the `Paste` event reports it, for the app to
    /// decide (a long text as a file, a link to resolve).
    Report,
}

/// A single clipboard batch for `onAddFiles`. Construct with `Default`
/// and assign public fields. Only native pastes grant file access.
#[derive(Debug, Clone, Default)]
pub struct ComposerAddFiles {
    /// Inline files, including metadata of files over the size limit.
    pub files: Vec<ComposerFile>,
    /// Local file URLs copied from a file manager, in clipboard order.
    pub uris: Vec<String>,
    native_uris: Vec<String>,
}

/// A paste reported to the app (`ComposerPasteBehavior::Report`).
/// Construct with `Default` and assign public fields. Only native pastes grant file access.
#[derive(Debug, Clone, Default)]
pub struct ComposerPaste {
    /// Its plain text.
    pub text: SharedString,
    /// Its HTML, when the clipboard had it.
    pub html: SharedString,
    /// Its files, with their bytes.
    pub files: Vec<ComposerFile>,
    /// Pasted in a code block: its text stays text (not a file, a link
    /// or a mention).
    pub code: bool,
    /// Local file URLs copied from a file manager, in clipboard order.
    pub uris: Vec<String>,
    native_uris: Vec<String>,
}

/// Files dropped on the composer (nsh's file drop).
/// Construct with `Default` and assign public fields. Only native drops grant access.
#[derive(Debug, Clone, Default)]
pub struct ComposerDrop {
    /// Their `file:` URLs.
    pub uris: Vec<SharedString>,
    /// Each one's MIME type by its name (`""` when none).
    pub mime_types: Vec<SharedString>,
    /// Files a drag handed over with their bytes (no URL).
    pub files: Vec<ComposerFile>,
    /// Let go over the text: they go there (with `Inline` placement);
    /// else in the row.
    pub inline: bool,
    // Only the native drop handler supplies this snapshot. Public fields
    // may be edited by a Rust listener before the event reaches JS.
    native_uris: Vec<String>,
}

/// A file pasted into the composer, for the app to add (agentui's
/// `onAddFiles`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerFile {
    /// Its name.
    pub name: SharedString,
    /// Its MIME type.
    pub mime: SharedString,
    /// Its bytes (empty for one over the editor's paste limit).
    pub data: Vec<u8>,
}

/// Whether `accept` (an input's `accept`: MIME types, `type/*`, `.ext`)
/// takes a file of `name` and `mime` (agentui's `accepts`).
pub fn composer_accepts(accept: Option<&str>, name: &str, mime: &str) -> bool {
    let Some(accept) = accept.filter(|a| !a.trim().is_empty()) else {
        return true;
    };
    let name = name.to_lowercase();
    let mime = mime.to_lowercase();
    accept.split(',').map(|a| a.trim().to_lowercase()).any(|a| {
        if a == "*/*" {
            true
        } else if let Some(ext) = a.strip_prefix('.') {
            name.ends_with(&format!(".{ext}"))
        } else if let Some(kind) = a.strip_suffix("/*") {
            mime.starts_with(&format!("{kind}/"))
        } else {
            !a.is_empty() && a == mime
        }
    })
}

/// File extensions corresponding to an HTML `accept` filter, when every token
/// is a `.ext` or known MIME pattern (empty when an unknown or wildcard token
/// means any file type may match).
pub fn composer_file_extensions(accept: Option<&str>) -> Vec<String> {
    fn known(rule: &str) -> Option<&'static [&'static str]> {
        match rule {
            "image/*" => Some(&[
                "png", "jpg", "jpeg", "gif", "webp", "svg", "heic", "avif", "bmp",
            ]),
            "application/pdf" => Some(&["pdf"]),
            "text/plain" => Some(&["txt", "text"]),
            _ => None,
        }
    }
    let rules: Vec<String> = accept
        .unwrap_or("")
        .to_lowercase()
        .split(',')
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .collect();
    if rules
        .iter()
        .any(|r| !r.starts_with('.') && known(r).is_none())
    {
        return Vec::new();
    }
    let mut out = Vec::new();
    for rule in rules {
        if let Some(ext) = rule.strip_prefix('.') {
            if !out.iter().any(|e| e == ext) {
                out.push(ext.to_string());
            }
        } else if let Some(exts) = known(&rule) {
            for ext in exts {
                if !out.iter().any(|e| e == *ext) {
                    out.push((*ext).to_string());
                }
            }
        }
    }
    out
}

/// agentui's `ComposerLabels`: its words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerLabels {
    /// Send (`"Send"`).
    #[prop(default = ComposerLabels::default().submit)]
    pub submit: SharedString,
    /// Stop (`"Stop"`).
    #[prop(default = ComposerLabels::default().stop)]
    pub stop: SharedString,
    /// The queue follow-up (`"Queue"`).
    #[prop(default = ComposerLabels::default().queue)]
    pub queue: SharedString,
    /// The steer follow-up (`"Steer"`).
    #[prop(default = ComposerLabels::default().steer)]
    pub steer: SharedString,
    /// Saving an edited message (`"Save"`).
    #[prop(default = ComposerLabels::default().update)]
    pub update: SharedString,
    /// Putting an edited queued message back (`"Update"`).
    #[prop(default = ComposerLabels::default().update_queued)]
    pub update_queued: SharedString,
    /// The text box (`"Message"`).
    #[prop(default = ComposerLabels::default().input)]
    pub input: SharedString,
    /// Before a file's name on its remove button (`"Remove"`).
    #[prop(default = ComposerLabels::default().remove)]
    pub remove: SharedString,
    /// The shelf while a sent message is edited (`"Editing your message"`).
    #[prop(default = ComposerLabels::default().editing)]
    pub editing: SharedString,
    /// After it, in grey (`"· the turns after it rerun"`).
    #[prop(default = ComposerLabels::default().editing_detail)]
    pub editing_detail: SharedString,
    /// Leaving the edit (`"Cancel"`).
    #[prop(default = ComposerLabels::default().cancel)]
    pub cancel: SharedString,
    /// Sending again after an error (`"Retry"`).
    #[prop(default = ComposerLabels::default().retry)]
    pub retry: SharedString,
    /// Accessible name independent of the tools on display.
    #[prop(default = ComposerLabels::default().toolbar)]
    pub toolbar: SharedString,
    /// The compact add button and its sheet's title (`"Add and settings"`).
    #[prop(default = ComposerLabels::default().tools)]
    pub tools: SharedString,
    /// The sheet's row that picks files (`"Upload files"`).
    #[prop(default = ComposerLabels::default().upload)]
    pub upload: SharedString,
    /// The button a folded toolbar's tools go behind, and its sheet's
    /// title (agentui's ComposerOptions `label`, `"Options"`).
    #[prop(default = ComposerLabels::default().options)]
    pub options: SharedString,
    /// The secret's shelf (`"That looks like an API key."`).
    #[prop(default = ComposerLabels::default().secret)]
    pub secret: SharedString,
    /// After it, in grey (`"Save it instead of sending it?"`).
    #[prop(default = ComposerLabels::default().secret_detail)]
    pub secret_detail: SharedString,
    /// Keeping it as text (`"Keep as text"`).
    #[prop(default = ComposerLabels::default().keep_secret)]
    pub keep_secret: SharedString,
    /// Before the name on the save button (`"Save as $"`).
    #[prop(default = ComposerLabels::default().save_secret)]
    pub save_secret: SharedString,
    /// A trigger's list without a title of its own (`"Files"`).
    #[prop(default = ComposerLabels::default().suggestions)]
    pub suggestions: SharedString,
    /// The app is searching (`"Loading…"`).
    #[prop(default = ComposerLabels::default().suggestions_loading)]
    pub suggestions_loading: SharedString,
    /// The search failed (`"Search failed. Try again."`).
    #[prop(default = ComposerLabels::default().suggestions_failed)]
    pub suggestions_failed: SharedString,
    /// Nothing matches (`"No matches"`).
    #[prop(default = ComposerLabels::default().suggestions_empty)]
    pub suggestions_empty: SharedString,
    /// A file uploading, with its percent if known (`"Uploading · 64%"`).
    #[prop(default = ComposerLabels::default().uploading)]
    pub uploading: crate::func::Func<dyn Fn(Option<f64>) -> SharedString>,
    /// The button that shows the files folded away (`"Show 3 more"`).
    #[prop(default = ComposerLabels::default().more)]
    pub more: crate::func::Func<dyn Fn(f64) -> SharedString>,
    /// A failed file's retry button (`"Retry notes.txt"`).
    #[prop(default = ComposerLabels::default().retry_item)]
    pub retry_item: crate::func::Func<dyn Fn(SharedString) -> SharedString>,
    /// The button that makes the text tall (`"Expand"`).
    #[prop(default = ComposerLabels::default().expand)]
    pub expand: SharedString,
    /// Back (`"Collapse"`).
    #[prop(default = ComposerLabels::default().collapse)]
    pub collapse: SharedString,
    /// The expanded editor's header (`"Draft"`).
    #[prop(default = ComposerLabels::default().draft)]
    pub draft: SharedString,
    /// Its writing tab (`"Write"`).
    #[prop(default = ComposerLabels::default().write)]
    pub write: SharedString,
    /// Its Markdown tab (`"Preview"`).
    #[prop(default = ComposerLabels::default().preview)]
    pub preview: SharedString,
    /// While a sent message is recalled: which of how many, and the keys
    /// back (`"2 of 3 sent · ↓ newer · esc back to draft"`).
    #[prop(default = ComposerLabels::default().history)]
    pub history: crate::func::Func<dyn Fn(f64, f64) -> SharedString>,
    /// The draft's words (`"12 words"`).
    #[prop(default = ComposerLabels::default().words)]
    pub words: crate::func::Func<dyn Fn(f64) -> SharedString>,
    /// A chip's card: open it (`"Open"`).
    #[prop(default = ComposerLabels::default().open)]
    pub open: SharedString,
    /// A link's card: write its address back (`"Show as URL"`).
    #[prop(default = ComposerLabels::default().show_as_url)]
    pub show_as_url: SharedString,
    /// A quote, said and on its card (`"Quote"`).
    #[prop(default = ComposerLabels::default().quote)]
    pub quote: SharedString,
    /// A link fetched at a time (`"fetched 12:04"`).
    #[prop(default = ComposerLabels::default().fetched)]
    pub fetched: crate::func::Func<dyn Fn(SharedString) -> SharedString>,
    /// A chip the keyboard selected (`"spec.pdf, selected"`).
    #[prop(default = ComposerLabels::default().selected)]
    pub selected: crate::func::Func<dyn Fn(SharedString) -> SharedString>,
    /// A link being resolved, its spinner's name (`"Resolving link"`; the
    /// TSX library's: agentui's spinner says `"Loading"`).
    #[prop(default = ComposerLabels::default().resolving)]
    pub resolving: SharedString,
    /// The paste bar's name (`"Paste as"`).
    #[prop(default = ComposerLabels::default().paste_as)]
    pub paste_as: SharedString,
    /// The paste bar's link choice (`"Link"`).
    #[prop(default = ComposerLabels::default().paste_link)]
    pub paste_link: SharedString,
    /// The paste bar's preview choice (`"Preview"`).
    #[prop(default = ComposerLabels::default().paste_preview)]
    pub paste_preview: SharedString,
    /// The paste bar's plain text choice (`"Plain text"`).
    #[prop(default = ComposerLabels::default().paste_plain)]
    pub paste_plain: SharedString,
    /// The file-drop overlay heading (`"Drop to attach"`).
    #[prop(default = ComposerLabels::default().drop)]
    pub drop: SharedString,
    /// Optional secondary line in the file-drop overlay.
    #[prop(skip_none)]
    pub drop_detail: Option<SharedString>,
}

impl Default for ComposerLabels {
    fn default() -> Self {
        Self {
            submit: "Send".into(),
            stop: "Stop".into(),
            queue: "Queue".into(),
            steer: "Steer".into(),
            update: "Save".into(),
            update_queued: "Update".into(),
            input: "Message".into(),
            remove: "Remove".into(),
            editing: "Editing your message".into(),
            editing_detail: "· the turns after it rerun".into(),
            cancel: "Cancel".into(),
            retry: "Retry".into(),
            toolbar: "Composer actions".into(),
            tools: "Add and settings".into(),
            upload: "Upload files".into(),
            options: "Options".into(),
            secret: "That looks like an API key.".into(),
            secret_detail: "Save it instead of sending it?".into(),
            keep_secret: "Keep as text".into(),
            save_secret: "Save as $".into(),
            suggestions: "Files".into(),
            suggestions_loading: "Loading…".into(),
            suggestions_failed: "Search failed. Try again.".into(),
            suggestions_empty: "No matches".into(),
            uploading: crate::func::Func(Rc::new(|p: Option<f64>| match p {
                Some(p) => format!("Uploading · {}%", (p * 100.0).round()).into(),
                None => "Uploading".into(),
            })),
            more: crate::func::Func(Rc::new(|n: f64| format!("Show {n} more").into())),
            retry_item: crate::func::Func(Rc::new(|name: SharedString| {
                format!("Retry {name}").into()
            })),
            history: crate::func::Func(Rc::new(|n: f64, total: f64| {
                format!("{n} of {total} sent · ↓ newer · esc back to draft").into()
            })),
            expand: "Expand".into(),
            collapse: "Collapse".into(),
            draft: "Draft".into(),
            write: "Write".into(),
            preview: "Preview".into(),
            open: "Open".into(),
            show_as_url: "Show as URL".into(),
            quote: "Quote".into(),
            fetched: crate::func::Func(Rc::new(|time: SharedString| {
                format!("fetched {time}").into()
            })),
            selected: crate::func::Func(Rc::new(|chip: SharedString| {
                format!("{chip}, selected").into()
            })),
            resolving: "Resolving link".into(),
            paste_as: "Paste as".into(),
            paste_link: "Link".into(),
            paste_preview: "Preview".into(),
            paste_plain: "Plain text".into(),
            drop: "Drop to attach".into(),
            drop_detail: None,
            words: crate::func::Func(Rc::new(|n: f64| {
                if n == 1.0 {
                    "1 word".into()
                } else {
                    format!("{n} words").into()
                }
            })),
        }
    }
}

impl ComposerLabels {
    /// agentui's `followUpHint(mode, modifier)`: what a modified click does
    /// instead (`"Queue · ⌘-click to steer"`).
    fn follow_up_hint(&self, mode: ComposerFollowUp) -> Option<SharedString> {
        let modifier = match os() {
            nsh_core::platform::Os::MacOs | nsh_core::platform::Os::Ios => "⌘",
            _ => "Ctrl",
        };
        match mode {
            ComposerFollowUp::Send => None,
            ComposerFollowUp::Queue => Some(
                format!(
                    "{} · {modifier}-click to {}",
                    self.queue,
                    self.steer.to_lowercase()
                )
                .into(),
            ),
            ComposerFollowUp::Steer => Some(
                format!(
                    "{} · {modifier}-click to {}",
                    self.steer,
                    self.queue.to_lowercase()
                )
                .into(),
            ),
        }
    }
}

/// A row of the compact composer's sheet for a tool its toolbar folds
/// away (agentui's `ComposerOptionsItem`): its icon, what it sets, its value
/// in grey and a chevron.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerToolItem {
    /// Its id, given back when it is pressed.
    pub id: SharedString,
    /// What it sets.
    pub label: SharedString,
    /// Its value, at the row's end in grey.
    #[prop(skip_none)]
    pub value: Option<SharedString>,
    /// Its icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// It cannot be pressed.
    #[prop(default)]
    pub disabled: bool,
    /// Render caller-supplied custom content (`render_tool_content`) in place
    /// of a standard button row, preserving order among sibling tool items.
    #[prop(default)]
    pub content: bool,
}

/// A secret found in the text (agentui's `ComposerSecret`): the text, and
/// the name it would be saved as.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerSecret {
    /// The text that looks like a key.
    pub text: SharedString,
    /// The name it would be saved under (`EXAMPLE_KEY`).
    pub name: SharedString,
}

/// What the composer edits (agentui's `editing`: `false`, `true` or
/// `"queued"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerEditing {
    /// A new message.
    #[default]
    None,
    /// A sent message: a shelf says so, Save sends it, Escape cancels.
    Sent,
    /// A queued message: Update puts it back, Escape cancels.
    Queued,
}

/// A key the editor's plugin took, for the composer to act on.
#[derive(Debug, Clone, PartialEq)]
enum ComposerKey {
    Submit {
        interrupt: bool,
    },
    Stop,
    /// Up on an empty box (or while recalling): an older sent message.
    Older,
    /// Down while recalling: a newer one, then the draft.
    Newer,
    /// Tab outside code: on to the toolbar's first tool.
    TabForward,
    /// Shift+Tab outside code: back to what is before the text.
    TabBack,
    /// In an open list: the next (`1`) or previous (`-1`) row.
    SuggestMove(i32),
    /// In an open list: Return or Tab choose its row.
    SuggestChoose,
    /// In an opened item's list with no query: back out of it.
    SuggestBack,
    /// A list was dismissed: read the editor's state again.
    SuggestRefresh,
    /// A paste reported, not put in: its text, and whether in code.
    Paste(String, bool),
    /// Return on a selected chip: open it.
    OpenChip,
    /// An address pasted alone, for the app to resolve.
    PasteLink(String),
    /// A key that puts the paste bar away.
    PasteDismiss,
    /// Tab on a suggested ending: take it.
    AcceptCompletion,
    /// Escape on a suggested ending: dismiss it.
    DismissCompletion,
}

/// Keys from the editor's plugin (any thread) to the composer's task on
/// the engine thread.
#[derive(Clone, Default)]
struct KeyQueue(Arc<Mutex<(VecDeque<ComposerKey>, Option<Waker>)>>);

impl KeyQueue {
    fn push(&self, key: ComposerKey) {
        let waker = {
            let Ok(mut q) = self.0.lock() else { return };
            q.0.push_back(key);
            q.1.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }

    async fn next(&self) -> ComposerKey {
        poll_fn(|cx| {
            let Ok(mut q) = self.0.lock() else {
                return Poll::Pending;
            };
            match q.0.pop_front() {
                Some(k) => Poll::Ready(k),
                None => {
                    q.1 = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

/// The editor's own keys (agentui's `KEY_ENTER_COMMAND` and
/// `KEY_ESCAPE_COMMAND` handlers), before the keymaps.
struct ComposerKeys {
    queue: KeyQueue,
    submit_on_enter: Arc<AtomicBool>,
    stops: Arc<AtomicBool>,
    /// Sent messages to recall.
    history: Arc<AtomicBool>,
    /// A sent message is recalled.
    recalling: Arc<AtomicBool>,
    /// The editor's schema, for the lines a fence's keys write.
    schema: Schema,
    /// The paste bar shows.
    pasting: Arc<AtomicBool>,
    /// A suggested ending shows after the caret.
    completing: Arc<AtomicBool>,
}

impl PluginSpec for ComposerKeys {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-keys")
    }

    fn handle_key_down(
        &self,
        state: &EditorState,
        event: &KeyEvent,
        dispatch: &mut dyn FnMut(Transaction),
    ) -> bool {
        let modified = event.mod_key || event.ctrl || event.meta;
        let plain = !modified && !event.shift && !event.alt;
        // Tab takes a suggested ending, before a fence's indent.
        if plain && event.key == "Tab" && self.completing.load(Ordering::Relaxed) {
            self.queue.push(ComposerKey::AcceptCompletion);
            return true;
        }
        // The paste bar goes with any key but Tab and the modifiers;
        // Escape is its.
        if self.pasting.load(Ordering::Relaxed)
            && !matches!(
                event.key.as_str(),
                "Tab" | "Shift" | "Meta" | "Control" | "Alt"
            )
        {
            self.pasting.store(false, Ordering::Relaxed);
            self.queue.push(ComposerKey::PasteDismiss);
            if event.key == "Escape" {
                return true;
            }
        }
        // Escape dismisses an active inline completion before stopping/collapsing.
        if plain && event.key == "Escape" && self.completing.load(Ordering::Relaxed) {
            self.completing.store(false, Ordering::Relaxed);
            self.queue.push(ComposerKey::DismissCompletion);
            return true;
        }
        // In a code fence, Return writes its lines and Tab its indents
        // (agentui's `$fenceEnter`, `$fenceTab`).
        if !modified && !event.alt && matches!(event.key.as_str(), "Enter" | "Tab") {
            let edit = fence::key(state, event.key == "Enter", event.shift);
            if let Some((text, anchor, head)) = edit
                && let Some(tr) = rewrite(state, &self.schema, &text, anchor, head)
            {
                dispatch(tr);
                return true;
            }
        }
        // Backspace or Delete beside a chip selects it; again, removes it.
        if plain && matches!(event.key.as_str(), "Backspace" | "Delete") {
            let sel = state.selection();
            if sel.empty()
                && let Ok(at) = state.doc().resolve(sel.head())
            {
                let back = event.key == "Backspace";
                let node = if back {
                    at.node_before()
                } else {
                    at.node_after()
                };
                if let Some(node) = node.filter(|n| {
                    matches!(
                        n.ty().name(),
                        "mention" | "linkChip" | "quoteChip" | "fileChip"
                    )
                }) {
                    let from = if back {
                        sel.head() - node.node_size()
                    } else {
                        sel.head()
                    };
                    let mut tr = state.tr();
                    tr.set_selection(nsh_base::rich_editor::state::NodeSelection::create(
                        state.doc(),
                        from,
                    ));
                    dispatch(tr);
                    return true;
                }
            }
        }
        if let Some(tr) = chip_keys(state, event, plain) {
            if let Some(tr) = tr {
                dispatch(tr);
            } else {
                self.queue.push(ComposerKey::OpenChip);
            }
            return true;
        }
        match event.key.as_str() {
            "Enter" if !event.shift && !event.alt => {
                // ⌘/Ctrl+Return sends, a newline mode's too.
                if !modified && !self.submit_on_enter.load(Ordering::Relaxed) {
                    return false;
                }
                self.queue.push(ComposerKey::Submit {
                    interrupt: modified,
                });
                true
            }
            "ArrowUp"
                if plain
                    && self.history.load(Ordering::Relaxed)
                    && (self.recalling.load(Ordering::Relaxed)
                        || state.doc().content().size() <= 2) =>
            {
                self.queue.push(ComposerKey::Older);
                true
            }
            "Tab" if plain => {
                self.queue.push(ComposerKey::TabForward);
                true
            }
            // Shift+Tab outside code: back out of the text, to what is
            // before it (nsh-base's editor would keep it).
            "Tab" if event.shift && !modified && !event.alt => {
                self.queue.push(ComposerKey::TabBack);
                true
            }
            "ArrowDown" if plain && self.recalling.load(Ordering::Relaxed) => {
                self.queue.push(ComposerKey::Newer);
                true
            }
            "Escape" if self.stops.load(Ordering::Relaxed) => {
                self.queue.push(ComposerKey::Stop);
                true
            }
            _ => false,
        }
    }
}

/// Whether `node` is a chip of the text.
fn is_chip(node: &nsh_base::rich_editor::model::Node) -> bool {
    matches!(
        node.ty().name(),
        "mention" | "linkChip" | "quoteChip" | "fileChip"
    )
}

/// The keys around a chip (agentui's `$chipBeside` and `$selectedChip`
/// handlers): an arrow towards one selects it, an arrow from a selected
/// one puts the caret on that side; Return on one opens it (`Some(None)`).
fn chip_keys(state: &EditorState, event: &KeyEvent, plain: bool) -> Option<Option<Transaction>> {
    use nsh_base::rich_editor::state::{NodeSelection, TextSelection};
    if !plain {
        return None;
    }
    let sel = state.selection();
    if let Some(node) = sel.as_node().filter(|n| is_chip(n.node())) {
        let (from, to) = (sel.from(), sel.to());
        let _ = node;
        let caret = |at: usize| {
            let mut tr = state.tr();
            tr.set_selection(TextSelection::create(state.doc(), at, None));
            Some(Some(tr))
        };
        return match event.key.as_str() {
            "ArrowLeft" => caret(from),
            "ArrowRight" => caret(to),
            "Enter" => Some(None),
            _ => None,
        };
    }
    if !sel.empty() {
        return None;
    }
    let back = match event.key.as_str() {
        "ArrowLeft" => true,
        "ArrowRight" => false,
        _ => return None,
    };
    let at = state.doc().resolve(sel.head()).ok()?;
    let node = if back {
        at.node_before()
    } else {
        at.node_after()
    }?;
    if !is_chip(&node) {
        return None;
    }
    let from = if back {
        sel.head() - node.node_size()
    } else {
        sel.head()
    };
    let mut tr = state.tr();
    tr.set_selection(NodeSelection::create(state.doc(), from));
    Some(Some(tr))
}

/// Typing over a selected chip writes after it, not in its place
/// (agentui's).
struct ChipTyping;

impl PluginSpec for ChipTyping {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-chip-typing")
    }

    fn handle_text_input(
        &self,
        state: &EditorState,
        _from: usize,
        _to: usize,
        text: &str,
        dispatch: &mut dyn FnMut(Transaction),
    ) -> bool {
        let sel = state.selection();
        if !sel.as_node().is_some_and(|n| is_chip(n.node())) {
            return false;
        }
        let at = sel.to();
        let mut tr = state.tr();
        tr.insert_text(text, Some(at), Some(at));
        dispatch(tr);
        true
    }
}

/// The secret marked as code where it is in the text (agentui's secret
/// style: `font-mono bg-muted`).
struct SecretMark {
    secret: Arc<Mutex<Option<String>>>,
}

impl PluginSpec for SecretMark {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-secret")
    }

    fn decorations(&self, state: &EditorState) -> Option<DecorationSet> {
        let secret = self.secret.lock().ok()?.clone()?;
        if secret.is_empty() {
            return None;
        }
        let doc = state.doc();
        let mut marks = Vec::new();
        let mut block_at = 0;
        for b in 0..doc.child_count() {
            let block = doc.child(b);
            let mut pos = block_at + 1;
            for i in 0..block.child_count() {
                let node = block.child(i);
                if let Some(t) = node.text() {
                    for (at, _) in t.match_indices(secret.as_str()) {
                        let from = pos + t[..at].encode_utf16().count();
                        let mut attrs = std::collections::BTreeMap::new();
                        attrs.insert("class".to_owned(), Value::from("font-mono bg-muted"));
                        marks.push(Decoration::inline(
                            from,
                            from + secret.encode_utf16().count(),
                            attrs,
                        ));
                    }
                }
                pos += node.node_size();
            }
            block_at += block.node_size();
        }
        (!marks.is_empty()).then(|| DecorationSet::create(doc, marks))
    }
}

/// Markdown styled as it is typed in the expanded editor (agentui's
/// `markdownRuns` and the expanded editor's `data-md` classes): the text
/// stays as typed, each run of a kind decorated: a heading's #s and a list
/// item's marker muted, a heading semibold, code in mono, 20 points a
/// line, inline code in mono; every run of text is 24 points a line over
/// the expanded content's 12, so a blank line is 12, as between paragraphs.
struct MarkdownMarks {
    expanded: Arc<AtomicBool>,
}

/// What a run of a line is (agentui's `MarkdownKind`, or plain).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MdKind {
    Plain,
    Mark,
    Heading,
    Fence,
    FenceEnd,
    Code,
    InlineCode,
}

impl MdKind {
    /// The expanded editor's classes for it.
    fn class(self) -> &'static str {
        match self {
            MdKind::Plain | MdKind::Fence | MdKind::FenceEnd => "leading-6",
            MdKind::Mark => "leading-6 text-subtle-foreground",
            MdKind::Heading => "leading-6 font-semibold",
            MdKind::Code => "leading-5 font-mono text-xs text-muted-foreground",
            MdKind::InlineCode => "leading-6 font-mono text-(length:--text-2sm)",
        }
    }
}

/// A fence's marker (```` ``` ````, `~~~`, three or more) up to three
/// spaces in: its length past the spaces, and the spaces'.
fn md_fence(line: &[char]) -> Option<(usize, usize)> {
    let spaces = line.iter().take_while(|&&c| c == ' ').count();
    if spaces > 3 {
        return None;
    }
    let ch = *line.get(spaces)?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let n = line[spaces..].iter().take_while(|&&c| c == ch).count();
    (n >= 3).then_some((spaces, n))
}

/// A line's runs, each as where it ends (in chars) and its kind (agentui's
/// `markdownRuns`).
fn md_runs(line: &[char], in_code: bool) -> Vec<(usize, MdKind)> {
    let mut runs: Vec<(usize, MdKind)> = Vec::new();
    let mut run = |end: usize, kind: MdKind| {
        let last = runs.last().map_or(0, |r| r.0);
        if end <= last {
            return;
        }
        match runs.last_mut() {
            Some(r) if r.1 == kind => r.0 = end,
            _ => runs.push((end, kind)),
        }
    };
    let n = line.len();
    if in_code {
        let closes = md_fence(line)
            .is_some_and(|(sp, len)| line[sp + len..].iter().all(|c| c.is_whitespace()));
        run(
            n,
            if closes {
                MdKind::FenceEnd
            } else {
                MdKind::Code
            },
        );
        return runs;
    }
    if md_fence(line).is_some() {
        run(n, MdKind::Fence);
        return runs;
    }
    // `^ {0,3}#{1,6}(?:[ \t]+|$)`
    let heading = {
        let sp = line.iter().take_while(|&&c| c == ' ').count();
        let hashes = line[sp.min(n)..].iter().take_while(|&&c| c == '#').count();
        if sp <= 3 && (1..=6).contains(&hashes) {
            let after = sp + hashes;
            let ws = line[after..]
                .iter()
                .take_while(|&&c| c == ' ' || c == '\t')
                .count();
            (ws > 0 || after == n).then_some(after + ws)
        } else {
            None
        }
    };
    if let Some(h) = heading {
        run(h, MdKind::Mark);
        run(n, MdKind::Heading);
        return runs;
    }
    // `^\s*(?:[-*+]|\d{1,9}[.)])[ \t]+`
    let item = {
        let sp = line.iter().take_while(|c| c.is_whitespace()).count();
        let marker = match line.get(sp) {
            Some('-' | '*' | '+') => Some(sp + 1),
            Some(c) if c.is_ascii_digit() => {
                let d = line[sp..].iter().take_while(|c| c.is_ascii_digit()).count();
                matches!(line.get(sp + d), Some('.' | ')'))
                    .then_some(sp + d + 1)
                    .filter(|_| d <= 9)
            }
            _ => None,
        };
        marker.and_then(|m| {
            let ws = line[m..]
                .iter()
                .take_while(|&&c| c == ' ' || c == '\t')
                .count();
            (ws > 0).then_some(m + ws)
        })
    };
    if let Some(i) = item {
        run(i, MdKind::Mark);
    }
    // `` `[^`]+` ``
    let mut at = 0;
    while at < n {
        if line[at] == '`'
            && let Some(len) = line[at + 1..].iter().position(|&c| c == '`')
            && len > 0
        {
            let end = at + 1 + len + 1;
            if at >= item.unwrap_or(0) {
                run(at, MdKind::Plain);
                run(end, MdKind::InlineCode);
            }
            at = end;
            continue;
        }
        at += 1;
    }
    run(n, MdKind::Plain);
    runs
}

impl PluginSpec for MarkdownMarks {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-markdown")
    }

    fn decorations(&self, state: &EditorState) -> Option<DecorationSet> {
        if !self.expanded.load(Ordering::Relaxed) {
            return None;
        }
        // The lines: each a list of pieces, text (where it starts in the
        // document, its chars) or a chip (one char of the line).
        enum Piece {
            Text(usize, Vec<char>),
            Atom,
        }
        // A line: its block's span in the document (none when hard breaks
        // split the block), and its pieces.
        type Line = (Option<(usize, usize)>, Vec<Piece>);
        let doc = state.doc();
        let mut lines: Vec<Line> = Vec::new();
        let mut block_at = 0;
        for b in 0..doc.child_count() {
            let block = doc.child(b);
            let block_end = block_at + block.node_size();
            let mut has_break = false;
            for i in 0..block.child_count() {
                if block.child(i).ty().name() == "hardBreak" {
                    has_break = true;
                    break;
                }
            }
            let block_span = (!has_break).then_some((block_at, block_end));
            lines.push((block_span, Vec::new()));
            let mut pos = block_at + 1;
            for i in 0..block.child_count() {
                let node = block.child(i);
                if let Some(t) = node.text() {
                    lines
                        .last_mut()
                        .unwrap()
                        .1
                        .push(Piece::Text(pos, t.chars().collect()));
                } else if node.ty().name() == "hardBreak" {
                    lines.push((None, Vec::new()));
                } else {
                    lines.last_mut().unwrap().1.push(Piece::Atom);
                }
                pos += node.node_size();
            }
            block_at = block_end;
        }
        let mut marks = Vec::new();
        let mut in_code = false;
        for (block_span, line) in &lines {
            let chars: Vec<char> = line
                .iter()
                .flat_map(|p| match p {
                    Piece::Text(_, t) => t.clone(),
                    Piece::Atom => vec!['\u{fffc}'],
                })
                .collect();
            let runs = md_runs(&chars, in_code);
            let first = runs.first().map(|r| r.1);
            in_code = if in_code {
                first != Some(MdKind::FenceEnd)
            } else {
                first == Some(MdKind::Fence)
            };
            // On macOS CoreText, paragraph strut line-height sets the line box,
            // so blank lines (12pt) and fenced code lines (20pt) set their
            // block's own line-height rather than shrinking the whole editor.
            if let Some((from, to)) = *block_span {
                let block_class = if line.is_empty() {
                    Some("leading-3")
                } else if first == Some(MdKind::Code) {
                    Some("leading-5")
                } else {
                    None
                };
                if let Some(cls) = block_class {
                    let mut attrs = std::collections::BTreeMap::new();
                    attrs.insert("class".to_owned(), Value::from(cls));
                    marks.push(Decoration::node(from, to, attrs));
                }
            }
            // Each text piece, cut where its runs end.
            let mut at = 0;
            for piece in line {
                let Piece::Text(from, text) = piece else {
                    at += 1;
                    continue;
                };
                let (start, end) = (at, at + text.len());
                let mut pos = *from;
                let mut cursor = start;
                for &(run_end, kind) in &runs {
                    if run_end <= cursor {
                        continue;
                    }
                    let stop = run_end.min(end);
                    let units: usize = text[cursor - start..stop - start]
                        .iter()
                        .map(|c| c.len_utf16())
                        .sum();
                    let mut attrs = std::collections::BTreeMap::new();
                    attrs.insert("class".to_owned(), Value::from(kind.class()));
                    marks.push(Decoration::inline(pos, pos + units, attrs));
                    pos += units;
                    cursor = stop;
                    if cursor >= end {
                        break;
                    }
                }
                at = end;
            }
        }
        (!marks.is_empty()).then(|| DecorationSet::create(doc, marks))
    }
}

/// Expanded, a paragraph per line (agentui's Lexical has one; the composer
/// keeps one paragraph of hard breaks otherwise): what puts a hard break in
/// (typing, the app's value, a fence) is followed by its split, so each
/// line is a block of its own, a blank one as tall as the content's line.
struct ExpandedLines {
    expanded: Arc<AtomicBool>,
}

impl PluginSpec for ExpandedLines {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-expanded-lines")
    }

    fn append_transaction(
        &self,
        trs: &[Transaction],
        _old: &EditorState,
        new: &EditorState,
    ) -> Option<Transaction> {
        if !self.expanded.load(Ordering::Relaxed) {
            return None;
        }
        let breaks = hard_breaks(new);
        if breaks.is_empty() {
            return None;
        }
        let mut tr = new.tr();
        if trs.iter().all(|t| !t.add_to_history()) {
            tr.set_add_to_history(false);
        }
        // From the end, so the earlier positions hold.
        for at in breaks.into_iter().rev() {
            tr.delete(at, at + 1).ok()?;
            tr.split(at, 1, None).ok()?;
        }
        Some(tr)
    }
}

/// Where the document's hard breaks are.
fn hard_breaks(state: &EditorState) -> Vec<usize> {
    let doc = state.doc();
    let mut out = Vec::new();
    let mut block_at = 0;
    for b in 0..doc.child_count() {
        let block = doc.child(b);
        let mut pos = block_at + 1;
        for i in 0..block.child_count() {
            let node = block.child(i);
            if node.ty().name() == "hardBreak" {
                out.push(pos);
            }
            pos += node.node_size();
        }
        block_at += block.node_size();
    }
    out
}

/// Collapsed, one paragraph again: each block after the first joined to
/// the one before with a hard break between (not an Undo step).
fn join_lines(composer: ComposerCx, session: &EditorSession) {
    let state = session.state();
    let doc = state.doc();
    if doc.child_count() < 2 {
        return;
    }
    let Some(hard_break) = state.schema().node_type("hardBreak").and_then(|t| {
        t.create(
            None,
            nsh_base::rich_editor::model::Fragment::empty(),
            vec![],
        )
        .ok()
    }) else {
        return;
    };
    // Where each block after the first starts.
    let mut starts = Vec::new();
    let mut at = 0;
    for b in 0..doc.child_count() {
        if b > 0 {
            starts.push(at);
        }
        at += doc.child(b).node_size();
    }
    let mut tr = state.tr();
    tr.set_add_to_history(false);
    for start in starts.into_iter().rev() {
        if tr.join(start, 1).is_err() {
            return;
        }
        // The join leaves `start - 1` as the place between the two texts.
        if tr
            .insert(
                start - 1,
                nsh_base::rich_editor::model::Fragment::from(vec![hard_break.clone()]),
            )
            .is_err()
        {
            return;
        }
    }
    let _ = session.dispatch(tr);
    composer.sync_sink_after(session, &state);
}

/// A paste the app decides on (`ComposerPasteBehavior::Report`): taken
/// before it goes in, reported with its text.
struct PasteReport {
    queue: KeyQueue,
    report: Arc<AtomicBool>,
    /// The app resolves pasted addresses.
    links: Arc<AtomicBool>,
}

impl PluginSpec for PasteReport {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-paste-report")
    }

    fn handle_paste(
        &self,
        _state: &EditorState,
        slice: &nsh_base::rich_editor::model::Slice,
        _dispatch: &mut dyn FnMut(Transaction),
    ) -> bool {
        let content = &slice.content;
        // An address alone, outside code, is a link the app resolves.
        if self.links.load(Ordering::Relaxed) {
            let text = content.text_between(0, content.size(), Some("\n"), None);
            if let Some(url) = links::pasted_url(_state, &text) {
                self.queue.push(ComposerKey::PasteLink(url.to_owned()));
                return true;
            }
        }
        if !self.report.load(Ordering::Relaxed) {
            return false;
        }
        self.queue.push(ComposerKey::Paste(
            content.text_between(0, content.size(), Some("\n"), None),
            fence::in_code(_state),
        ));
        true
    }
}

/// Escape in an opened item's list (the TSX library's `nestedEscape`).
struct NestedEscape {
    queue: KeyQueue,
    nested: Arc<AtomicBool>,
}

impl PluginSpec for NestedEscape {
    fn key(&self) -> PluginKey {
        PluginKey::new("composer-nested-escape")
    }

    fn handle_key_down(
        &self,
        _state: &EditorState,
        event: &KeyEvent,
        _dispatch: &mut dyn FnMut(Transaction),
    ) -> bool {
        if event.key == "Escape" && self.nested.load(Ordering::Relaxed) {
            self.queue.push(ComposerKey::SuggestBack);
            return true;
        }
        false
    }
}

/// The editor's text written over with `text` as one step of its history,
/// the selection from `anchor` to `head` (offsets in UTF-16 units).
fn rewrite(
    state: &EditorState,
    schema: &Schema,
    text: &str,
    anchor: usize,
    head: usize,
) -> Option<Transaction> {
    let doc = schema.node_from_json(&document(text)).ok()?;
    let mut tr = state.tr();
    nsh_base::rich_editor::extensions::history::close_history(&mut tr);
    let size = state.doc().content().size();
    tr.replace_with(0, size, doc.content().clone()).ok()?;
    let new_doc = tr.doc().clone();
    tr.set_selection(nsh_base::rich_editor::state::TextSelection::create(
        &new_doc,
        1 + anchor,
        Some(1 + head),
    ));
    Some(tr)
}

/// agentui's code fences in the plain text: where a line stands in one,
/// and what Return and Tab write there.
mod fence {
    use super::*;

    /// Where a line stands in a code block (agentui's `$fenceOf`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum Kind {
        Open,
        Code,
        Close,
    }

    /// An opening fence's marker (```` ``` ````, `~~~`), up to three
    /// spaces in.
    fn marker(line: &str) -> Option<&str> {
        let rest = line.trim_start_matches(' ');
        if line.len() - rest.len() > 3 {
            return None;
        }
        let ch = rest.chars().next()?;
        if ch != '`' && ch != '~' {
            return None;
        }
        let n = rest.chars().take_while(|&c| c == ch).count();
        (n >= 3).then(|| &rest[..n])
    }

    /// Each line's kind (agentui's `markdownRuns`: in code, a bare fence
    /// closes it; out of it, a fence opens one).
    pub(super) fn kinds(lines: &[&str]) -> Vec<Option<Kind>> {
        let mut in_code = false;
        lines
            .iter()
            .map(|line| {
                if in_code {
                    if marker(line)
                        .is_some_and(|m| line.trim_start_matches(' ')[m.len()..].trim().is_empty())
                    {
                        in_code = false;
                        Some(Kind::Close)
                    } else {
                        Some(Kind::Code)
                    }
                } else if marker(line).is_some() {
                    in_code = true;
                    Some(Kind::Open)
                } else {
                    None
                }
            })
            .collect()
    }

    fn units(s: &str) -> usize {
        s.encode_utf16().count()
    }

    /// The line holding UTF-16 offset `at`, and where each line starts.
    fn line_at(lines: &[&str], at: usize) -> (usize, Vec<usize>) {
        let mut starts = Vec::with_capacity(lines.len());
        let mut start = 0;
        for line in lines {
            starts.push(start);
            start += units(line) + 1;
        }
        let i = starts.iter().rposition(|&s| s <= at).unwrap_or(0);
        (i, starts)
    }

    /// The text from UTF-16 offset `from` (a char boundary).
    fn split_at_units(s: &str, at: usize) -> (&str, &str) {
        let mut n = 0;
        for (i, c) in s.char_indices() {
            if n >= at {
                return s.split_at(i);
            }
            n += c.len_utf16();
        }
        (s, "")
    }

    /// Whether the caret is in a code block (agentui's `$fenceOf`).
    pub(super) fn in_code(state: &EditorState) -> bool {
        let text = text_of(state);
        let lines: Vec<&str> = text.split('\n').collect();
        let kinds = kinds(&lines);
        let at = state.selection().from().saturating_sub(1);
        let (i, _) = line_at(&lines, at);
        matches!(kinds.get(i), Some(Some(Kind::Code | Kind::Open)))
    }

    /// What Return (`enter`) or Tab writes in a fence: the new text and
    /// selection, or `None` outside one.
    pub(super) fn key(
        state: &EditorState,
        enter: bool,
        shift: bool,
    ) -> Option<(String, usize, usize)> {
        // Plain text in one paragraph only (no mention: an atom is one
        // position with no text).
        if state.doc().child_count() != 1
            || state.doc().content().size() != 2 + text_of(state).encode_utf16().count()
        {
            return None;
        }
        let text = text_of(state);
        let sel = state.selection();
        let (anchor, head) = (sel.anchor().saturating_sub(1), sel.head().saturating_sub(1));
        let (from, to) = (anchor.min(head), anchor.max(head));
        let lines: Vec<&str> = text.split('\n').collect();
        let kinds = kinds(&lines);
        let (i, starts) = line_at(&lines, from);
        let collapsed = from == to;
        let insert = |at: usize, end: usize, what: &str| {
            let (before, _) = split_at_units(&text, at);
            let (_, after) = split_at_units(&text, end);
            let caret = at + units(what);
            (format!("{before}{what}{after}"), caret, caret)
        };
        if enter {
            let kind = kinds[i]?;
            let blank = |j: usize| lines[j].trim().is_empty();
            let next = kinds.get(i + 1).copied();
            if collapsed
                && kind == Kind::Code
                && blank(i)
                && i > 0
                && kinds[i - 1] == Some(Kind::Code)
                && blank(i - 1)
                && (i + 1 == lines.len() || next == Some(Some(Kind::Close)))
            {
                let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
                if i + 1 == lines.len() {
                    let open = (0..i - 1).rev().find(|&j| kinds[j] == Some(Kind::Open));
                    let Some(m) = open.and_then(|j| marker(lines[j])) else {
                        return Some(insert(from, to, "\n"));
                    };
                    out.splice(i - 1..=i, [m.to_string(), String::new()]);
                } else {
                    out.drain(i - 1..=i);
                    out.insert(i, String::new());
                }
                // The caret on the empty line after the closing fence.
                let caret: usize = out[..i].iter().map(|l| units(l) + 1).sum();
                return Some((out.join("\n"), caret, caret));
            }
            if kind == Kind::Close && collapsed && from == starts[i] + units(lines[i]) {
                return Some(insert(from, to, "\n"));
            }
            let indent = if !shift && kind == Kind::Code && collapsed {
                let l = lines[i];
                &l[..l.len() - l.trim_start_matches([' ', '\t']).len()]
            } else {
                ""
            };
            return Some(insert(from, to, &format!("\n{indent}")));
        }
        // Tab: only where every line it touches is code.
        let (last, _) = line_at(&lines, to);
        if !(i..=last).all(|j| kinds[j] == Some(Kind::Code)) {
            return None;
        }
        if collapsed && !shift {
            return Some(insert(from, to, "  "));
        }
        let mut out = String::new();
        let (mut new_anchor, mut new_head) = (anchor, head);
        let mut shift_by: isize = 0;
        for (j, line) in lines.iter().enumerate() {
            if j > 0 {
                out.push('\n');
            }
            let start = starts[j];
            if j < i || j > last {
                out.push_str(line);
                continue;
            }
            let removed = if shift {
                if line.starts_with("  ") {
                    2
                } else if line.starts_with('\t') || line.starts_with(' ') {
                    1
                } else {
                    0
                }
            } else {
                0
            };
            let added = if !shift && !line.is_empty() { 2 } else { 0 };
            if added > 0 {
                out.push_str("  ");
            }
            out.push_str(&line[removed..]);
            let end = start + units(line);
            let fix = |p: usize| -> Option<usize> {
                (p >= start && p <= end).then(|| {
                    let off = p - start;
                    ((start as isize + shift_by) as usize) + off.saturating_sub(removed) + added
                })
            };
            if let Some(a) = fix(anchor) {
                new_anchor = a;
            }
            if let Some(h) = fix(head) {
                new_head = h;
            }
            shift_by += added as isize - removed as isize;
        }
        Some((out, new_anchor, new_head))
    }
}

/// A JSON object of `pairs`.
fn object(pairs: Vec<(&str, Value)>) -> Value {
    pairs.into_iter().collect()
}

/// The editor's document of plain text: one paragraph, its lines broken
/// by hard breaks (so the text box's value, the blocks' text joined, keeps
/// its line breaks).
fn document(text: &str) -> Value {
    document_of(&[ComposerPart::text(text.to_owned())])
}

/// The editor's document of a value's text and mentions.
fn document_of(parts: &[ComposerPart]) -> Value {
    let mut inline = Vec::new();
    for part in parts {
        if let Some(chip) = chips::node_json(part) {
            inline.push(chip);
            continue;
        }
        if let Some(m) = &part.mention {
            inline.push(object(vec![
                ("type", Value::from("mention")),
                (
                    "attrs",
                    object(vec![
                        ("id", Value::from(m.id.as_ref())),
                        ("label", Value::from(m.label.as_ref())),
                        ("mentionSuggestionChar", Value::from(m.trigger.as_ref())),
                    ]),
                ),
            ]));
            continue;
        }
        let Some(text) = &part.text else { continue };
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                inline.push(object(vec![("type", Value::from("hardBreak"))]));
            }
            if !line.is_empty() {
                inline.push(object(vec![
                    ("type", Value::from("text")),
                    ("text", Value::from(line)),
                ]));
            }
        }
    }
    let mut p = vec![("type", Value::from("paragraph"))];
    if !inline.is_empty() {
        p.push(("content", Value::Array(inline)));
    }
    object(vec![
        ("type", Value::from("doc")),
        ("content", Value::Array(vec![object(p)])),
    ])
}

/// The plain text of the editor's document: its line breaks (and the
/// paragraphs a paste may make) as `\n`.
fn text_of(state: &EditorState) -> String {
    let doc = state.doc();
    doc.text_between(0, doc.content().size(), Some("\n"), None)
}

/// A sent message recalled (agentui's `Recall`).
#[derive(Debug, Clone, PartialEq)]
struct Recall {
    index: usize,
    draft: ComposerValue,
    shown: ComposerValue,
}

/// The editor's text and mentions as a value (agentui's `$readValue`).
fn read_value(state: &EditorState) -> ComposerValue {
    read_doc(state.doc())
}

/// A document's text and mentions as a value.
fn read_doc(doc: &nsh_base::rich_editor::model::Node) -> ComposerValue {
    // Plain text, the common case: no atoms to look for.
    let mut out: ComposerValue = Vec::new();
    let mut text = String::new();
    for b in 0..doc.child_count() {
        let block = doc.child(b);
        if b > 0 {
            text.push('\n');
        }
        for i in 0..block.child_count() {
            let node = block.child(i);
            if let Some(t) = node.text() {
                text.push_str(t);
            } else if node.ty().name() == "mention" {
                if !text.is_empty() {
                    out.push(ComposerPart::text(std::mem::take(&mut text)));
                }
                let attr = |k: &str| -> SharedString {
                    node.attrs()
                        .get(k)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                        .into()
                };
                out.push(ComposerPart::mention(ComposerMention {
                    id: attr("id"),
                    label: attr("label"),
                    trigger: attr("mentionSuggestionChar"),
                }));
            } else if node.ty().name() == "hardBreak" {
                text.push('\n');
            } else if let Some(part) = chips::part_of(node) {
                if !text.is_empty() {
                    out.push(ComposerPart::text(std::mem::take(&mut text)));
                }
                out.push(part);
            }
        }
    }
    if !text.is_empty() {
        out.push(ComposerPart::text(text));
    }
    out
}

/// What the composer's parts share (agentui's `ComposerContext`).
#[derive(Clone, Copy)]
pub struct ComposerCx {
    value: Memo<ComposerValue>,
    status: Memo<ComposerStatus>,
    disabled: Memo<bool>,
    submit_disabled: Memo<bool>,
    follow_up: Memo<ComposerFollowUp>,
    editing: Memo<ComposerEditing>,
    labels: Memo<ComposerLabels>,
    submit_on_enter: Memo<bool>,
    /// The test ids' stem (`"composer"`, or the app's `testID`).
    prefix: Memo<SharedString>,
    /// ⌘/Ctrl held as the submit button was pressed.
    click_interrupt: Signal<bool>,
    /// Compact: on one line at rest, on two rows in use (agentui's
    /// `oneLine`, or under 448 points of its own width).
    compact: Memo<bool>,
    /// On one line: compact, not in use, empty, not editing.
    line: Memo<bool>,
    /// Something to send, a response running or an edit (agentui's
    /// `sendable`).
    sendable: Memo<bool>,
    /// In use: its editor focused, or its sheet open, since.
    in_use: Signal<bool>,
    /// Counter invalidated whenever focus or an editor edit cancels a pending
    /// idle-collapse timer.
    checks: Stored<u64>,
    /// The compact add button's sheet (or a folded toolbar's options) is open.
    sheet: Signal<bool>,
    /// Its tools folded behind the options button (agentui's
    /// `ComposerOptions`): compact, or `fold_tools` under 448 points, or
    /// a measured row that does not fit (`fold_level`).
    folded: Memo<bool>,
    /// How far a measured row of tools folded (agentui's `useToolbarFold`).
    fold_level: Signal<u8>,
    /// A measured row of tools is there (`ComposerTools` `measure`).
    measured: Signal<bool>,
    /// Voice controls in its toolbar (agentui's `voices`).
    voices: Signal<u32>,
    /// Why the last send failed.
    error: Memo<Option<SharedString>>,
    /// The compact add button.
    sheet_trigger: ElementRef,
    select_rows: Signal<Vec<SelectRow>>,
    /// Its end column, stop and send (agentui's `data-input-group-end`).
    end_column: ElementRef,
    /// Its frame, and its width: on a touch screen the lists span it.
    frame: ElementRef,
    /// Bumped as it is laid out again (it grew, or moved): what stands
    /// against it measures again.
    laid_out: Signal<u64>,
    width: Signal<f32>,
    /// Sent messages, newest first (agentui's `history`).
    history: Memo<Vec<ComposerValue>>,
    /// The sent message recalled: which, and the draft before.
    recall: Signal<Option<Recall>>,
    /// The secret found in the text.
    secret: Memo<Option<ComposerSecret>>,
    /// What the trigger lists offer.
    suggestions: Memo<Vec<ComposerSuggestion>>,
    /// Whether the app's search is done.
    suggestion_status: Memo<ComposerSuggestionStatus>,
    /// The lists' titles by trigger.
    suggestion_titles: Memo<Vec<ComposerSuggestionTitle>>,
    /// A trigger's list is open: Return chooses, it does not send.
    suggesting: Signal<bool>,
    /// A suggestion that runs was chosen.
    execute: Stored<Rc<dyn Fn(SharedString)>>,
    /// The open items' ids changed.
    path_change: Stored<Rc<dyn Fn(Vec<SharedString>)>>,
    /// The active suggestion query changed (`None` when closed).
    query_change: Stored<Rc<dyn Fn(Option<SharedString>)>>,
    /// Optional custom word counter for the expanded header (Rust callers).
    count_words: Memo<Option<CountWords>>,
    /// Optional explicit word count override (TSX `countWords` callers).
    word_count: Memo<Option<f64>>,
    /// Optional custom renderer for mention chips in the editor.
    render_mention: Memo<Option<Renderer<ComposerMention>>>,
    /// Expanded preview Markdown options.
    preview_math: Memo<bool>,
    preview_code_wrap: Memo<bool>,
    /// Dismissal of inline completion via Escape.
    dismiss_completion: Stored<Rc<dyn Fn()>>,
    set_value: Stored<Rc<dyn Fn(ComposerValue)>>,
    submit: Stored<Rc<dyn Fn(bool)>>,
    stop: Stored<Rc<dyn Fn()>>,
    escape: Stored<Rc<dyn Fn()>>,
    add_files: Stored<Rc<dyn Fn(ComposerAddFiles)>>,
    /// Sends a talk take's words.
    talk: Stored<Rc<dyn Fn(ComposerValue)>>,
    session: Stored<Option<EditorSession>>,
    /// Its editor has the focus.
    editor_focused: Signal<bool>,
    /// The expanded editor: open, on its preview, and whether the text is
    /// past its eight lines.
    expanded: Signal<bool>,
    preview: Signal<bool>,
    overflowing: Signal<bool>,
    /// A file's tile or card opens it; a failed one offers Retry.
    opens_attachments: Memo<bool>,
    retries_attachments: Memo<bool>,
    /// The text can be expanded.
    expandable: Memo<bool>,
    /// Where files go, and those kept in the row while they go in the text.
    placement: Memo<ComposerPlacement>,
    row: Signal<Vec<SharedString>>,
    /// Pastes are reported.
    reports_paste: Memo<bool>,
    paste: Stored<Rc<dyn Fn(ComposerPaste)>>,
    /// The text's box, where a drop goes in the text.
    editor_box: ElementRef,
    editor: ComponentRef<RichEditor>,
    /// Files are dragged over it.
    dragging: Signal<bool>,
    /// The takeover it is in.
    takeover: Option<takeover::TakeoverCx>,
    /// Emits `ComposerEvent::Typed` on real editor edits (distinct from
    /// programmatic mutations and the automatic clear after submit).
    typed: Stored<Rc<dyn Fn()>>,
    /// Opens or retries a file: its id.
    open_attachment: Stored<Rc<dyn Fn(SharedString)>>,
    retry_attachment: Stored<Rc<dyn Fn(SharedString)>>,
    /// A link's card opens it in the app; a quote's card opens it.
    opens_links: Memo<bool>,
    opens_quotes: Memo<bool>,
    open_link: Stored<Rc<dyn Fn(ComposerLink)>>,
    open_quote: Stored<Rc<dyn Fn(ComposerQuote)>>,
    /// The app's icon of a link with a kind.
    render_link_icon: Memo<Option<Renderer<ComposerLink>>>,
    /// The levels the preview's headings sit below the page's.
    preview_heading_offset: Memo<f64>,
    /// The app's suggested ending, and its taking.
    completion: Memo<Option<SharedString>>,
    accept_completion: Stored<Rc<dyn Fn()>>,
    /// Last value emitted by local edits or synced from a controlled prop.
    last_emitted: Stored<ComposerValue>,
    /// Whether controlled updates arrive via atomic `revisioned_value`.
    revisioned: Memo<bool>,
    /// Pasted addresses are resolved by the app; the address pasted.
    resolves_links: Memo<bool>,
    resolve_link: Stored<Rc<dyn Fn(SharedString)>>,
    links: links::Links,
    /// A voice take (ComposerVoice's).
    voice: VoiceCx,
}

impl ComposerCx {
    /// Refreshes the native field's context after a direct session edit.
    fn sync_sink_after(self, session: &EditorSession, before: &EditorState) {
        let after = session.state();
        if before.selection() != after.selection() || before.doc() != after.doc() {
            self.sync_sink();
        }
    }

    fn sync_sink(self) {
        if os() == nsh_core::platform::Os::MacOs
            && let Some(api) = self.editor.api::<RichEditorApi>()
        {
            let selection = api.selection();
            if selection.kind == "text" {
                api.set_selection(selection.anchor, selection.head);
            }
        }
    }

    /// Whether a file shows in the row, not in the text.
    fn in_row(self, a: &ComposerAttachment) -> bool {
        untracked(|| self.placement.get()) == ComposerPlacement::Row
            || self.row.with_untracked(|r| r.contains(&a.id))
    }

    /// What the text holds of a value.
    fn editor_parts(self, value: &[ComposerPart]) -> ComposerValue {
        in_editor(value, |a| !self.in_row(a))
    }

    fn focus(self) {
        if let Some(s) = self.session.with(|s| s.clone()) {
            s.focus();
        }
    }

    /// Marks the composer active from focus or an editor edit, cancelling any
    /// pending idle-collapse timer (including a touch outside-press timer).
    fn mark_in_use(self) {
        self.checks.replace(self.checks.with(|n| *n + 1));
        self.in_use.set(true);
    }

    fn set_value(self, v: ComposerValue) {
        let f = self.set_value.with(|f| f.clone());
        f(v);
    }

    /// `"{prefix}:{part}"`, a part's test id.
    fn id(self, part: &str) -> String {
        format!("{}:{part}", untracked(|| self.prefix.get()))
    }

    /// Whether Escape is the composer's: a recall to end, a response to
    /// stop, an edit to cancel.
    fn takes_escape(self) -> bool {
        self.recall.with(Option::is_some)
            || self.expanded.get()
            || self.status.get() == ComposerStatus::Running
            || self.editing.get() != ComposerEditing::None
    }

    /// Shows the sent message `index` (newest first), or the draft again
    /// (agentui's `show`).
    fn show_recalled(self, index: Option<usize>) {
        let current = self.recall.get_untracked();
        let draft = current
            .as_ref()
            .map_or_else(|| untracked(|| self.value.get()), |r| r.draft.clone());
        let shown = index
            .and_then(|i| untracked(|| self.history.with(|h| h.get(i).cloned())))
            .unwrap_or_else(|| draft.clone());
        self.recall.set(index.map(|index| Recall {
            index,
            draft,
            shown: shown.clone(),
        }));
        self.set_value(shown);
    }

    /// Up (`older`) or Down while recalling.
    fn recall_step(self, older: bool) {
        let count = untracked(|| self.history.with(Vec::len));
        let at = self.recall.with_untracked(|r| r.as_ref().map(|r| r.index));
        let next = match (older, at) {
            (true, None) => Some(0),
            (true, Some(i)) => Some((i + 1).min(count.saturating_sub(1))),
            (false, Some(0)) | (false, None) => None,
            (false, Some(i)) => Some(i - 1),
        };
        if count > 0 {
            self.show_recalled(next);
        }
    }
}

fn composer_cx() -> ComposerCx {
    use_context::<ComposerCx>().expect("a Composer part outside its Composer")
}

/// A custom word counter (`count_words`).
type CountWords = crate::func::Func<dyn Fn(SharedString) -> f64>;

/// The props of [`Composer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerProps {
    /// What it holds (controlled synchronously; `default_value` without it or
    /// `revisioned_value`).
    pub value: Prop<Option<ComposerValue>>,
    /// Controlled draft paired atomically with its revision
    /// ([`ComposerRevisionedValue`]), copying React Native's `TextInput`
    /// `mostRecentEventCount` / `nsh`'s `InputValue::count` single-allocator
    /// model:
    ///
    /// - Only `Composer` increments the wrapping `u32` revision counter, on
    ///   every local edit (typing, IME commit, paste, recall, row attachment
    ///   add/remove, [`ComposerMethods::replace`], and the clear after submit).
    ///   The parent never allocates or advances revisions.
    /// - Every [`ComposerEvent::ValueChange`] carries `(value, revision)` as
    ///   one atomic event; the parent echoes back the latest revision it has
    ///   seen paired with its value.
    /// - A controlled value is accepted iff `revision == current_revision`
    ///   (wrapping equality avoids `u32` saturation). Any older revision—or a
    ///   parent intent issued while local edits are in flight—is dropped
    ///   without changing the reconciled draft, editor, send eligibility, or
    ///   submit payload, matching React Native's `TextInput`.
    /// - An equal-revision value that differs from the draft is applied as a
    ///   parent intent (trim, external replace, restore, reset when caught up)
    ///   without advancing the counter.
    /// - Clearing after submit happens inside `Composer` as a local edit (new
    ///   revision), so delayed pre-submit echoes cannot resurrect the draft.
    pub revisioned_value: Prop<Option<ComposerRevisionedValue>>,
    /// What it holds at first, uncontrolled.
    #[prop(default)]
    pub default_value: Prop<ComposerValue>,
    /// What a response is doing (default ready).
    #[prop(default)]
    pub status: Prop<ComposerStatus>,
    /// What a message sent while a response runs does (default send).
    #[prop(default)]
    pub follow_up: Prop<ComposerFollowUp>,
    /// Nothing can be written or sent.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Nothing can be sent (an upload pending); writing goes on.
    #[prop(default)]
    pub submit_disabled: Prop<bool>,
    /// Return sends (default: on a desktop; a newline on a touch screen).
    pub submit_on_enter: Prop<Option<bool>>,
    /// What it edits: a sent message (a shelf says so, Save), a queued one
    /// (Update), or nothing (default).
    #[prop(default)]
    pub editing: Prop<ComposerEditing>,
    /// Why the last send failed, in grey under it (agentui's `error`); empty,
    /// nothing shows.
    pub error: Prop<Option<SharedString>>,
    /// The error's row offers Retry (TSX: whether `onRetry` is given).
    #[prop(default)]
    pub retryable: Prop<bool>,
    /// The editing shelf offers Cancel (TSX: whether `onCancelEdit` is
    /// given).
    #[prop(default)]
    pub cancellable: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ComposerLabels>,
    /// On one line at rest, two rows in use; unset, so under 448 points
    /// of its own width (agentui's `oneLine`).
    pub one_line: Prop<Option<bool>>,
    /// Its tools fold behind the options button under 448 points of its
    /// width, on two rows too (the TSX library's `foldTools`; agentui's
    /// fold under 24rem of toolbar, or where they do not fit).
    #[prop(default)]
    pub fold_tools: Prop<bool>,
    /// Shelves over it (agentui's `ComposerShelf`s, its first children).
    pub shelves: Prop<Option<Slot>>,
    /// What goes at the top of its frame, over the text (a project's and
    /// its place's line).
    pub context: Prop<Option<Slot>>,
    /// A popup of the app's tools is open: it stays in use (agentui reads
    /// `[aria-expanded=true]` in it).
    #[prop(default)]
    pub popup_open: Prop<bool>,
    /// Rows of the app's own after those (a picker in place of a row,
    /// agentui's `ComposerOptionsItem` children).
    pub tool_content: Prop<Option<Slot>>,
    /// Custom row renderer for `tool_items` entries with `content: true`,
    /// preserving interleaved row/content order in the folded sheet.
    pub render_tool_content: Prop<Option<Renderer<SharedString>>>,
    /// Where toolbar popups anchor (`Composer` frame by default, or `Trigger`).
    #[prop(default)]
    pub popups: Prop<ComposerPopups>,
    /// Optional custom word counter for the expanded draft header (Rust).
    pub count_words: Prop<Option<CountWords>>,
    /// Optional explicit word count for the expanded draft header (TSX).
    pub word_count: Prop<Option<f64>>,
    /// Optional custom renderer for mention chips inside the editor.
    pub render_mention: Prop<Option<Renderer<ComposerMention>>>,
    /// The compact sheet's rows for the tools its toolbar folds away.
    #[prop(default)]
    pub tool_items: Prop<Vec<ComposerToolItem>>,
    /// The compact sheet offers Upload files (TSX: whether `onAttach` is
    /// given); pressed, the `Attach` event.
    #[prop(default)]
    pub attachable: Prop<bool>,
    /// Upload files is unavailable (a file limit reached).
    #[prop(default)]
    pub attach_disabled: Prop<bool>,
    /// A secret the app found in the text (agentui's `detectSecret`): a
    /// shelf offers to save it, and it is marked as code in the text.
    pub secret: Prop<Option<ComposerSecret>>,
    /// The shelf offers to save it (TSX: whether `onSaveSecret` is given).
    #[prop(default)]
    pub secret_savable: Prop<bool>,
    /// What `@`, `#`, `/` (and the items' own triggers) list as they are
    /// typed.
    #[prop(default)]
    pub suggestions: Prop<Vec<ComposerSuggestion>>,
    /// Whether the app's search for suggestions is done.
    #[prop(default)]
    pub suggestion_status: Prop<ComposerSuggestionStatus>,
    /// Each trigger's list's title (default "Files").
    #[prop(default)]
    pub suggestion_titles: Prop<Vec<ComposerSuggestionTitle>>,
    /// Sent messages, newest first: Up on an empty box recalls them, Down
    /// comes back, Escape returns to the draft.
    #[prop(default)]
    pub history: Prop<Vec<ComposerValue>>,
    /// Where files go: the row (default) or the text.
    #[prop(default)]
    pub attachment_placement: Prop<ComposerPlacement>,
    /// What a paste does.
    #[prop(default)]
    pub paste_behavior: Prop<ComposerPasteBehavior>,
    /// Past eight lines, the text can be expanded (default).
    #[prop(default = true)]
    pub expandable: Prop<bool>,
    /// A file's tile or card opens it (TSX: whether `onOpenAttachment` is
    /// given); pressed, the `OpenAttachment` event.
    #[prop(default)]
    pub opens_attachments: Prop<bool>,
    /// A failed file offers Retry (TSX: whether `onRetryAttachment` is
    /// given); pressed, the `RetryAttachment` event.
    #[prop(default)]
    pub retries_attachments: Prop<bool>,
    /// A link card's Open is the app's (TSX: whether `onOpenLink` is
    /// given): the `OpenLink` event; without it the system opens it.
    #[prop(default)]
    pub opens_links: Prop<bool>,
    /// A quote's card offers Open (agentui: whether `onOpenQuote` is
    /// given): the `OpenQuote` event, Return on the selected quote too.
    #[prop(default)]
    pub opens_quotes: Prop<bool>,
    /// The icon of a link with a `kind`, in its chip and card (agentui's
    /// `renderLinkIcon`); its site's icon, or a globe, without it.
    pub render_link_icon: Prop<Option<Renderer<ComposerLink>>>,
    /// The levels the expanded preview's headings sit below the page's
    /// (agentui's `previewProps.headingOffset`, Markdown's).
    #[prop(default)]
    pub preview_heading_offset: Prop<f64>,
    /// Enable math rendering in the expanded Markdown preview.
    #[prop(default)]
    pub preview_math: Prop<bool>,
    /// Wrap long code lines in the expanded Markdown preview.
    #[prop(default)]
    pub preview_code_wrap: Prop<bool>,
    /// How the text goes on, the app's: shown in grey after the caret
    /// while it is at the end; Tab takes it (`CompletionAccept`).
    pub completion: Prop<Option<SharedString>>,
    /// An address pasted alone is a link chip the app resolves (TSX:
    /// whether `resolveLink` is given): the `ResolveLink` event, answered
    /// with the `resolved` method; a bar offers a preview or plain text.
    #[prop(default)]
    pub resolves_links: Prop<bool>,
    /// Its test id, and its parts' stem (`"{testID}:editor"`; default
    /// `"composer"`).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Its parts: ComposerAttachments, ComposerEditor, ComposerToolbar.
    pub children: Prop<Children>,
}

/// The events of a [`Composer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerEvent {
    /// What it holds changed (`onValueChange`), carrying `(value, revision)`
    /// atomically as one event. `revision` is the composer's wrapping `u32`
    /// local edit counter (React Native's `nativeEventCount`), echoed back
    /// through `revisioned_value` by async controlled hosts.
    #[args(value, revision)]
    ValueChange(ComposerValue, u32),
    /// The user edited text in the editor (`onTyped`), distinct from
    /// programmatic mutations and the automatic clear after submit.
    Typed,
    /// A message was sent (`onSubmit`).
    #[args(submission)]
    Submit(ComposerSubmission),
    /// Stop the running response (`onStop`).
    Stop,
    /// Files were pasted, for the app to add (`onAddFiles`).
    #[args(event)]
    AddFiles(ComposerAddFiles),
    /// The edit was cancelled (`onCancelEdit`).
    CancelEdit,
    /// Send again after the error (`onRetry`).
    Retry,
    /// Its `pickFiles` method was called, or the sheet's Upload files
    /// pressed: the app picks files.
    Attach,
    /// A row of the compact sheet was pressed: its tool's id.
    #[args(id)]
    ToolPress(SharedString),
    /// The secret is kept as text.
    #[args(secret)]
    KeepSecret(ComposerSecret),
    /// Save the secret (the app replaces it in the value).
    #[args(secret)]
    SaveSecret(ComposerSecret),
    /// A suggestion that runs was chosen: its id.
    #[args(id)]
    SuggestionExecute(SharedString),
    /// The suggestions opened on an item's own, or went back: the ids of
    /// those open, outermost first.
    #[args(path)]
    SuggestionPathChange(Vec<SharedString>),
    /// The active suggestion query changed (`None` when the list closes).
    #[args(query)]
    SuggestionQueryChange(Option<SharedString>),
    /// A file's tile or card was pressed: its id.
    #[args(id)]
    OpenAttachment(SharedString),
    /// A failed file's Retry was pressed: its id.
    #[args(id)]
    RetryAttachment(SharedString),
    /// The suggested ending was taken (Tab): it is in the text.
    CompletionAccept,
    /// The suggested ending was dismissed (Escape).
    CompletionDismiss,
    /// An address was pasted, with `resolves_links`: the app answers with
    /// the `resolved` method.
    #[args(url)]
    ResolveLink(SharedString),
    /// A link card's Open, with `opens_links`.
    #[args(link)]
    OpenLink(ComposerLink),
    /// A quote card's Open, with `opens_quotes`.
    #[args(quote)]
    OpenQuote(ComposerQuote),
    /// A paste, with `ComposerPasteBehavior::Report`: nothing went in.
    #[args(paste)]
    Paste(ComposerPaste),
    /// Files were dropped on it, for the app to read and add (`insert` in
    /// the text, `attach` in the row).
    #[args(drop)]
    DropFiles(ComposerDrop),
}

/// The methods of a [`Composer`] (agentui's `actionsRef`).
pub struct ComposerMethods {
    cx: ComposerCx,
    attach: Rc<dyn Fn()>,
}

#[methods]
impl ComposerMethods {
    /// Gives the editor the keyboard focus.
    pub fn focus(&self) {
        self.cx.focus();
    }

    /// The app's answer for a pasted address (`ResolveLink`): its details,
    /// or none when it could not tell (the chip becomes its address).
    pub fn resolved(&self, url: String, link: Option<ComposerLink>) {
        links::settle(self.cx, &url, link);
    }

    /// Writes `text` at the caret, over the selection, and focuses it.
    pub fn insert_text(&self, text: String) {
        if untracked(|| self.cx.disabled.get()) {
            return;
        }
        if let Some(s) = self.cx.session.with(|s| s.clone()) {
            let state = s.state();
            let mut tr = state.tr();
            tr.insert_text(&text, None, None);
            let _ = s.dispatch(tr);
            self.cx.sync_sink_after(&s, &state);
            s.focus();
        }
    }

    /// Writes `parts` (text and mentions) at the caret, over the
    /// selection, and focuses it (agentui's `insert`).
    pub fn insert(&self, parts: Vec<ComposerPart>) {
        if untracked(|| self.cx.disabled.get()) {
            return;
        }
        let Some(s) = self.cx.session.with(|s| s.clone()) else {
            return;
        };
        // Files the row takes go there; the rest at the caret.
        let row: Vec<ComposerPart> = parts
            .iter()
            .filter(|p| p.attachment.as_ref().is_some_and(|a| self.cx.in_row(a)))
            .cloned()
            .collect();
        let state = s.state();
        let Ok(doc) = state
            .schema()
            .node_from_json(&document_of(&self.cx.editor_parts(&parts)))
        else {
            return;
        };
        if !row.is_empty() {
            self.attach(row);
        }
        let content = doc.child(0).content().clone();
        let sel = state.selection();
        let mut tr = state.tr();
        if tr.replace_with(sel.from(), sel.to(), content).is_ok() {
            let end = tr.mapping.map(sel.to(), 1);
            let new_doc = tr.doc().clone();
            tr.set_selection(nsh_base::rich_editor::state::TextSelection::create(
                &new_doc, end, None,
            ));
            let _ = s.dispatch(tr);
            self.cx.sync_sink_after(&s, &state);
        }
        s.focus();
    }

    /// Selects from `start` to `end`, in characters of its text; equal,
    /// the caret.
    pub fn set_selection(&self, start: u32, end: u32) {
        if let Some(s) = self.cx.session.with(|s| s.clone()) {
            let state = s.state();
            let doc = state.doc();
            let (from, to) = (
                text_position(&state, start as usize),
                text_position(&state, end as usize),
            );
            let mut tr = state.tr();
            tr.set_selection(nsh_base::rich_editor::state::TextSelection::create(
                doc,
                from,
                Some(to),
            ));
            let _ = s.dispatch(tr);
            self.cx.sync_sink_after(&s, &state);
        }
    }

    /// Puts files in the row over the text, after those there, whatever
    /// the placement (agentui's row).
    pub fn attach(&self, parts: Vec<ComposerPart>) {
        let files: Vec<ComposerPart> = parts
            .into_iter()
            .filter(|p| p.attachment.is_some())
            .collect();
        if files.is_empty() {
            return;
        }
        if untracked(|| self.cx.placement.get()) == ComposerPlacement::Inline {
            self.cx.row.update(|r| {
                r.extend(
                    files
                        .iter()
                        .filter_map(|p| p.attachment.as_ref().map(|a| a.id.clone())),
                )
            });
        }
        let value = untracked(|| self.cx.value.get());
        let at = value
            .iter()
            .rposition(|p| p.attachment.as_ref().is_some_and(|a| self.cx.in_row(a)))
            .map_or(0, |i| i + 1);
        let mut next = value;
        for (i, f) in files.into_iter().enumerate() {
            next.insert(at + i, f);
        }
        self.cx.set_value(next);
    }

    /// Replaces the draft as a local edit (for example when saving a detected
    /// secret into a replacement chip), allocating a fresh revision under the
    /// single-allocator protocol so delayed pre-replacement echoes are dropped.
    pub fn replace(&self, parts: Vec<ComposerPart>) {
        if untracked(|| self.cx.disabled.get()) {
            return;
        }
        self.cx.set_value(parts);
    }

    /// Asks the app for files, as the add button does (agentui's
    /// `pickFiles`); nothing while it is disabled.
    pub fn pick_files(&self) {
        if !untracked(|| self.cx.disabled.get()) {
            (self.attach)();
        }
    }
}

/// The document position of the `at`th character of the plain text (one
/// paragraph, its line breaks hard breaks of one position).
fn text_position(state: &EditorState, at: usize) -> usize {
    let text = text_of(state);
    let mut pos = 1;
    for (i, c) in text.chars().enumerate() {
        if i == at {
            return pos;
        }
        pos += c.len_utf16();
    }
    pos
}

/// agentui's `Composer`: a form, its frame floating, 16-point corners, no
/// border and a soft shadow; its parts in a column; a shelf over it while
/// a sent message is edited, an error's line under it.
#[component(methods = ComposerMethods)]
pub fn Composer(props: ComposerProps, cx: Scope<ComposerEvent>) -> impl IntoElement {
    let own = signal(untracked(|| props.default_value.get()));
    let draft = signal(untracked(|| {
        props
            .revisioned_value
            .get()
            .map(|rv| rv.value)
            .or_else(|| props.value.get())
            .unwrap_or_else(|| own.get())
    }));
    let revisioned = computed(move || props.revisioned_value.get().is_some());
    let value = computed(move || {
        if revisioned.get() {
            draft.get()
        } else {
            props.value.get().unwrap_or_else(|| own.get())
        }
    });
    let initial_rev = untracked(|| props.revisioned_value.get().map_or(0, |rv| rv.revision));
    let edit_count = stored(initial_rev);
    let last_emitted = stored(untracked(|| value.get()));
    let status = computed(move || props.status.get());
    let disabled = computed(move || props.disabled.get());
    let submit_disabled = computed(move || props.submit_disabled.get());
    let follow_up = computed(move || props.follow_up.get());
    let editing = computed(move || props.editing.get());
    let labels = computed(move || props.labels.get());
    let prefix = computed(move || props.test_id.get().unwrap_or_else(|| "composer".into()));
    let submit_on_enter = computed(move || {
        props
            .submit_on_enter
            .get()
            .unwrap_or_else(|| idiom() == Idiom::Desktop)
    });
    let session = stored(None::<EditorSession>);
    let taken_over = use_context::<takeover::TakeoverCx>();
    let width = signal(0.0f32);
    let in_use = signal(false);
    let sheet = signal(false);
    let expanded = signal(false);
    let compact = computed(move || {
        !expanded.get()
            && props.one_line.get().unwrap_or_else(|| {
                let w = width.get();
                w > 0.0 && w < 448.0
            })
    });
    let fold_level = signal(0u8);
    let measured = signal(false);
    let folded = computed(move || {
        let w = width.get();
        compact.get()
            || fold_level.get() > 0
            || (w > 0.0 && ((props.fold_tools.get() && w < 448.0) || (measured.get() && w < 384.0)))
    });
    let line = computed(move || {
        compact.get()
            && !in_use.get()
            && editing.get() == ComposerEditing::None
            && value.with(|v| is_empty(v))
    });
    let sendable = computed(move || {
        !value.with(|v| is_empty(v))
            || status.get() != ComposerStatus::Ready
            || editing.get() != ComposerEditing::None
    });
    // In use until the focus has left it for 150 ms with no sheet open
    // (agentui's `useInUse`).
    let focused = stored(false);
    let checks = stored(0u64);
    // A press outside counts whatever has the focus: on a touch screen a
    // press leaves the focus where it was.
    let check_with = move |outside: bool| {
        let n = checks.with(|n| *n + 1);
        checks.replace(n);
        set_timeout(std::time::Duration::from_millis(150), move || {
            if checks.with(|c| *c == n)
                && (outside || !focused.with(|f| *f))
                && !sheet.get_untracked()
                && !untracked(|| props.popup_open.get())
            {
                in_use.set(false);
            }
        });
    };
    let check = move || check_with(false);
    let root = element_ref();
    let set_value: Rc<dyn Fn(ComposerValue)> = Rc::new(move |v: ComposerValue| {
        if untracked(|| revisioned.get()) {
            draft.set(v.clone());
        } else if untracked(|| props.value.get()).is_none() {
            own.set(v.clone());
        }
        last_emitted.replace(v.clone());
        let rev = edit_count.with(|n| {
            *n = n.wrapping_add(1);
            *n
        });
        cx.emit(ComposerEvent::ValueChange(v, rev));
    });
    let clear_after_submit = set_value.clone();
    let stop = move || {
        if untracked(|| status.get() == ComposerStatus::Running && !disabled.get()) {
            cx.emit(ComposerEvent::Stop);
        }
    };
    let cxv = ComposerCx {
        value,
        status,
        disabled,
        submit_disabled,
        follow_up,
        editing,
        labels,
        submit_on_enter,
        prefix,
        click_interrupt: signal(false),
        compact,
        line,
        sendable,
        in_use,
        checks,
        sheet,
        folded,
        fold_level,
        measured,
        voices: signal(0),
        // An empty one is none, as agentui's: no line of an icon alone.
        error: computed(move || props.error.get().filter(|e| !e.is_empty())),
        sheet_trigger: element_ref(),
        select_rows: signal(Vec::new()),
        end_column: element_ref(),
        frame: element_ref(),
        laid_out: signal(0),
        width,
        history: computed(move || props.history.get()),
        recall: signal(None),
        secret: computed(move || props.secret.get()),
        suggestions: computed(move || props.suggestions.get()),
        suggestion_status: computed(move || props.suggestion_status.get()),
        suggestion_titles: computed(move || props.suggestion_titles.get()),
        suggesting: signal(false),
        execute: stored(Rc::new(move |id: SharedString| {
            cx.emit(ComposerEvent::SuggestionExecute(id))
        }) as Rc<dyn Fn(SharedString)>),
        path_change: stored(Rc::new(move |path: Vec<SharedString>| {
            cx.emit(ComposerEvent::SuggestionPathChange(path))
        }) as Rc<dyn Fn(Vec<SharedString>)>),
        query_change: stored(Rc::new(move |query: Option<SharedString>| {
            cx.emit(ComposerEvent::SuggestionQueryChange(query))
        }) as Rc<dyn Fn(Option<SharedString>)>),
        count_words: computed(move || props.count_words.get()),
        word_count: computed(move || props.word_count.get()),
        render_mention: computed(move || props.render_mention.get()),
        preview_math: computed(move || props.preview_math.get()),
        preview_code_wrap: computed(move || props.preview_code_wrap.get()),
        dismiss_completion: stored(
            Rc::new(move || cx.emit(ComposerEvent::CompletionDismiss)) as Rc<dyn Fn()>
        ),
        set_value: stored(set_value),
        submit: stored(Rc::new(move |interrupt: bool| {
            if untracked(|| disabled.get() || submit_disabled.get()) {
                return;
            }
            let message = untracked(|| value.get());
            // Nothing to send: no text but spaces, and no files.
            if is_empty(&message) {
                return;
            }
            let running = untracked(|| status.get()) == ComposerStatus::Running;
            let edits = untracked(|| editing.get()) != ComposerEditing::None;
            let mode = untracked(|| follow_up.get());
            let follow_up = match (running && !edits, mode, interrupt) {
                (false, _, _) | (_, ComposerFollowUp::Send, _) => ComposerFollowUp::Send,
                (true, ComposerFollowUp::Queue, true) => ComposerFollowUp::Steer,
                (true, ComposerFollowUp::Steer, true) => ComposerFollowUp::Queue,
                (true, m, false) => m,
            };
            cx.emit(ComposerEvent::Submit(ComposerSubmission {
                value: message,
                interrupt,
                follow_up,
                talk: false,
            }));
            if untracked(|| revisioned.get() || props.value.get().is_none()) {
                clear_after_submit(Vec::new());
            }
            if let Some(t) = taken_over {
                t.release(false);
            }
            // The editor keeps (or takes back) the focus.
            if let Some(s) = session.with(|s| s.clone()) {
                s.focus();
            }
        }) as Rc<dyn Fn(bool)>),
        stop: stored(Rc::new(stop) as Rc<dyn Fn()>),
        escape: stored(Rc::new(|| {}) as Rc<dyn Fn()>),
        add_files: stored(Rc::new(move |files: ComposerAddFiles| {
            cx.emit(ComposerEvent::AddFiles(files));
        }) as Rc<dyn Fn(ComposerAddFiles)>),
        talk: stored(Rc::new(move |value: ComposerValue| {
            cx.emit(ComposerEvent::Submit(ComposerSubmission {
                value,
                interrupt: false,
                follow_up: ComposerFollowUp::Send,
                talk: true,
            }));
        }) as Rc<dyn Fn(ComposerValue)>),
        session,
        editor_focused: signal(false),
        expanded,
        preview: signal(false),
        overflowing: signal(false),
        expandable: computed(move || props.expandable.get()),
        placement: computed(move || props.attachment_placement.get()),
        row: signal(Vec::new()),
        reports_paste: computed(move || {
            props.paste_behavior.get() == ComposerPasteBehavior::Report
        }),
        paste: stored(
            Rc::new(move |p: ComposerPaste| cx.emit(ComposerEvent::Paste(p)))
                as Rc<dyn Fn(ComposerPaste)>,
        ),
        editor_box: element_ref(),
        editor: component_ref(),
        dragging: signal(false),
        takeover: taken_over,
        typed: stored(Rc::new(move || cx.emit(ComposerEvent::Typed)) as Rc<dyn Fn()>),
        opens_attachments: computed(move || props.opens_attachments.get()),
        retries_attachments: computed(move || props.retries_attachments.get()),
        open_attachment: stored(Rc::new(move |id: SharedString| {
            cx.emit(ComposerEvent::OpenAttachment(id))
        }) as Rc<dyn Fn(SharedString)>),
        retry_attachment: stored(Rc::new(move |id: SharedString| {
            cx.emit(ComposerEvent::RetryAttachment(id))
        }) as Rc<dyn Fn(SharedString)>),
        opens_links: computed(move || props.opens_links.get()),
        opens_quotes: computed(move || props.opens_quotes.get()),
        open_link: stored(
            Rc::new(move |l: ComposerLink| cx.emit(ComposerEvent::OpenLink(l)))
                as Rc<dyn Fn(ComposerLink)>,
        ),
        open_quote: stored(
            Rc::new(move |q: ComposerQuote| cx.emit(ComposerEvent::OpenQuote(q)))
                as Rc<dyn Fn(ComposerQuote)>,
        ),
        render_link_icon: computed(move || props.render_link_icon.get()),
        preview_heading_offset: computed(move || props.preview_heading_offset.get()),
        completion: computed(move || props.completion.get().filter(|c| !c.is_empty())),
        accept_completion: stored(
            Rc::new(move || cx.emit(ComposerEvent::CompletionAccept)) as Rc<dyn Fn()>
        ),
        last_emitted,
        revisioned,
        resolves_links: computed(move || props.resolves_links.get()),
        resolve_link: stored(Rc::new(move |url: SharedString| {
            cx.emit(ComposerEvent::ResolveLink(url))
        }) as Rc<dyn Fn(SharedString)>),
        links: links::Links::new(),
        voice: VoiceCx::new(),
    };
    cxv.escape.replace(Rc::new(move || {
        // Recalling, Escape returns to the draft; editing, it puts the
        // message back, before it stops.
        if cxv.expanded.get_untracked() {
            expand::toggle(cxv);
        } else if cxv.recall.with_untracked(Option::is_some) {
            cxv.show_recalled(None);
        } else if untracked(|| editing.get()) != ComposerEditing::None {
            cx.emit(ComposerEvent::CancelEdit);
        } else {
            stop();
        }
    }));
    // Reconcile atomic `revisioned_value` updates into the single draft shared
    // by the editor, submit handler, sendability, attachments, and recall.
    // Single-allocator model: accept iff `rv.revision == edit_count`.
    effect(move || {
        let Some(rv) = props.revisioned_value.get() else {
            return;
        };
        if rv.revision != edit_count.with(|n| *n) {
            return;
        }
        last_emitted.replace(rv.value.clone());
        draft.set(rv.value);
    });
    // An edit of what was recalled keeps it, and ends the recall.
    effect(move || {
        let v = value.get();
        if cxv
            .recall
            .with_untracked(|r| r.as_ref().is_some_and(|r| r.shown != v))
        {
            cxv.recall.set(None);
        }
    });
    provide_context(cxv);
    // Its toolbar's popups stand 8 points above its frame (or over each trigger
    // when `popups == ComposerPopups::Trigger`).
    crate::popup::PopupGroup {
        frame: cxv.frame,
        by_trigger: computed(move || props.popups.get() == ComposerPopups::Trigger),
        end: cxv.end_column,
    }
    .provide();
    if let Some(t) = cxv.takeover {
        t.focus.replace(Some(Rc::new(move || {
            if !cxv.editor_focused.get_untracked() {
                cxv.focus();
            }
        })));
    }
    voice::run(cxv);
    expand::keys(cxv, cxv.expandable);
    cx.methods(ComposerMethods {
        cx: cxv,
        attach: Rc::new(move || cx.emit(ComposerEvent::Attach)),
    });
    // Its `<form onSubmit>`: a submit button and Return send.
    crate::form::provide(move || {
        let f = cxv.submit.with(|f| f.clone());
        let interrupt = cxv.click_interrupt.get_untracked();
        cxv.click_interrupt.set(false);
        f(interrupt);
    });
    // The sheet closed: the focus goes back to its button (a drawer's
    // trigger takes it back, agentui's), so it stays in use.
    let was_open = stored(false);
    effect(move || {
        let open = sheet.get();
        if was_open.replace(open) && !open {
            cxv.sheet_trigger.focus();
        }
    });
    // The sheet or a popup closed: in use while the focus comes back.
    let was_overlay_open = stored(false);
    effect(move || {
        let open = sheet.get() || props.popup_open.get();
        if was_overlay_open.replace(open) && !open {
            untracked(check);
        }
    });
    let root_id = untracked(|| prefix.get());
    view()
        .element_ref(&root)
        .test_id(&root_id)
        .w_full()
        .min_w_0()
        .flex_col()
        .style_when(move || disabled.get(), |s| s.opacity(0.6))
        .on_layout(move |b: &Bounds<Points>| {
            if (b.size.width.0 - width.get_untracked()).abs() > 0.5 {
                width.set(b.size.width.0);
            }
            cxv.laid_out.update(|n| *n += 1);
        })
        .on(EventKind::FocusIn, move |_: &EventPayload| {
            focused.replace(true);
            checks.replace(checks.with(|n| *n + 1));
        })
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            focused.replace(false);
            check();
        })
        .on_key_down(voice::shortcut_key_down(cxv))
        .on_key_up(voice::shortcut_key_up(cxv))
        .child(view().child(props.shelves.place(|e| e)))
        .child(when(
            move || cxv.editing.get() == ComposerEditing::Sent,
            move || edit_shelf(cxv, props.cancellable, cx),
        ))
        .child(when(
            move || cxv.secret.with(Option::is_some) && cxv.editing.get() != ComposerEditing::Sent,
            move || secret_shelf(cxv, props.secret_savable, cx),
        ))
        .child(
            view()
                .element_ref(&cxv.frame)
                .test_id(&format!("{root_id}:frame"))
                .relative()
                .w_full()
                .flex_col()
                .shadow(crate::theme::shadow::FLOAT.layers())
                // Files dragged over it: a ring, min-h-24, and drop overlay
                // (agentui's drop target); dropped over the text they go in it,
                // else in the row.
                .style_when(
                    move || cxv.dragging.get(),
                    |s| s.min_h_24().ring(px(1.0)).ring_color(color::foreground()),
                )
                .on_file_drag_enter(move |_: &FileDragEvent| {
                    if !disabled.get_untracked() {
                        cxv.dragging.set(true);
                    }
                })
                .on_file_drag_leave(move || cxv.dragging.set(false))
                .on_file_drop(move |e: &FileDropEvent| {
                    cxv.dragging.set(false);
                    if disabled.get_untracked() {
                        return;
                    }
                    let mut drop = ComposerDrop::from_native_drop(e);
                    let at = e.page_position;
                    let text_box = cxv.editor_box;
                    spawn(async move {
                        if let (Some(at), Some(m)) = (at, text_box.measure().await) {
                            let (o, size) = (m.page, m.frame.size);
                            drop.inline = at.x.0 >= o.x.0
                                && at.x.0 <= o.x.0 + size.width.0
                                && at.y.0 >= o.y.0
                                && at.y.0 <= o.y.0 + size.height.0;
                        }
                        cx.emit(ComposerEvent::DropFiles(drop));
                    });
                })
                .style_with(move |s| {
                    // A pill while it is one line (agentui's rounded-3xl).
                    let s = s.rounded(px(if line.get() {
                        24.0
                    } else {
                        crate::theme::number::radius_composer()
                    }));
                    let s = s
                        .bg(color::background())
                        .text_color(color::foreground())
                        .dark(|s| s.bg(color::card()));
                    // Disabled, a muted field (dimmed once, at the root).
                    if disabled.get() {
                        s.bg(color::muted()).dark(|s| s.bg(color::muted()))
                    } else {
                        s
                    }
                })
                .child(view().child(props.context.place(|e| e)))
                .child(props.children)
                .child(when(
                    move || cxv.dragging.get(),
                    move || {
                        view()
                            .test_id(&format!("{root_id}:drop"))
                            .accessibility_elements_hidden(true)
                            .pointer_events(PointerEvents::None)
                            .absolute()
                            .inset_0()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .pb_1()
                            .style_with(move |s| {
                                s.rounded(px(if line.get() {
                                    24.0
                                } else {
                                    crate::theme::number::radius_composer()
                                }))
                                .bg(color::background())
                                .text_color(color::muted_foreground())
                                .dark(|s| s.bg(color::card()))
                            })
                            .child(
                                glyph_stroked(|| IconName::Attachment01, None, "2").size(px(20.0)),
                            )
                            .child(
                                text(move || cxv.labels.get().drop)
                                    .text_size(px(crate::theme::number::text_2sm()))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(color::foreground),
                            )
                            .child(when(
                                move || cxv.labels.get().drop_detail.is_some(),
                                move || {
                                    text(move || cxv.labels.get().drop_detail.unwrap_or_default())
                                        .text_size(px(crate::theme::number::text_xs()))
                                        .text_color(color::subtle_foreground)
                                },
                            ))
                    },
                )),
        )
        .child(when(
            move || cxv.voice.error.with(Option::is_some),
            move || voice::error_line(cxv),
        ))
        .child(when(
            move || cxv.error.with(Option::is_some),
            move || error_line(cxv, props.retryable, cx),
        ))
        .child(voice::talk_overlay(cxv))
        // In use on one line's two rows: a press outside it leaves it.
        .child(when(
            move || compact.get() && in_use.get(),
            move || {
                overlay()
                    .anchor(&root)
                    .on_press_outside(move |_: &Point<Points>| check_with(true))
                    .child(view().pointer_events(PointerEvents::None))
            },
        ))
        .child(tools_sheet(
            cxv,
            props.tool_items,
            props.attachable,
            props.attach_disabled,
            props.tool_content,
            props.render_tool_content,
            cx,
        ))
}

/// agentui's compact composer's sheet (the add button's Drawer): Upload
/// files, then a row per tool its toolbar folds away; a row pressed closes
/// it.
fn tools_sheet(
    composer: ComposerCx,
    items: Prop<Vec<ComposerToolItem>>,
    attachable: Prop<bool>,
    attach_disabled: Prop<bool>,
    tool_content: Prop<Option<Slot>>,
    render_tool_content: Prop<Option<Renderer<SharedString>>>,
    cx: Scope<ComposerEvent>,
) -> impl IntoElement {
    let row = |label: SharedString,
               icon: Option<IconName>,
               value: Option<SharedString>,
               value_icon: Option<IconName>| {
        let r = nsh_base::button()
            .flex_row()
            .h(px(52.0))
            .w_full()
            .items_center()
            .gap_3()
            .border_t_1()
            .border_color(color::border)
            .px_4()
            .text_size(px(crate::theme::number::text_md()))
            .hover(|s| s.bg(color::muted()))
            .disabled_style(|s| s.opacity(0.5))
            .accessibility_label(match &value {
                Some(v) => format!("{label}: {v}"),
                None => label.to_string(),
            });
        let r = match icon {
            Some(icon) => r.child(
                glyph_stroked(move || icon, None, "2")
                    .size(px(20.0))
                    .text_color(color::muted_foreground),
            ),
            None if value.is_some() => r.child(view().size_5().flex_shrink_0()),
            None => r,
        };
        let r = r.child(text(label).flex_1().min_w_0().truncate());
        match value {
            Some(v) => r.child(
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .text_size(px(crate::theme::number::text_sm()))
                    .text_color(color::muted_foreground)
                    .when_some(value_icon, |r, icon| {
                        r.child(
                            glyph_stroked(
                                move || icon,
                                Some(crate::ui::icon::IconTone::Muted),
                                "2",
                            )
                            .size_4(),
                        )
                    })
                    .child(text(v))
                    .child(glyph_stroked(|| IconName::ArrowRight01, None, "2").size(px(14.0))),
            ),
            None => r,
        }
    };
    crate::ui::drawer()
        .open(move || Some(composer.sheet.get() && composer.folded.get()))
        .show_swipe_handle(true)
        .on_open_change(move |open: &bool| composer.sheet.set(*open))
        .child(
            crate::ui::drawer_header().child(
                crate::ui::drawer_title()
                    .text(move || {
                        let l = composer.labels.get();
                        Some(if composer.compact.get() {
                            l.tools
                        } else {
                            l.options
                        })
                    })
                    .style_with(|s| {
                        s.text_size(px(crate::theme::number::text_md()))
                            .font_weight(FontWeight::SEMIBOLD)
                    }),
            ),
        )
        .child(
            view()
                .flex_col()
                .min_h_0()
                .child(
                    view()
                        .style_when(
                            move || !attachable.get() || !composer.compact.get(),
                            |s| s.hidden(),
                        )
                        .child(dynamic(move || {
                            row(
                                composer.labels.get().upload,
                                Some(IconName::Attachment01),
                                None,
                                None,
                            )
                            .disabled(attach_disabled)
                            .on_press(move || {
                                composer.sheet.set(false);
                                cx.emit(ComposerEvent::Attach);
                            })
                            .into_element()
                        })),
                )
                .child(each(
                    move || items.get(),
                    |item| item.id.clone(),
                    move |item, _| {
                        dynamic(move || {
                            let item = item.get();
                            let id = item.id.clone();
                            if item.content
                                && let Some(r) = render_tool_content.get()
                            {
                                return view()
                                    .flex_col()
                                    .child(r.render(format!("tool-content:{id}"), id))
                                    .into_element();
                            }
                            row(item.label, item.icon, item.value, None)
                                .disabled(move || item.disabled || composer.disabled.get())
                                .on_press(move || {
                                    composer.sheet.set(false);
                                    cx.emit(ComposerEvent::ToolPress(id.clone()));
                                })
                                .into_element()
                        })
                    },
                ))
                .child(dynamic(move || {
                    composer
                        .select_rows
                        .get()
                        .into_iter()
                        .filter_map(|entry| {
                            let select = entry.select;
                            let value = entry.value.get().or_else(|| select.value());
                            let title = select.title();
                            // An explicit tool can open the picker on press or render
                            // the picker itself. Both occupy its place in the sheet.
                            if items.with(|rows| {
                                rows.iter()
                                    .any(|item| item.label == title && item.value == value)
                            }) {
                                return None;
                            }
                            Some(
                                row(
                                    title,
                                    entry.icon.get(),
                                    value,
                                    entry.value_icon.and_then(|icon| icon.get()),
                                )
                                .disabled(move || entry.disabled.get() || composer.disabled.get())
                                .on_press(move || {
                                    composer.sheet.set(false);
                                    request_animation_frame(move |_| {
                                        select.set_open(
                                            true,
                                            super::composer_select::reason::TRIGGER_PRESS,
                                        )
                                    });
                                })
                                .into_element(),
                            )
                        })
                        .collect::<Vec<_>>()
                }))
                // Rows of the app's own (a picker in place of a row).
                .child(view().flex_col().child(tool_content.place(|e| e))),
        )
}

/// agentui's shelf while a sent message is edited: a pencil, "Editing
/// your message", its detail in grey, Cancel with its Esc.
fn edit_shelf(
    composer: ComposerCx,
    cancellable: Prop<bool>,
    cx: Scope<ComposerEvent>,
) -> impl IntoElement {
    view().child(
        shelf().child(
            shelf_bar(
                Some(IconName::PencilEdit02),
                move || {
                    let l = composer.labels.get();
                    (l.editing, Some(l.editing_detail))
                },
                None,
            )
            .child(when(cancellable, move || {
                button()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .on_press(move || {
                        cx.emit(ComposerEvent::CancelEdit);
                        composer.focus();
                    })
                    .child(text(move || composer.labels.get().cancel))
                    .child(
                        text("Esc")
                            .ms_1()
                            .px_1()
                            .text_size(px(crate::theme::number::text_2xs()))
                            .text_color(color::muted_foreground),
                    )
            })),
        ),
    )
}

/// agentui's secret shelf: a shield, "That looks like an API key." and its
/// detail, Keep as text between, Save as `$NAME` at its end.
fn secret_shelf(
    composer: ComposerCx,
    savable: Prop<bool>,
    cx: Scope<ComposerEvent>,
) -> impl IntoElement {
    let found = move || composer.secret.get();
    view().child(
        shelf().child(
            shelf_bar(
                Some(IconName::SecurityCheck),
                move || {
                    let l = composer.labels.get();
                    (l.secret, Some(l.secret_detail))
                },
                Some(composer.id("secret:words")),
            )
            .test_id(&composer.id("secret"))
            .role(AccessibilityRole::Alert)
            .child(
                view()
                    .test_id(&composer.id("secret:choice"))
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .text_color(color::foreground)
                    .child(
                        button()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .on_press(move || {
                                if let Some(found) = untracked(found) {
                                    cx.emit(ComposerEvent::KeepSecret(found));
                                }
                                composer.focus();
                            })
                            .child(text(move || composer.labels.get().keep_secret)),
                    ),
            )
            .child(view().flex_1())
            .child(when(savable, move || {
                button()
                    .size(ButtonSize::Xs)
                    .test_id(&composer.id("secret:save"))
                    .on_press(move || {
                        if let Some(found) = untracked(found) {
                            cx.emit(ComposerEvent::SaveSecret(found));
                        }
                        composer.focus();
                    })
                    .child(text(move || {
                        format!(
                            "{}{}",
                            composer.labels.get().save_secret,
                            found().map(|f| f.name).unwrap_or_default()
                        )
                    }))
            })),
        ),
    )
}

/// agentui's `composer-error`: why the last send failed, in grey under it,
/// with Retry.
fn error_line(
    composer: ComposerCx,
    retryable: Prop<bool>,
    cx: Scope<ComposerEvent>,
) -> impl IntoElement {
    view()
        .mt_2()
        .flex_row()
        .min_h_6()
        .items_center()
        .gap_2()
        .px_2()
        .text_size(px(crate::theme::number::text_2sm()))
        .text_color(color::muted_foreground)
        .child(
            glyph_stroked(|| IconName::Alert02, None, "2")
                .size(px(14.0))
                .flex_shrink_0(),
        )
        .child(text(move || composer.error.get().unwrap_or_default()).min_w_0())
        .child(view().flex_1())
        .child(when(retryable, move || {
            button()
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .disabled(composer.disabled)
                .style_with(|s| s.text_color(color::foreground()))
                .on_press(move || cx.emit(ComposerEvent::Retry))
                .child(text(move || composer.labels.get().retry))
        }))
}

/// The props of [`ComposerEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerEditorProps {
    /// Shown while it is empty.
    pub placeholder: Prop<Option<SharedString>>,
}

/// The lines it shows before it scrolls (agentui's `max-h-[calc(8lh+1rem)]`).
const LINES: f32 = 8.0;
/// A line's height (`leading-6`).
const LINE: f32 = 24.0;
/// A line with a chip.
const CHIP_LINE: f32 = 28.0;
/// The room around the text, top and foot (`pt-3 pb-1`).
const PAD: f32 = 16.0;

/// agentui's `ComposerEditor`: the text, 16 points on 24-point lines, from
/// one line to eight, then it scrolls.
#[component]
pub fn ComposerEditor(props: ComposerEditorProps) -> impl IntoElement {
    let composer = composer_cx();
    if let Some(group) = crate::text_input::group() {
        effect(move || {
            if composer.editor_focused.get() {
                group.hold("contenteditable");
            }
        });
    }
    let queue = KeyQueue::default();
    let enter = Arc::new(AtomicBool::new(untracked(|| {
        composer.submit_on_enter.get()
    })));
    let stops = Arc::new(AtomicBool::new(false));
    let has_history = Arc::new(AtomicBool::new(false));
    let recalling = Arc::new(AtomicBool::new(false));
    {
        let (enter, stops) = (enter.clone(), stops.clone());
        let (has_history, recalling) = (has_history.clone(), recalling.clone());
        // Expanded, Return breaks the line.
        effect(move || {
            enter.store(
                composer.submit_on_enter.get() && !composer.expanded.get(),
                Ordering::Relaxed,
            )
        });
        // Escape stops a running response, or cancels an edit, or ends a
        // recall.
        effect(move || stops.store(composer.takes_escape(), Ordering::Relaxed));
        effect(move || {
            has_history.store(composer.history.with(|h| !h.is_empty()), Ordering::Relaxed)
        });
        effect(move || recalling.store(composer.recall.with(Option::is_some), Ordering::Relaxed));
    }
    let mut spec = starter::schema_spec();
    // A chip is selected before Backspace or Delete removes it (agentui's).
    let (name, mut mention) = suggestion::mention_node("mention", "@");
    mention.selectable = true;
    spec.nodes.push((name, mention));
    spec.nodes.extend(chips::nodes());
    let schema = Schema::new(spec).expect("the composer's schema");
    // A trigger list per trigger: `@`, `#`, `/` and the items' own
    // (agentui's, the TSX library's `triggers`).
    let triggers: Vec<SharedString> = untracked(|| {
        let mut t: Vec<SharedString> = vec!["@".into(), "#".into(), "/".into()];
        for item in composer.suggestions.get() {
            if !t.contains(&item.trigger) {
                t.push(item.trigger.clone());
            }
        }
        t
    });
    let rows = Arc::new(AtomicUsize::new(0));
    let nested = Arc::new(AtomicBool::new(false));
    let suggest_plugins: Vec<Plugin> = triggers
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            let mut options = suggestion::SuggestionOptions::default();
            options.key = format!("composer-mention-{i}");
            options.trigger.char = ch.to_string();
            let (queue, rows, nested) = (queue.clone(), rows.clone(), nested.clone());
            options.on_key_down = Some(Arc::new(move |k: &suggestion::SuggestionKeyDown| {
                let e = &k.event;
                if e.mod_key || e.ctrl || e.meta || e.alt {
                    return false;
                }
                let has = rows.load(Ordering::Relaxed) > 0;
                match e.key.as_str() {
                    // The plugin dismisses it: read its state again.
                    "Escape" | "Esc" => queue.push(ComposerKey::SuggestRefresh),
                    "ArrowDown" if has => queue.push(ComposerKey::SuggestMove(1)),
                    "ArrowUp" if has => queue.push(ComposerKey::SuggestMove(-1)),
                    "Enter" | "Tab" if has && !e.shift => queue.push(ComposerKey::SuggestChoose),
                    "ArrowLeft" | "Backspace"
                        if k.query.is_empty() && nested.load(Ordering::Relaxed) =>
                    {
                        queue.push(ComposerKey::SuggestBack)
                    }
                    _ => return false,
                }
                true
            }));
            suggestion::suggestion(options)
        })
        .collect();
    let line_break: Vec<(String, BoxCommand)> = kit::hard_break_keys(&schema, false)
        .into_iter()
        .filter(|(k, _)| k == "Shift-Enter")
        .flat_map(|(k, c)| [(k, c.clone()), ("Enter".into(), c)])
        .collect();
    // Escape in an opened item's list goes back out of it, before the
    // trigger's plugin dismisses the list.
    let secret = Arc::new(Mutex::new(None::<String>));
    let markdown = Arc::new(AtomicBool::new(false));
    let report = Arc::new(AtomicBool::new(false));
    let resolves = Arc::new(AtomicBool::new(false));
    let pasting = Arc::new(AtomicBool::new(false));
    let completing = Arc::new(AtomicBool::new(false));
    // Where a suggested ending shows: the caret's box, while the caret is
    // at the end of the focused text.
    let ending_at = signal(None::<Bounds<Points>>);
    {
        let (report, resolves, pasting) = (report.clone(), resolves.clone(), pasting.clone());
        effect(move || report.store(composer.reports_paste.get(), Ordering::Relaxed));
        effect(move || resolves.store(composer.resolves_links.get(), Ordering::Relaxed));
        effect(move || {
            pasting.store(
                composer.links.pasted.with(Option::is_some),
                Ordering::Relaxed,
            )
        });
    }
    let mut plugins: Vec<Plugin> = vec![
        Arc::new(PasteReport {
            queue: queue.clone(),
            report,
            links: resolves,
        }),
        Arc::new(NestedEscape {
            queue: queue.clone(),
            nested: nested.clone(),
        }),
        Arc::new(SecretMark {
            secret: secret.clone(),
        }),
        Arc::new(MarkdownMarks {
            expanded: markdown.clone(),
        }),
        Arc::new(ExpandedLines {
            expanded: markdown.clone(),
        }),
        Arc::new(ChipTyping),
    ];
    plugins.extend(suggest_plugins);
    plugins.extend([
        Arc::new(ComposerKeys {
            queue: queue.clone(),
            submit_on_enter: enter,
            stops,
            history: has_history,
            recalling,
            schema: schema.clone(),
            pasting,
            completing: completing.clone(),
        }),
        keymap(line_break),
        history(HistoryOptions::default()),
        keymap(vec![
            ("Mod-z".into(), command(undo)),
            ("Mod-Shift-z".into(), command(redo)),
            ("Mod-y".into(), command(redo)),
        ]),
        keymap(base_keymap()),
    ]);
    let make_state = {
        let (schema, plugins) = (schema.clone(), plugins.clone());
        move |parts: &[ComposerPart]| {
            let doc = schema
                .node_from_json(&document_of(parts))
                .expect("a composer document");
            EditorState::create(
                EditorStateConfig::new(schema.clone())
                    .doc(doc)
                    .plugins(plugins.clone()),
            )
            .expect("the editor's state")
        }
    };
    let first = untracked(|| composer.editor_parts(&composer.value.get()));
    // Follow the actual document, including controlled replacements and inline chips.
    let editor_empty = signal(first.is_empty());
    let composing = signal(false);
    let session = EditorSession::new(
        make_state(&first),
        NodeViews::new()
            .with("mention", Arc::new(MentionView))
            .with("fileChip", Arc::new(chips::FileView))
            .with("linkChip", Arc::new(chips::LinkView))
            .with("quoteChip", Arc::new(chips::QuoteView)),
    );
    let list = SuggestList::new(composer, &triggers, rows, nested);
    // The chips' cards; their node views register their frames.
    let cards = chips::ChipCards::new();
    provide_context(cards);
    // Dismissed by Escape until the suggested ending or text changes.
    let completion_dismissed = signal(false);
    // The suggested ending's place (the TSX library's `updateCompletion`).
    let place_ending = {
        let session = session.clone();
        let completing = completing.clone();
        move || {
            let state = session.state();
            let sel = state.selection();
            let end = state.doc().content().size().saturating_sub(1);
            let shown = composer.completion.with_untracked(Option::is_some)
                && !completion_dismissed.get_untracked()
                && composer.editor_focused.get_untracked()
                && sel.empty()
                && sel.head() == end
                && !list.is_open();
            completing.store(shown, Ordering::Relaxed);
            if !shown {
                if ending_at.get_untracked().is_some() {
                    ending_at.set(None);
                }
                return;
            }
            // In the text box's points, the text's scroll taken off: the
            // caret's box on the page less the box's place on it (the
            // content's own box, unscrolled, until the box is measured).
            let head = sel.head();
            let content = session.coords_at_pos(head);
            if ending_at.get_untracked().is_none() && content.is_some() {
                ending_at.set(content);
            }
            let session = session.clone();
            spawn(async move {
                let Some(text_box) = composer.editor_box.measure().await else {
                    return;
                };
                let at = session.page_coords_at_pos(head).map(|b| {
                    Bounds::new(
                        Point::new(b.origin.x - text_box.page.x, b.origin.y - text_box.page.y),
                        b.size,
                    )
                });
                let at = at.or(content);
                if untracked(|| ending_at.try_get()).flatten() != at {
                    ending_at.try_set(at);
                }
            });
        }
    };
    {
        let last_key = stored((
            untracked(|| composer.completion.get()),
            untracked(|| composer.value.get()),
        ));
        effect(move || {
            let next_key = (composer.completion.get(), composer.value.get());
            if last_key.with(|prev| *prev != next_key) {
                last_key.replace(next_key);
                completion_dismissed.set(false);
            }
        });
    }
    {
        let place = place_ending.clone();
        effect(move || {
            composer.completion.with(|_| ());
            completion_dismissed.get();
            composer.editor_focused.get();
            let place = place.clone();
            set_timeout(std::time::Duration::ZERO, place);
        });
    }
    // A secret found: marked where it is (a state without a change draws
    // the decorations again).
    {
        let session = session.clone();
        effect(move || {
            let text = composer
                .secret
                .with(|s| s.as_ref().map(|s| s.text.to_string()));
            if let Ok(mut held) = secret.lock() {
                *held = text;
            }
            let mut tr = session.state().tr();
            tr.set_add_to_history(false);
            let _ = session.dispatch(tr);
        });
    }
    // Expanded, the Markdown styled as typed (a state without a change
    // draws the decorations again).
    {
        let session = session.clone();
        effect(move || {
            let on = composer.expanded.get();
            if markdown.swap(on, Ordering::Relaxed) != on {
                if on {
                    // Its lines split into paragraphs (ExpandedLines).
                    let mut tr = session.state().tr();
                    tr.set_add_to_history(false);
                    let _ = session.dispatch(tr);
                } else {
                    join_lines(composer, &session);
                }
            }
        });
    }
    caret_at_end(&session);
    composer.session.replace(Some(session.clone()));
    // The keys its plugin took, acted on here.
    let after_editor = element_ref();
    let session_for_keys = session.clone();
    spawn(async move {
        loop {
            match queue.next().await {
                ComposerKey::Submit { interrupt } => {
                    let f = composer.submit.with(|f| f.clone());
                    f(interrupt);
                }
                ComposerKey::Stop => {
                    let f = composer.escape.with(|f| f.clone());
                    f();
                }
                ComposerKey::Older => composer.recall_step(true),
                // Skip the RichEditor's keyboard sink. Native Tab order then
                // finds the next enabled stop, including a picker or submit.
                ComposerKey::TabForward => after_editor.focus_past(element_ref(), true),
                ComposerKey::Newer => composer.recall_step(false),
                // The stop before the text box (its own stops come after it).
                ComposerKey::TabBack => composer.editor_box.focus_past(element_ref(), false),
                ComposerKey::SuggestMove(by) => list.step(by),
                ComposerKey::SuggestChoose => {
                    if let Some(item) = list.highlighted_item() {
                        list.choose(&session_for_keys, item);
                    }
                }
                ComposerKey::SuggestBack => list.back(),
                ComposerKey::SuggestRefresh => list.refresh(&session_for_keys.state()),
                ComposerKey::PasteLink(url) => links::paste(composer, &url),
                ComposerKey::PasteDismiss => composer.links.pasted.set(None),
                ComposerKey::AcceptCompletion => {
                    if let Some(ending) = composer.completion.get_untracked() {
                        let s = &session_for_keys;
                        let state = s.state();
                        let end = state.doc().content().size().saturating_sub(1);
                        let mut tr = state.tr();
                        tr.insert_text(&ending, Some(end), Some(end));
                        let _ = s.dispatch(tr);
                        composer.sync_sink_after(s, &state);
                        let f = composer.accept_completion.with(|f| f.clone());
                        f();
                    }
                }
                ComposerKey::DismissCompletion => {
                    completion_dismissed.set(true);
                    ending_at.set(None);
                    let f = composer.dismiss_completion.with(|f| f.clone());
                    f();
                }
                ComposerKey::OpenChip => {
                    let part = cards
                        .card
                        .with_untracked(|c| c.as_ref().map(|c| c.part.clone()));
                    if let Some(part) = part {
                        if let Some(a) = part.attachment {
                            if composer.opens_attachments.get_untracked() {
                                cards.card.set(None);
                                let f = composer.open_attachment.with(|f| f.clone());
                                f(a.id);
                            }
                        } else if let Some(q) = part.quote
                            && composer.opens_quotes.get_untracked()
                        {
                            cards.card.set(None);
                            let f = composer.open_quote.with(|f| f.clone());
                            f(q);
                        }
                    }
                }
                ComposerKey::Paste(text, code) => {
                    let f = composer.paste.with(|f| f.clone());
                    f(ComposerPaste {
                        text: text.into(),
                        code,
                        ..Default::default()
                    });
                }
            }
        }
    });
    // The value's text, written into the editor when the app changes it
    // (a send clears it). Revisioned controlled values are already reconciled
    // into `composer.value` in `Composer`, so editor, submit, sendability, and
    // attachments always read the same draft.
    fn bare_parts(parts: &[ComposerPart]) -> ComposerValue {
        parts
            .iter()
            .cloned()
            .map(|mut p| {
                if let Some(a) = &mut p.attachment {
                    a.upload = None;
                }
                p
            })
            .collect()
    }
    {
        let session = session.clone();
        let synced = stored(untracked(|| {
            bare_parts(&composer.editor_parts(&composer.value.get()))
        }));
        effect(move || {
            let current_value = composer.value.get();
            let revisioned = composer.revisioned.get();
            let parts = composer.editor_parts(&current_value);
            // A file's upload state is the app's, not the text's.
            let next = bare_parts(&parts);
            if !revisioned && synced.with(|prev| *prev == next) {
                return;
            }
            synced.replace(next.clone());
            if !revisioned {
                composer.last_emitted.replace(current_value);
            }
            if read_value(&session.state()) != next {
                editor_empty.set(parts.is_empty());
                session.update_state(make_state(&parts));
                caret_at_end(&session);
                composer.sync_sink();
            }
        });
    }
    // Its first height and whether it is past eight lines, from the
    // value's lines, before the editor measures them.
    let lines = untracked(|| {
        composer
            .value
            .with(|v| composer_text(v).split('\n').count())
    });
    // A line with a chip is 28 points, so wrapped chips do not touch
    // (agentui's `has-data-[slot=composer-chip]:leading-7`).
    let chipped = computed(move || {
        composer.value.with(|v| {
            v.iter().any(|p| {
                p.text.is_none() && !p.attachment.as_ref().is_some_and(|a| composer.in_row(a))
            })
        })
    });
    let line = move || if chipped.get() { CHIP_LINE } else { LINE };
    let height = signal((lines.clamp(1, LINES as usize) as f32) * untracked(line) + PAD);
    if lines > LINES as usize {
        composer.overflowing.set(true);
    }
    let place_on_select = place_ending.clone();
    let sync_value = move |state: &EditorState| {
        let mut value: ComposerValue = untracked(|| composer.value.get())
            .into_iter()
            .filter(|p| p.attachment.as_ref().is_some_and(|a| composer.in_row(a)))
            .collect();
        // A file keeps the upload state the app gave it.
        let old = untracked(|| composer.value.get());
        let inline = read_value(state);
        editor_empty.set(inline.is_empty());
        value.extend(inline.into_iter().map(|mut p| {
            if let Some(a) = &mut p.attachment {
                a.upload = old
                    .iter()
                    .filter_map(|o| o.attachment.as_ref())
                    .find(|o| o.id == a.id)
                    .and_then(|o| o.upload.clone());
            }
            p
        }));
        let prev_editor = composer
            .last_emitted
            .with(|prev| bare_parts(&composer.editor_parts(prev)));
        let next_editor = bare_parts(&composer.editor_parts(&value));
        if next_editor != prev_editor {
            // An editor edit (including clearing after an outside press on
            // touch, where focus did not leave the editor) keeps it in use
            // and cancels any pending idle-collapse timer.
            composer.mark_in_use();
            // Typing closes why a take would not start.
            if composer.voice.phase.get_untracked() == voice::Phase::Idle {
                composer.voice.error.set(None);
            }
            if let Some(t) = composer.takeover {
                t.typed();
            }
            let typed = composer.typed.with(|f| f.clone());
            typed();
            composer.set_value(value);
        }
    };
    let on_change = {
        let session = session.clone();
        move |_: &_| {
            let state = session.state();
            list.refresh(&state);
            cards.follow(&state);
            links::changed(composer, &state);
            place_ending();
            sync_value(&state);
        }
    };
    let phone = idiom() == Idiom::Phone;
    // On one line, as tall as the toolbar's row (44, 48 on a phone),
    // between add and send.
    let row = if phone { 48.0 } else { 44.0 };
    let classes = move || {
        let mut classes = RichEditorClasses::default();
        classes.content = Some(if composer.line.get() {
            if phone {
                "px-1 py-3 text-base leading-6".into()
            } else {
                "px-1 py-2.5 text-base leading-6".into()
            }
        } else {
            "pt-3 pb-1 text-base leading-6".into()
        });
        if !composer.expanded.get() && chipped.get() {
            classes.content = classes
                .content
                .map(|c| c.replace("leading-6", "leading-7").into());
        }
        classes
    };
    let on_select = {
        let session = session.clone();
        move |_: &nsh_base::rich_editor::view::RichEditorSelection| {
            let state = session.state();
            list.refresh(&state);
            cards.follow(&state);
            place_on_select();
        }
    };
    let box_ref = composer.editor_box;
    let first_layout = std::cell::Cell::new(true);
    let layout_session = session.clone();
    let popup_session = session.clone();
    let paste_session = session.clone();
    // The text box's test id and disabled state are its frame's: nsh-base's
    // text box says nothing of a disabled state.
    let hidden = move || {
        composer.voice.live_preview() || (composer.expanded.get() && composer.preview.get())
    };
    let text_box = view()
        .element_ref(&box_ref)
        .on_layout(move |_: &Bounds<Points>| {
            if first_layout.replace(false) && layout_session.state().selection().head() > 1 {
                composer.sync_sink();
            }
        })
        .test_id(&composer.id("editor"))
        // The live words of a take, or the preview, show in its place.
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .disabled(composer.disabled)
        // An error is said with it (agentui's aria-describedby).
        .accessibility_description(move || composer.error.get().unwrap_or_default())
        .relative()
        .min_w_0()
        .flex_none()
        .style_with(move |s| {
            if composer.line.get() {
                // Past add (its 28 points 8 in, 40 and 4 on a phone), before
                // send (its 32 and 6 to the end, 36 on a phone).
                s.h(px(row))
                    .ms(px(if phone { 44.0 } else { 36.0 }))
                    .me(px(if phone { 46.0 } else { 42.0 }))
            } else if composer.expanded.get() {
                s.mx_4().h(px(expand::height()))
            } else {
                // Its text on the composer's leading line, 16 in.
                s.mx_4().h(px(height.get()))
            }
        })
        .child(
            rich_editor()
                .component_ref(&composer.editor)
                .editor(session)
                .size_full()
                .classes(classes)
                // Marked text precedes the document edit. Cancellation also reports
                // a transition (nsh-base 0.8.1 rich_editor/view/controller.rs:1316-1338).
                .on_composition_change(move |active: &bool| composing.set(*active))
                .accessibility_label(move || Some(composer.labels.get().input))
                // Read only while a take is on.
                .editable(move || !composer.disabled.get() && !composer.voice.active())
                .on_focus(move || {
                    composer.mark_in_use();
                    composer.editor_focused.set(true);
                })
                .on_blur(move || {
                    composer.editor_focused.set(false);
                    cards.blur();
                    if let Some(t) = composer.takeover {
                        t.release(true);
                    }
                })
                .on_change(on_change)
                .on_selection_change(on_select)
                .on_content_size_change(move |e: &RichEditorEvent| {
                    let RichEditorEvent::ContentSizeChange { content_size } = e else {
                        return;
                    };
                    // One line to eight, then it scrolls.
                    let full = content_size.height.0 + PAD;
                    let line = untracked(line);
                    let over = full > LINES * line + PAD + 0.5;
                    if over != composer.overflowing.get_untracked() {
                        composer.overflowing.set(over);
                    }
                    let h = full.clamp(line + PAD, LINES * line + PAD);
                    if (h - height.get_untracked()).abs() > 0.5 {
                        height.set(h);
                    }
                })
                .on_paste_files(move |paste: &RichEditorPastedFiles| {
                    if paste.files.is_empty() && paste.too_large.is_empty() && paste.uris.is_empty()
                    {
                        return;
                    }
                    let batch = ComposerAddFiles::from_native_paste(paste);
                    if composer.reports_paste.get_untracked() {
                        let f = composer.paste.with(|f| f.clone());
                        f(batch.into_report(paste));
                    } else {
                        let mut to_resolve = None;
                        // Finder supplies file names as text for URI-only pastes.
                        // With inline files, paste the plain representation once
                        // before the attachment handler can move the selection.
                        if !batch.files.is_empty() && !paste.text.is_empty() {
                            let before = paste_session.state();
                            // paste_text would queue PasteLink until after AddFiles.
                            // Insert the chip now, while the selection is still ours.
                            if composer.resolves_links.get_untracked()
                                && let Some(url) = links::pasted_url(&before, &paste.text)
                            {
                                to_resolve = links::insert(composer, url);
                            } else {
                                paste_session.paste_text(&paste.text);
                                composer.sync_sink_after(&paste_session, &before);
                            }
                            // RichEditor reports changes asynchronously. Publish
                            // the draft before AddFiles can read or replace it.
                            // last_emitted deduplicates the later change event.
                            sync_value(&paste_session.state());
                        }
                        let f = composer.add_files.with(|f| f.clone());
                        f(batch);
                        // A synchronous resolution must follow both draft writes,
                        // or the parent can restore the pending chip over it.
                        if let Some(url) = to_resolve {
                            links::ask(composer, url);
                        }
                    }
                }),
        )
        // A non-interactive position in tree order after the rich editor.
        // The editor itself needs its component ref for the editing API.
        .child(
            view()
                .element_ref(&after_editor)
                .absolute()
                .size(px(0.0))
                .focusable(false)
                .accessible(false)
                .pointer_events(PointerEvents::None),
        )
        // Outside the editable run so a long hint never increases content height.
        .child(when(
            move || {
                editor_empty.get()
                    && !composing.get()
                    && !composer.voice.active()
                    && props
                        .placeholder
                        .with(|hint| hint.as_ref().is_some_and(|s| !s.is_empty()))
            },
            move || {
                text(move || {
                    props
                        .placeholder
                        .get()
                        .unwrap_or_default()
                        .replace(['\r', '\n'], " ")
                })
                .test_id(&composer.id("placeholder"))
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .absolute()
                .style_with(move |s| {
                    let line = composer.line.get();
                    let edge = if line { crate::theme::space(1.0) } else { 0.0 };
                    let top = if line {
                        (row - LINE) / 2.0
                    } else {
                        crate::theme::space(3.0)
                    };
                    s.left(px(edge)).right(px(edge)).top(px(top)).ms_1()
                })
                .app_class(Some(SharedString::from(
                    "text-base leading-6 text-subtle-foreground",
                )))
                .truncate()
            },
        ))
        .child(list.popup(box_ref, popup_session))
        // The suggested ending, in grey after the caret (a leading space
        // kept as a no-break one).
        .child(
            text(move || {
                let ending = composer.completion.get().unwrap_or_default();
                let trimmed = ending.trim_start_matches(' ');
                let spaces = ending.len() - trimmed.len();
                format!("{}{trimmed}", "\u{a0}".repeat(spaces))
            })
            .test_id(&composer.id("editor:completion"))
            // Drawn over the text, never in the way of a press on it.
            .pointer_events(PointerEvents::None)
            .absolute()
            .text_size(px(crate::theme::number::text_base()))
            .text_color(color::subtle_foreground)
            .style_with(move |s| match ending_at.get() {
                Some(b) => s.left(b.origin.x).top(b.origin.y).right(px(0.0)),
                None => s.hidden(),
            }),
        )
        .child(chips::card(composer, cards))
        .child(links::bar(composer, composer.frame))
        .child(chips::selected_words(composer, cards))
        .child(voice::hold_cover(composer))
        .child(expand::expand_button(composer, composer.expandable))
        // Sparkles mark at top-end when completion is active and Expand is not shown.
        .child(when(
            move || {
                composer.completion.with(Option::is_some)
                    && !completion_dismissed.get()
                    && !composer.overflowing.get()
                    && !composer.expanded.get()
                    && !composer.line.get()
            },
            move || {
                view()
                    .test_id(&composer.id("completion-mark"))
                    .accessibility_elements_hidden(true)
                    .pointer_events(PointerEvents::None)
                    .absolute()
                    .top_2()
                    .right_2()
                    .size_6()
                    .items_center()
                    .justify_center()
                    .text_color(color::subtle_foreground)
                    .child(glyph_stroked(|| IconName::Sparkles, None, "2").size(px(14.0)))
            },
        ));
    view()
        .flex_col()
        .min_w_0()
        .child(expand::header(composer))
        .child(voice::above_text(composer))
        .child(text_box)
        .child(expand::preview(composer))
}

/// A mention in the text: a chip, its trigger and label on a muted
/// ground (agentui's mention chip).
struct MentionView;

impl NodeView for MentionView {
    fn create(&self, cx: &NodeViewCx, node: &nsh_base::rich_editor::model::Node) -> AnyElement {
        let id = node
            .attrs()
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let composer = use_context::<ComposerCx>();
        let node = cx.node();
        chips::chip_frame(id)
            .font_weight(FontWeight::MEDIUM)
            .child(dynamic(move || {
                if let Some(r) = composer.and_then(|c| c.render_mention.get()) {
                    let mention = node.with(|n| {
                        let attr = |k: &str| -> SharedString {
                            n.attrs()
                                .get(k)
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned()
                                .into()
                        };
                        ComposerMention {
                            id: attr("id"),
                            label: attr("label"),
                            trigger: attr("mentionSuggestionChar"),
                        }
                    });
                    return view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(r.render(format!("mention:{}", mention.id), mention))
                        .into_element();
                }
                text(move || node.with(|n| suggestion::mention_text(n, "@")))
                    .truncate()
                    .into_element()
            }))
            .into_element()
    }

    fn update(&self, _node: &nsh_base::rich_editor::model::Node, _d: &[Decoration]) -> bool {
        true
    }
}

/// The trigger lists' state (the TSX library's `active`, `path`,
/// `highlighted` and `matches`): the active trigger and query, the items
/// opened, the row picked.
#[derive(Clone, Copy)]
struct SuggestList {
    composer: ComposerCx,
    triggers: Memo<Vec<SharedString>>,
    /// The active trigger's index, its query and its id.
    active: Signal<Option<(usize, String, Option<String>)>>,
    /// The items opened, outermost first.
    path: Signal<Vec<ComposerSuggestion>>,
    highlighted: Signal<usize>,
    matches: Memo<Vec<ComposerSuggestion>>,
}

fn flatten(items: &[ComposerSuggestion]) -> Vec<ComposerSuggestion> {
    items
        .iter()
        .flat_map(|i| match &i.opens {
            Some(opens) => flatten(opens),
            None => vec![i.clone()],
        })
        .collect()
}

impl SuggestList {
    fn new(
        composer: ComposerCx,
        triggers: &[SharedString],
        rows: Arc<AtomicUsize>,
        nested: Arc<AtomicBool>,
    ) -> Self {
        let triggers_v = triggers.to_vec();
        let triggers = computed(move || triggers_v.clone());
        let active = signal(None::<(usize, String, Option<String>)>);
        let path = signal(Vec::<ComposerSuggestion>::new());
        let highlighted = signal(0usize);
        let matches = computed(move || {
            if composer.suggestion_status.get() != ComposerSuggestionStatus::Ready {
                return Vec::new();
            }
            let Some((i, query, _)) = active.get() else {
                return Vec::new();
            };
            let trigger = triggers.with(|t| t[i].clone());
            let root: Vec<ComposerSuggestion> = composer
                .suggestions
                .get()
                .into_iter()
                .filter(|s| s.trigger == trigger)
                .collect();
            // The opened item as the app gives it now: its items may
            // arrive after it opened.
            let opened = path.with(|p| {
                let mut items = root.clone();
                let mut found = None;
                for step in p {
                    let f = items
                        .iter()
                        .find(|s| s.id == step.id)
                        .cloned()
                        .unwrap_or_else(|| step.clone());
                    items = f.opens.clone().unwrap_or_default();
                    found = Some(f);
                }
                found
            });
            let query = query.to_lowercase();
            let items = match opened {
                Some(parent) => parent.opens.unwrap_or_default(),
                None if !query.is_empty() => flatten(&root),
                None => root,
            };
            items
                .into_iter()
                .filter(|s| s.label.to_lowercase().contains(&query))
                .collect()
        });
        effect(move || rows.store(matches.with(Vec::len), Ordering::Relaxed));
        effect(move || nested.store(path.with(|p| !p.is_empty()), Ordering::Relaxed));
        // A new query: the first row; another suggestion: the root list.
        let last = stored(None::<(usize, String, Option<String>)>);
        effect(move || {
            let now = active.get();
            let was = last.replace(now.clone());
            let now_q = now.as_ref().map(|a| SharedString::from(a.1.clone()));
            let was_q = was.as_ref().map(|a| SharedString::from(a.1.clone()));
            if now_q != was_q {
                highlighted.set(0);
                let f = composer.query_change.with(|f| f.clone());
                f(now_q);
            }
            if now.as_ref().map(|a| &a.2) != was.as_ref().map(|a| &a.2)
                && untracked(|| path.with(|p| !p.is_empty()))
            {
                path.set(Vec::new());
            }
            composer.suggesting.set(now.is_some());
        });
        Self {
            composer,
            triggers,
            active,
            path,
            highlighted,
            matches,
        }
    }

    /// Reads which trigger is active from the editor's state.
    /// A trigger's list is open.
    fn is_open(self) -> bool {
        self.active.with_untracked(Option::is_some)
    }

    fn refresh(self, state: &EditorState) {
        let n = self.triggers.with_untracked(Vec::len);
        let found = (0..n).find_map(|i| {
            let st = suggestion::suggestion_state(state, &format!("composer-mention-{i}"))?;
            (st.active && st.open).then(|| {
                (
                    i,
                    st.query.clone().unwrap_or_default(),
                    st.decoration_id.clone(),
                )
            })
        });
        if self.active.with_untracked(|a| a != &found) {
            self.active.set(found);
        }
    }

    fn step(self, by: i32) {
        let n = self.matches.with_untracked(Vec::len) as i32;
        if n > 0 {
            let at = self.highlighted.get_untracked() as i32;
            self.highlighted.set((at + by).rem_euclid(n) as usize);
        }
    }

    fn highlighted_item(self) -> Option<ComposerSuggestion> {
        let at = self.highlighted.get_untracked();
        self.matches.with_untracked(|m| {
            if m.is_empty() {
                None
            } else {
                Some(m[at % m.len()].clone())
            }
        })
    }

    fn report_path(self) {
        let ids = self
            .path
            .with_untracked(|p| p.iter().map(|s| s.id.clone()).collect());
        let f = self.composer.path_change.with(|f| f.clone());
        f(ids);
    }

    fn back(self) {
        self.path.update(|p| {
            p.pop();
        });
        self.highlighted.set(0);
        self.report_path();
    }

    /// Opens an item's own list, runs a command, or puts the mention and a
    /// space where the trigger and query were.
    fn choose(self, session: &EditorSession, item: ComposerSuggestion) {
        if item.opens.is_some() {
            self.path.update(|p| p.push(item));
            self.highlighted.set(0);
            self.report_path();
            session.focus();
            return;
        }
        let Some((i, _, _)) = self.active.get_untracked() else {
            return;
        };
        let state = session.state();
        let schema = state.schema();
        let content = if item.executes {
            nsh_base::rich_editor::model::Fragment::empty()
        } else {
            let mut attrs = nsh_base::rich_editor::model::Attrs::new();
            attrs.insert("id".into(), Value::from(item.id.as_ref()));
            attrs.insert("label".into(), Value::from(item.label.as_ref()));
            attrs.insert(
                "mentionSuggestionChar".into(),
                Value::from(item.trigger.as_ref()),
            );
            let Some(node) = schema.node_type("mention").and_then(|t| {
                t.create(
                    Some(attrs),
                    nsh_base::rich_editor::model::Fragment::empty(),
                    vec![],
                )
                .ok()
            }) else {
                return;
            };
            nsh_base::rich_editor::model::Fragment::from(vec![node, schema.text(" ", vec![])])
        };
        session.run(&suggestion::replace_suggestion(
            &format!("composer-mention-{i}"),
            content,
        ));
        self.composer.sync_sink_after(session, &state);
        if !self.path.with_untracked(Vec::is_empty) {
            self.path.set(Vec::new());
            self.report_path();
        }
        if item.executes {
            let f = self.composer.execute.with(|f| f.clone());
            f(item.id.clone());
        }
        session.focus();
    }

    /// The open list over the text (the TSX library's listbox): a row per
    /// match, headings for groups, the opened item to go back to, the
    /// search's state, and at its foot the keys and the list's title.
    fn popup(self, anchor: ElementRef, session: EditorSession) -> impl IntoElement {
        let desktop = idiom() == Idiom::Desktop;
        let title = move || {
            let Some((i, _, _)) = self.active.get() else {
                return SharedString::default();
            };
            let trigger = self.triggers.with(|t| t[i].clone());
            self.composer
                .suggestion_titles
                .get()
                .into_iter()
                .find(|t| t.trigger == trigger)
                .map(|t| t.title)
                .unwrap_or_else(|| self.composer.labels.get().suggestions)
        };
        let hint = |keys: &'static [&'static str], label: &'static str| {
            let row = view().flex_row().items_center().gap_0p5();
            let row = keys.iter().fold(row, |row, key| {
                row.child(
                    text(*key)
                        .h_4()
                        .px_1()
                        .border_1()
                        .border_color(color::border)
                        .rounded(px(crate::theme::number::radius_sm()))
                        .text_size(px(crate::theme::number::text_2xs()))
                        .text_color(color::muted_foreground),
                )
            });
            row.child(
                text(label)
                    .ml_0p5()
                    .text_size(px(crate::theme::number::text_2xs()))
                    .text_color(color::subtle_foreground),
            )
        };
        when(
            move || self.active.with(Option::is_some),
            move || {
                let session = session.clone();
                // On a touch screen it spans the composer.
                let anchor = if desktop { anchor } else { self.composer.frame };
                overlay().anchor(&anchor).placement(Placement::Top).child(
                    view()
                        .role(AccessibilityRole::Listbox)
                        .test_id(&self.composer.id("editor:suggestions"))
                        .optional_label(move || Some(title()))
                        .style_with(move |s| {
                            if desktop {
                                s.w(px(384.0)).max_w(relative(1.0))
                            } else {
                                s.w(px(self.composer.width.get()))
                            }
                        })
                        .flex_col()
                        .gap_1()
                        .p_2()
                        .bg(color::popover)
                        .border_1()
                        .border_color(color::border)
                        .rounded(px(crate::theme::number::radius_lg()))
                        .text_size(px(crate::theme::number::text_sm()))
                        .text_color(color::popover_foreground)
                        // The opened item, to go back to.
                        .child(dynamic(move || {
                            let Some(last) = self.path.with(|p| p.last().cloned()) else {
                                return view().hidden().into_element();
                            };
                            nsh_base::button()
                                .accessibility_label(format!("Back to {}", last.label))
                                .min_h_8()
                                .py_1()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .rounded(px(crate::theme::number::radius_lg()))
                                .hover(|s| s.bg(color::muted()))
                                .on_press(move || self.back())
                                .child(
                                    glyph_stroked(|| IconName::ArrowLeft01, None, "2")
                                        .size(px(16.0))
                                        .text_color(color::muted_foreground),
                                )
                                .child(
                                    text(last.label.clone())
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_size(px(crate::theme::number::text_2sm())),
                                )
                                .into_element()
                        }))
                        // The search's state, while nothing is listed.
                        .child(
                            text(move || {
                                let l = self.composer.labels.get();
                                match self.composer.suggestion_status.get() {
                                    ComposerSuggestionStatus::Loading => l.suggestions_loading,
                                    ComposerSuggestionStatus::Failed => l.suggestions_failed,
                                    ComposerSuggestionStatus::Ready => l.suggestions_empty,
                                }
                            })
                            .test_id(&self.composer.id("editor:suggestion-status"))
                            .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                            .style_with(move |s| {
                                let s = if self.composer.suggestion_status.get()
                                    == ComposerSuggestionStatus::Failed
                                {
                                    s.text_color(color::destructive())
                                } else {
                                    s.text_color(color::muted_foreground())
                                };
                                if self.matches.with(Vec::is_empty) {
                                    s
                                } else {
                                    s.hidden()
                                }
                            }),
                        )
                        .child(scroll().flex_shrink(1.0).min_h_0().child(
                            view().flex_col().gap_1().child(each(
                                move || {
                                    self.matches
                                        .get()
                                        .into_iter()
                                        .enumerate()
                                        .collect::<Vec<_>>()
                                },
                                |(_, s)| s.id.clone(),
                                move |row, _| {
                                    let session = session.clone();
                                    let item = move || row.get().1;
                                    let index = move || row.get().0;
                                    let heading = move || {
                                        let (i, it) = row.get();
                                        it.group.clone().filter(|g| {
                                            i == 0
                                                || self.matches.with(|m| {
                                                    m.get(i - 1)
                                                        .and_then(|p| p.group.clone())
                                                        .as_ref()
                                                        != Some(g)
                                                })
                                        })
                                    };
                                    view()
                                        .flex_col()
                                        .child(
                                            view()
                                                .h_6()
                                                .justify_center()
                                                .px_3()
                                                .accessibility_elements_hidden(true)
                                                .style_when(
                                                    move || heading().is_none(),
                                                    |s| s.hidden(),
                                                )
                                                .child(
                                                    text(move || heading().unwrap_or_default())
                                                        .text_size(px(
                                                            crate::theme::number::text_2xs(),
                                                        ))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(color::subtle_foreground),
                                                ),
                                        )
                                        .child(
                                            nsh_base::button()
                                                .role(AccessibilityRole::Option)
                                                .accessibility_label(move || item().label)
                                                .accessibility_description(move || {
                                                    item().detail.unwrap_or_default()
                                                })
                                                .selected(move || self.highlighted.get() == index())
                                                .min_h(px(if desktop { 32.0 } else { 44.0 }))
                                                .flex_row()
                                                .items_center()
                                                .gap_2()
                                                .px_3()
                                                .rounded(px(crate::theme::number::radius_lg()))
                                                .style_with(move |s| {
                                                    let s = if item().description.is_some() {
                                                        s.items_start().py_2()
                                                    } else {
                                                        s.py_1()
                                                    };
                                                    if self.highlighted.get() == index() {
                                                        s.bg(color::secondary())
                                                    } else {
                                                        s
                                                    }
                                                })
                                                .hover(|s| s.bg(color::muted()))
                                                .on_press({
                                                    let session = session.clone();
                                                    move || self.choose(&session, item())
                                                })
                                                .child(dynamic(move || match item().icon {
                                                    Some(icon) => {
                                                        glyph_stroked(move || icon, None, "2")
                                                            .size(px(16.0))
                                                            .text_color(color::muted_foreground)
                                                            .into_element()
                                                    }
                                                    None => view().hidden().into_element(),
                                                }))
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .child(
                                                            text(move || item().label)
                                                                .number_of_lines(1),
                                                        )
                                                        .child(
                                                            text(move || {
                                                                item()
                                                                    .description
                                                                    .unwrap_or_default()
                                                            })
                                                            .number_of_lines(1)
                                                            .text_size(px(
                                                                crate::theme::number::text_xs(),
                                                            ))
                                                            .text_color(color::subtle_foreground)
                                                            .style_when(
                                                                move || {
                                                                    item().description.is_none()
                                                                },
                                                                |s| s.hidden(),
                                                            ),
                                                        ),
                                                )
                                                .child(
                                                    text(move || item().detail.unwrap_or_default())
                                                        .text_size(px(
                                                            crate::theme::number::text_2sm(),
                                                        ))
                                                        .line_height(nsh_core::LineHeight::Points(
                                                            px(crate::theme::number::leading_2sm()),
                                                        ))
                                                        .text_color(color::muted_foreground)
                                                        .style_when(
                                                            move || item().detail.is_none(),
                                                            |s| s.hidden(),
                                                        ),
                                                )
                                                .child(
                                                    glyph_stroked(
                                                        || IconName::ArrowRight01,
                                                        None,
                                                        "2",
                                                    )
                                                    .size(px(16.0))
                                                    .text_color(color::muted_foreground)
                                                    .style_when(
                                                        move || item().opens.is_none(),
                                                        |s| s.hidden(),
                                                    ),
                                                ),
                                        )
                                },
                            )),
                        ))
                        // Its foot: the keys (on a desktop) and its title.
                        .child(
                            view()
                                .h_8()
                                .mx(px(-8.0))
                                .mb(px(-8.0))
                                .mt_1()
                                .px_3()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .border_t_1()
                                .border_color(color::border)
                                .accessibility_elements_hidden(true)
                                .child(
                                    view()
                                        .flex_row()
                                        .gap_3()
                                        .style_when(move || !desktop, |s| s.hidden())
                                        .child(hint(&["↑", "↓"], "move"))
                                        .child(hint(&["↵"], "insert"))
                                        .child(
                                            view()
                                                .style_when(
                                                    move || self.path.with(|p| !p.is_empty()),
                                                    |s| s.hidden(),
                                                )
                                                .child(hint(&["esc"], "close")),
                                        )
                                        .child(
                                            view()
                                                .style_when(
                                                    move || self.path.with(Vec::is_empty),
                                                    |s| s.hidden(),
                                                )
                                                .child(hint(&["←"], "back")),
                                        ),
                                )
                                .child(view().flex_1())
                                .child(
                                    text(title)
                                        .text_size(px(crate::theme::number::text_2xs()))
                                        .text_color(color::subtle_foreground),
                                ),
                        )
                        .child(
                            // How many, said as the list changes.
                            text(move || {
                                let n = self.matches.with(Vec::len);
                                if n > 0 {
                                    format!("{n} suggestions")
                                } else {
                                    String::new()
                                }
                            })
                            .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                            .absolute()
                            .w(px(1.0))
                            .h(px(1.0))
                            .overflow_hidden()
                            .opacity(0.0),
                        ),
                )
            },
        )
    }
}

/// Puts the caret at the end of the text, as agentui's `selectEnd` after
/// it writes a value.
fn caret_at_end(session: &EditorSession) {
    let state = session.state();
    let end = nsh_base::rich_editor::state::Selection::at_end(state.doc());
    let mut tr = state.tr();
    tr.set_selection(end);
    let _ = session.dispatch(tr);
}

#[derive(Clone, Copy)]
pub(super) struct SelectRow {
    pub(super) select: super::composer_select::ComposerSelectCx,
    pub(super) disabled: Prop<bool>,
    pub(super) icon: Prop<Option<IconName>>,
    pub(super) value: Signal<Option<SharedString>>,
    pub(super) value_icon: Option<Memo<Option<IconName>>>,
}

impl PartialEq for SelectRow {
    fn eq(&self, other: &Self) -> bool {
        self.select.popup.anchor == other.select.popup.anchor
    }
}

#[derive(Clone, Copy)]
pub(super) struct Toolbar {
    pub(super) width: Signal<f32>,
    pub(super) rows: Signal<Vec<SelectRow>>,
}

/// The props of [`ComposerToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerToolbarProps {
    /// Its tools, then ComposerSubmit.
    pub children: Prop<Children>,
}

/// agentui's `ComposerToolbar`: the 44-point row under the text (48 on a
/// phone), its tools from the composer's leading line; a press on the row
/// itself, between its tools, puts the caret in the text. Compact, an add
/// button first opens the sheet of its tools; on one line it is the pill's
/// row, over the text's (add, then the mic or send), on two rows only the
/// pinned tools stay with it.
#[component]
pub fn ComposerToolbar(props: ComposerToolbarProps) -> impl IntoElement {
    let composer = composer_cx();
    let width = signal(0.0);
    provide_context(Toolbar {
        width,
        rows: composer.select_rows,
    });
    let phone = idiom() == Idiom::Phone;
    let row = if phone { 48.0 } else { 44.0 };
    view()
        .test_id(&composer.id("toolbar"))
        .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
        .role(AccessibilityRole::Toolbar)
        // Background presses focus the editor, but the row is not a Tab stop.
        .focusable(false)
        .label(move || composer.labels.get().toolbar)
        .flex_row()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .items_center()
        .h(px(row))
        .style_with(move |s| {
            if composer.line.get() {
                s.absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .gap(px(0.0))
                    .ps(px(if phone { 4.0 } else { 8.0 }))
                    .pe(px(6.0))
            } else {
                s.gap(px(if phone { 0.0 } else { 2.0 }))
                    .pe_2()
                    .ps(px(if phone { 4.0 } else { 10.0 }))
            }
        })
        .on_press(move || {
            if !composer.disabled.get_untracked() {
                composer.focus();
            }
        })
        .child(when(
            move || composer.compact.get() && !composer.voice.active(),
            move || {
                tool_button(Some(composer))
                    .element_ref(&composer.sheet_trigger)
                    .accessibility_label(move || Some(composer.labels.get().tools))
                    .disabled(composer.disabled)
                    .test_id(&composer.id("tools"))
                    .on_press(move || composer.sheet.set(true))
                    .child(glyph_stroked(|| IconName::PlusSign, None, "2").size(px(16.0)))
            },
        ))
        .child(props.children)
        // agentui's `ComposerOptions`: folded on two rows, its tools' rows
        // behind one button, at the toolbar's end before send.
        .child(when(
            move || composer.folded.get() && !composer.compact.get() && !composer.voice.active(),
            move || {
                tool_button(Some(composer))
                    .accessibility_label(move || Some(composer.labels.get().options))
                    .disabled(composer.disabled)
                    .test_id(&composer.id("options"))
                    .on_press(move || composer.sheet.set(true))
                    .child(glyph_stroked(|| IconName::SlidersHorizontal, None, "2").size(px(16.0)))
            },
        ))
}

/// The props of [`ComposerTools`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerToolsProps {
    /// Kept where the toolbar folds (the add button): out of sight only
    /// while compact (port-only).
    #[prop(default)]
    pub keep: Prop<bool>,
    /// A row the composer measures to fold (the TSX library's
    /// `renderToolbar`, agentui's `useToolbarFold`): it reports its layout
    /// (`LayoutChange`) and stays in sight, the app's tools answering it.
    #[prop(default)]
    pub measure: Prop<bool>,
    /// Its tools.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerTools`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerToolsEvent {
    /// A measured row's layout changed: the composer's width and how far
    /// the row folded (0 to 2).
    #[args(width, level)]
    LayoutChange(f64, f64),
}

/// The toolbar's tools that a compact composer folds into its sheet
/// (port-only: agentui hides a compact toolbar's children but those it
/// keeps, `[&>*:not([data-line-keep])]:hidden`, which TSX tools cannot
/// mark); in a row, as the toolbar's.
#[component]
pub fn ComposerTools(props: ComposerToolsProps, cx: Scope<ComposerToolsEvent>) -> impl IntoElement {
    let composer = composer_cx();
    let phone = idiom() == Idiom::Phone;
    if untracked(|| props.measure.get()) {
        return measured_tools(composer, props.children, cx).into_element();
    }
    let hidden = move || {
        composer.compact.get()
            || composer.voice.active()
            || (composer.folded.get() && !props.keep.get())
    };
    view()
        .flex_row()
        .items_center()
        .min_w_0()
        .gap(px(if phone { 0.0 } else { 2.0 }))
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .child(props.children)
        .into_element()
}

/// A row of tools measured to fold (agentui's `useToolbarFold`, the TSX
/// library's ResponsiveComposerTools): the room it has and its own width;
/// where its tools do not fit it folds a step (to 2), and it unfolds a
/// step once it has the room that step needed, so a resize does not fold
/// and unfold it at every step.
fn measured_tools(
    composer: ComposerCx,
    children: Prop<Children>,
    cx: Scope<ComposerToolsEvent>,
) -> impl IntoElement {
    composer.measured.set(true);
    cleanup(move || {
        composer.measured.try_set(false);
        composer.fold_level.try_set(0);
    });
    let room = signal(0.0f32);
    let own = signal(0.0f32);
    let needs: Stored<Vec<f32>> = stored(Vec::new());
    // Checked once the row is quiet: a step taken (or the composer's width
    // changed), the app's tools answer it through JS and lay out again
    // before their width says whether they fit (agentui's ResizeObserver
    // reads them after layout).
    let check = move || {
        let (room, own, level) = (
            room.get_untracked(),
            own.get_untracked(),
            composer.fold_level.get_untracked(),
        );
        if room <= 0.0 {
            return;
        }
        let need = needs.with(|n| n.get(usize::from(level).wrapping_sub(1)).copied());
        if level > 0 && need.is_some_and(|n| room >= n + 1.0) {
            needs.with(|n| n.truncate(usize::from(level - 1)));
            composer.fold_level.set(level - 1);
        } else if own > room + 1.0 && level < 2 {
            needs.with(|n| {
                n.truncate(usize::from(level));
                n.push(own);
            });
            composer.fold_level.set(level + 1);
        }
    };
    let pending: Stored<Option<Spawned<()>>> = stored(None);
    effect(move || {
        let _ = (
            room.get(),
            own.get(),
            composer.fold_level.get(),
            composer.width.get(),
        );
        let next = set_timeout(std::time::Duration::from_millis(60), check);
        if let Some(was) = pending.with(|p| p.replace(next)) {
            was.cancel();
        }
    });
    effect(move || {
        let (w, level) = (composer.width.get(), composer.fold_level.get());
        cx.emit(ComposerToolsEvent::LayoutChange(
            f64::from(w),
            f64::from(level),
        ));
    });
    let hidden = move || composer.compact.get() || composer.voice.active();
    view()
        .flex_1()
        .min_w_0()
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_shrink_0()
                .self_start()
                .on_layout(move |b: &Bounds<Points>| own.set(b.size.width.0))
                .child(children),
        )
}

#[derive(Clone, Copy)]
pub(super) struct Pinned(pub(super) Memo<bool>);

/// The props of [`ComposerPinned`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerPinnedProps {
    /// Its tools.
    pub children: Prop<Children>,
}

/// agentui's `ComposerPinned`: tools a compact composer keeps in sight on
/// its second row while it is in use (the model picker, a usage meter);
/// on one line they are out of sight.
#[component]
pub fn ComposerPinned(props: ComposerPinnedProps) -> impl IntoElement {
    let composer = composer_cx();
    provide_context(Pinned(composer.line));
    let phone = idiom() == Idiom::Phone;
    let hidden = move || composer.line.get() || composer.voice.active();
    view()
        .flex_row()
        .items_center()
        .min_w_0()
        .gap(px(if phone { 0.0 } else { 2.0 }))
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .child(props.children)
}

/// The props of [`ComposerHistoryHint`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerHistoryHintProps {}

/// agentui's `ComposerHistoryHint`: while a sent message is recalled,
/// which of how many, and the keys back ("2 of 3 sent · ↓ newer · esc back
/// to draft"), small and grey in the toolbar.
#[component]
pub fn ComposerHistoryHint(_props: ComposerHistoryHintProps) -> impl IntoElement {
    let composer = composer_cx();
    let words = move || {
        composer
            .recall
            .with(|r| {
                r.as_ref().map(|r| {
                    (composer.labels.get().history)(
                        (r.index + 1) as f64,
                        composer.history.with(Vec::len) as f64,
                    )
                })
            })
            .unwrap_or_default()
    };
    text(words)
        .ms_2()
        .min_w_0()
        .truncate()
        .text_size(px(crate::theme::number::text_xs()))
        .text_color(color::subtle_foreground)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .style_when(
            move || composer.recall.with(Option::is_none) || composer.voice.active(),
            |s| s.hidden(),
        )
}

/// The props of [`ComposerVoiceSlot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerVoiceSlotProps {
    /// The app's microphone control.
    pub children: Prop<Children>,
}

/// An app's own idle microphone control in the toolbar (port-only: the TSX
/// library's `voice`; agentui's own is ComposerVoice). Compact, it stands
/// in send's place while there is nothing to send; while a message is
/// edited it is out of sight.
#[component]
pub fn ComposerVoiceSlot(props: ComposerVoiceSlotProps) -> impl IntoElement {
    let composer = composer_cx();
    composer.voices.update(|n| *n += 1);
    cleanup(move || composer.voices.update(|n| *n = n.saturating_sub(1)));
    let hidden = move || {
        composer.editing.get() != ComposerEditing::None
            || (composer.compact.get() && composer.sendable.get())
            || composer.voice.active()
    };
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .child(props.children)
}

/// The props of [`ComposerSpacer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSpacerProps {}

/// The toolbar's room between its tools and its end (port-only: agentui's
/// `ms-auto`): a press there puts the caret in the text, and a long press
/// on a touch screen talks (ComposerVoice's `hold_to_talk`).
#[component]
pub fn ComposerSpacer(_props: ComposerSpacerProps) -> impl IntoElement {
    let composer = composer_cx();
    voice::hold_to_talk(
        view()
            .test_id(&composer.id("padding"))
            .flex_1()
            .self_stretch()
            .focusable(false)
            .pointer_events(move || {
                if composer.line.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .on_press(move || {
                if !composer.disabled.get_untracked() && !composer.voice.held.get_untracked() {
                    composer.focus();
                }
            }),
        composer,
    )
}

/// The props of [`ComposerButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerButtonProps {
    /// What screen readers call it.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its icon.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerButtonEvent {
    /// It was pressed.
    Press,
}

/// agentui's `ComposerButton`: a tool, a 28-point ghost icon button in
/// grey (40 on a phone).
#[component]
pub fn ComposerButton(
    props: ComposerButtonProps,
    cx: Scope<ComposerButtonEvent>,
) -> impl IntoElement {
    let composer = use_context::<ComposerCx>();
    tool_button(composer)
        .accessibility_label(props.accessibility_label)
        .disabled(props.disabled)
        .on_press(move || cx.emit(ComposerButtonEvent::Press))
        .child(props.children)
}

/// A toolbar's tool button: a 28-point ghost icon button in grey (40 on a
/// phone), undimmed in a disabled composer.
fn tool_button(composer: Option<ComposerCx>) -> crate::ui::ButtonElement {
    let phone = idiom() == Idiom::Phone;
    button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .style_with(move |s| {
            let s = s.relative().text_color(color::subtle_foreground());

            if phone {
                s.size(px(40.0)).rounded_lg()
            } else {
                s
            }
        })
        .hover(|s| s.text_color(color::foreground()))
        // In a disabled composer, dimmed once (by the composer).
        .disabled_style(move |s| {
            s.style_with(move |s| {
                if composer.is_some_and(|c| c.disabled.get()) {
                    s.opacity(1.0)
                } else {
                    s
                }
            })
        })
}

/// The props of [`ComposerSubmit`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSubmitProps {
    /// Why it cannot send, said before it ("Waiting for 1 upload").
    pub reason: Prop<Option<SharedString>>,
    /// The app shows the reason itself, in its tools (port-only: the TSX
    /// library's `renderToolbar` hint); it stays the button's description.
    #[prop(default)]
    pub reason_elsewhere: Prop<bool>,
}

/// agentui's `ComposerSubmit`: one round button that sends, or stops a
/// running response; a follow-up while one runs puts a stop before it and
/// raises it; a queued message being edited is put back with a labelled
/// Update. Unavailable, a light circle with a hairline and a grey mark. A
/// ⌘/Ctrl-click sends to interrupt.
#[component]
pub fn ComposerSubmit(props: ComposerSubmitProps) -> impl IntoElement {
    use crate::ui::IconTone;

    let composer = composer_cx();
    let phone = idiom() == Idiom::Phone;
    let queued = computed(move || composer.editing.get() == ComposerEditing::Queued);
    let submits = computed(move || {
        let st = composer.status.get();
        queued.get()
            || st == ComposerStatus::Ready
            || (st == ComposerStatus::Running && !composer.submit_disabled.get())
    });
    let follow_up = computed(move || {
        submits.get() && !queued.get() && composer.status.get() == ComposerStatus::Running
    });
    let mode = computed(move || {
        if follow_up.get() && composer.editing.get() == ComposerEditing::None {
            composer.follow_up.get()
        } else {
            ComposerFollowUp::Send
        }
    });
    let unavailable = computed(move || {
        composer.disabled.get()
            || if submits.get() {
                // While a list is open, Return takes a row rather than sending.
                composer.submit_disabled.get()
                    || is_empty(&composer.value.get())
                    || composer.suggesting.get()
            } else {
                composer.status.get() == ComposerStatus::Stopping
            }
    });
    let label = move || {
        let l = composer.labels.get();
        if queued.get() {
            return l.update_queued;
        }
        if !submits.get() {
            return l.stop;
        }
        if composer.editing.get() != ComposerEditing::None {
            return l.update;
        }
        match mode.get() {
            ComposerFollowUp::Send => l.submit,
            ComposerFollowUp::Queue => l.queue,
            ComposerFollowUp::Steer => l.steer,
        }
    };
    let hint = move || composer.labels.get().follow_up_hint(mode.get());
    let round = move |s: StyleRefinement| {
        let s = s.relative().rounded_full();
        if phone { s.size(px(36.0)) } else { s }
    };
    // The glyph is built in the composer's scope, outside the button's ink
    // provider. Match the same three surfaces as the button below.
    let submit_tone = move || {
        if unavailable.get() && !(follow_up.get() && !composer.disabled.get()) {
            IconTone::Subtle
        } else if follow_up.get() {
            IconTone::Default
        } else {
            IconTone::PrimaryForeground
        }
    };
    let stop_icon = move |part: &str, tone: IconTone| {
        glyph_stroked(|| IconName::Stop, Some(tone), "2")
            .test_id(&composer.id(part))
            .size(px(14.0))
    };
    let form = crate::form::current();
    let reason = move || props.reason.get().filter(|_| unavailable.get());
    let hidden = move || {
        (composer.compact.get() && !composer.sendable.get() && composer.voices.get() > 0)
            || composer.voice.active()
    };
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .gap(px(if phone { 0.0 } else { 2.0 }))
        // Compact, the mic stands in its place while there is nothing to
        // send.
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .child(
            text(move || props.reason.get().unwrap_or_default())
                .me_2()
                .max_w(px(192.0))
                .min_w_0()
                .truncate()
                .text_size(px(crate::theme::number::text_xs()))
                .text_color(color::subtle_foreground)
                // The first to go from a narrow toolbar (under 36rem), still
                // its description (agentui's `@max-xl/composer-toolbar:hidden`).
                .style_when(
                    move || {
                        reason().is_none()
                            || props.reason_elsewhere.get()
                            || composer.compact.get()
                            || composer.width.get() < 576.0
                    },
                    |s| s.hidden(),
                ),
        )
        .child(when(follow_up, move || {
            button()
                .size(ButtonSize::Icon)
                .accessibility_label(move || Some(composer.labels.get().stop))
                .disabled(composer.disabled)
                .test_id(&composer.id("stop"))
                .on_press(move || {
                    let f = composer.stop.with(|f| f.clone());
                    f();
                })
                .style_with(move |s| round(s).ms_1().me_1())
                .child(dynamic(move || {
                    let tone = if composer.disabled.get() {
                        IconTone::Muted
                    } else {
                        IconTone::PrimaryForeground
                    };
                    stop_icon("stop-glyph", tone)
                }))
        }))
        .child(
            // The modifiers a press began with: ⌘/Ctrl sends to interrupt.
            view()
                .focusable(false)
                .on_mouse_move(move |e: &MouseEvent| {
                    composer
                        .click_interrupt
                        .set(e.modifiers.ctrl || e.modifiers.cmd);
                })
                .on_press_down(move |e: &PressEvent| {
                    composer
                        .click_interrupt
                        .set(e.modifiers.ctrl || e.modifiers.cmd);
                })
                .child(
                    button()
                        .size(ButtonSize::Icon)
                        .accessibility_label(move || Some(label()))
                        .accessibility_description(move || {
                            reason().or_else(hint).unwrap_or_else(label)
                        })
                        .disabled(unavailable)
                        // Unavailable, its own light circle, not dimmed.
                        .disabled_style(|s| s.opacity(1.0))
                        // The send column, where the toolbar's popups at its end end.
                        .element_ref(&composer.end_column)
                        .test_id(&composer.id("submit"))
                        .on_press(move || {
                            if submits.get_untracked() {
                                crate::form::submit(form);
                            } else {
                                let f = composer.stop.with(|f| f.clone());
                                f();
                            }
                        })
                        .style_with(move |s| {
                            let s = if queued.get() {
                                s.relative().h_8().rounded_lg().px_3()
                            } else {
                                round(s)
                            }
                            .ms_1();
                            let s = if follow_up.get() {
                                s.bg(color::muted())
                                    .text_color(color::foreground())
                                    .inset_ring(px(1.0))
                                    .inset_ring_color(color::border())
                            } else {
                                s
                            };
                            if unavailable.get() && !(follow_up.get() && !composer.disabled.get()) {
                                s.bg(color::muted())
                                    .text_color(color::subtle_foreground())
                                    .inset_ring(px(1.0))
                                    .inset_ring_color(color::border())
                                    .opacity(1.0)
                            } else {
                                s
                            }
                        })
                        .child(dynamic(move || {
                            if queued.get() {
                                text(label).into_element()
                            } else if !submits.get() {
                                stop_icon("submit-glyph", submit_tone()).into_element()
                            } else {
                                let icon = if composer.editing.get() != ComposerEditing::None {
                                    IconName::Tick02
                                } else {
                                    match mode.get() {
                                        ComposerFollowUp::Queue => IconName::PlayListAdd,
                                        ComposerFollowUp::Steer => IconName::CornerUpRight,
                                        ComposerFollowUp::Send => IconName::ArrowUp02,
                                    }
                                };
                                view()
                                    .test_id(&composer.id("submit-glyph"))
                                    .size(px(16.0))
                                    .child(
                                        glyph_stroked(move || icon, Some(submit_tone()), "2")
                                            .test_id(&composer.id("submit-icon"))
                                            .size(px(16.0)),
                                    )
                                    .into_element()
                            }
                        })),
                ),
        )
}

/// agentui's `ComposerShelf`: over the composer, tucked 16 points under its
/// top edge, 8 narrower each side; a muted card, its top corners round.
pub(crate) fn shelf() -> View {
    view()
        .relative()
        .mx_2()
        .mb(px(-16.0))
        .rounded_t(px(crate::theme::number::radius_xl()))
        .border_t_1()
        .border_l_1()
        .border_r_1()
        .border_color(|| color::foreground().opacity(0.05))
        .px_1()
        .pt_1()
        .pb_5()
        .style_with(|s| {
            s.bg(color::muted().opacity(0.5))
                .dark(|s| s.bg(AdaptiveColor::from(black()).opacity(0.4)))
        })
}

/// agentui's `ComposerShelfBar`: an icon, what it is with its detail in
/// grey, then its actions (its children) at the end.
fn shelf_bar(
    icon: Option<IconName>,
    words: impl Fn() -> (SharedString, Option<SharedString>) + Copy + 'static,
    words_id: Option<String>,
) -> View {
    let row = view()
        .flex_row()
        .min_h_8()
        .items_center()
        .gap_2()
        .pe_1()
        .ps(px(3.0))
        .text_size(px(crate::theme::number::text_2sm()))
        .text_color(color::muted_foreground);
    let row = match icon {
        Some(icon) => row.child(
            glyph_stroked(move || icon, None, "2")
                .size(px(14.0))
                .flex_shrink_0(),
        ),
        None => row,
    };
    let words_row = view().flex_row().min_w_0().flex_shrink(1.0);
    let words_row = match words_id {
        Some(id) => words_row.test_id(&id),
        None => words_row,
    };
    row.child(
        words_row.child(text(move || words().0).truncate()).child(
            text(move || words().1.map(|d| format!(" {d}")).unwrap_or_default())
                .flex_shrink(1.0)
                .truncate()
                .text_color(color::subtle_foreground),
        ),
    )
    .child(view().flex_1())
}

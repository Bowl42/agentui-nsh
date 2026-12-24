//! Browser data model, state algebra, address resolution, and drag payload
//! parsing: agentui's `src/components/browser.tsx` (`useBrowser`,
//! `resolveWebAddress`, `browserFileFrom`, types and labels).
// tsx2rs-override: src/components/browser.tsx#browserFileFrom
// source-sha256: 6af43f832725c9f3abf44ac4d167e2593c9c03584d2833bdc4b7f27b5762286e
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#resolveWebAddress
// source-sha256: b355c8ad2da1791997b6af51f391bfca2d4d55e34209b509dedbdd46fe533320
// source-rev: 00d0a93
// tsx2rs-override: src/components/browser.tsx#useBrowser
// source-sha256: 61a9174a02755583b1e9c1bd3bc8633fb42020262ae21deeaf491b6647f6963a
// source-rev: 00d0a93

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

use nsh_core::prelude::*;

use crate::{
    components::{
        browser_web::{BrowserWebContent, BrowserWebLabels},
        code_viewer::{CodeLineLook, CodeViewerLabels},
        diff_block::{DiffFile, DiffLabels, DiffNumbers},
        image_editor::{ImageEditorLabels, ImageMark},
        media_viewer::{MediaViewerImageVersion, MediaViewerLabels},
        pdf_viewer::{PdfPage, PdfViewerLabels},
        table_viewer::{TableCellPicked, TableViewerColumn, TableViewerLabels},
        terminal_viewer::{TerminalSession, TerminalViewerLabels},
        viewer::{ViewerLabels, ViewerPathSegment},
    },
    func::Func,
    node::Content,
    ui::icon::IconName,
    viewers::{
        file::ViewerFile,
        files::{FilesView, FilesViewerLabels},
        media::TranscriptCue,
    },
};

/// The MIME type of a file or directory dragged from a `files` page
/// (agentui's `browserFileType`).
pub const BROWSER_FILE_TYPE: &str = "application/x-agentui-browser-file";

/// The MIME type of a tab dragged within a browser (agentui's `tabType`).
pub const BROWSER_TAB_TYPE: &str = "application/x-agentui-browser-tab";

/// The pane id of a browser that is not split (agentui's `firstPane`).
pub const FIRST_PANE: &str = "browser-pane";

/// Narrower than this per pane, panes are shown one at a time (agentui's
/// `paneWidth = 288`).
pub const PANE_MIN_WIDTH: f32 = 288.0;

/// The fade width at a scrolling tab strip edge (agentui's `tabsFade = 32`).
pub const TABS_FADE: f32 = 32.0;

static NEXT_TAB_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_PANE_ID: AtomicUsize = AtomicUsize::new(1);

fn next_tab_id() -> SharedString {
    SharedString::from(format!(
        "browser-tab-{}",
        NEXT_TAB_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

fn next_pane_id() -> SharedString {
    SharedString::from(format!(
        "browser-pane-{}",
        NEXT_PANE_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

/// The file or directory carried by a drag from a `files` page.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct BrowserDraggedFile {
    /// Its file or directory name.
    pub name: SharedString,
    /// Its path.
    pub path: SharedString,
    /// Whether it is a directory.
    pub directory: bool,
}

/// Parses the JSON payload of [`BROWSER_FILE_TYPE`] into a dragged file
/// (agentui's `browserFileFrom`). Rejects non-JSON or missing/non-string
/// `name` / `path` fields; `directory` is `true` only when strictly `true`.
pub fn browser_file_from(raw: &str) -> Option<BrowserDraggedFile> {
    let value: nsh_core::JsonValue = raw.parse().ok()?;
    let obj = value.as_object()?;
    let name = obj.get("name")?.as_str()?;
    let path = obj.get("path")?.as_str()?;
    let directory = obj
        .get("directory")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    Some(BrowserDraggedFile {
        name: SharedString::from(name.to_string()),
        path: SharedString::from(path.to_string()),
        directory,
    })
}

/// Serializes a [`BrowserFile`] into the JSON payload for [`BROWSER_FILE_TYPE`].
pub fn browser_file_to_json(file: &BrowserFile) -> String {
    fn escape_json(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('"');
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    format!(
        "{{\"name\":{},\"path\":{},\"directory\":{}}}",
        escape_json(&file.name),
        escape_json(&file.path),
        file.children.is_some()
    )
}

/// A file or directory in a `files` page (agentui's `BrowserFile`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserFile {
    /// Its name, as listed.
    pub name: SharedString,
    /// Where it is, as the app names it: given back when opened.
    pub path: SharedString,
    /// A directory's entries; `None` for a regular file.
    #[prop(skip_none)]
    pub children: Option<Vec<BrowserFile>>,
    /// Its size in bytes.
    #[prop(skip_none)]
    pub size: Option<f64>,
    /// When it changed, in milliseconds since 1970.
    #[prop(skip_none)]
    pub modified: Option<f64>,
    /// The app's word on it (`"M"`, `"new"`).
    #[prop(skip_none)]
    pub status: Option<SharedString>,
    /// A line about it.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Shown, not pickable.
    #[prop(default)]
    pub disabled: bool,
    /// Its small icon; by default a file's or a folder's.
    #[prop(skip_none)]
    pub icon: Option<Content>,
    /// Its picture in the grid and the gallery.
    #[prop(skip_none)]
    pub thumbnail: Option<Content>,
    /// On its thumbnail: e.g. a video's length.
    #[prop(skip_none)]
    pub badge: Option<Content>,
    /// Under its name in the grid and gallery.
    #[prop(skip_none)]
    pub caption: Option<Content>,
    /// Lines added after its status.
    #[prop(skip_none)]
    pub added: Option<f64>,
    /// Lines removed after its status.
    #[prop(skip_none)]
    pub removed: Option<f64>,
    /// Dimmed: ignored by version control.
    #[prop(default)]
    pub dimmed: bool,
}

impl BrowserFile {
    /// A regular file named `name` at `path`.
    pub fn file(name: impl Into<SharedString>, path: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
            ..Self::default()
        }
    }

    /// A directory named `name` at `path` with `children`.
    pub fn dir(
        name: impl Into<SharedString>,
        path: impl Into<SharedString>,
        children: Vec<BrowserFile>,
    ) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
            children: Some(children),
            ..Self::default()
        }
    }

    /// Converts to a [`ViewerFile`] (with `id = path`, `directory =
    /// children.is_some()`) and records every file in `by_path`.
    pub fn to_viewer_file(&self, by_path: &mut HashMap<SharedString, BrowserFile>) -> ViewerFile {
        by_path.insert(self.path.clone(), self.clone());
        let children = self
            .children
            .as_ref()
            .map(|list| list.iter().map(|c| c.to_viewer_file(by_path)).collect());
        ViewerFile {
            id: self.path.clone(),
            name: self.name.clone(),
            directory: self.children.is_some(),
            children,
            size: self.size,
            modified: self.modified,
            status: self.status.clone(),
            description: self.description.clone(),
            disabled: self.disabled,
            icon: self.icon.clone(),
            thumbnail: self.thumbnail.clone(),
            badge: self.badge.clone(),
            caption: self.caption.clone(),
            added: self.added,
            removed: self.removed,
            dimmed: self.dimmed,
        }
    }
}

/// What is given to chat from a page (agentui's `BrowserChatPart`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserChatPart {
    /// A picked table cell.
    #[prop(skip_none)]
    pub cell: Option<TableCellPicked>,
    /// A terminal session.
    #[prop(skip_none)]
    pub session: Option<TerminalSession>,
    /// A picked file in a `files` page.
    #[prop(skip_none)]
    pub file: Option<BrowserFile>,
}

/// The kind of content a [`BrowserPage`] shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum BrowserContentKind {
    /// A web page (`BrowserWebPage`).
    #[default]
    Web,
    /// An image (`MediaViewer`).
    Image,
    /// A video (`MediaViewer`).
    Video,
    /// An audio recording (`MediaViewer`).
    Audio,
    /// A PDF (`PdfViewer`).
    Pdf,
    /// A table or CSV (`TableViewer`).
    Table,
    /// Source code (`CodeViewer`).
    Code,
    /// A unified diff (`DiffFileList` + `DiffFileContent`).
    Diff,
    /// Terminal output and sessions (`TerminalViewer`).
    Terminal,
    /// A directory tree/grid/columns/gallery (`FilesViewer`).
    Files,
    /// Caller-provided custom content.
    Custom,
    /// A new tab's start page (`StartPage`).
    Start,
}

/// A video caption track.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct BrowserCaption {
    /// Track URL.
    pub src: SharedString,
    /// Display label.
    pub label: SharedString,
    /// Language code.
    pub language: SharedString,
}

/// An `image` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserImageContent {
    /// Image source URL.
    pub src: SharedString,
    /// Accessible description.
    #[prop(default)]
    pub alt: SharedString,
    /// CORS mode (`"anonymous"` or `"use-credentials"`).
    #[prop(skip_none)]
    pub cross_origin: Option<SharedString>,
    /// Image width in pixels, if known.
    #[prop(skip_none)]
    pub width: Option<f64>,
    /// Image height in pixels, if known.
    #[prop(skip_none)]
    pub height: Option<f64>,
    /// Earlier versions, oldest first.
    #[prop(skip_none)]
    pub versions: Option<Vec<MediaViewerImageVersion>>,
    /// Timestamp of this version.
    #[prop(skip_none)]
    pub when: Option<SharedString>,
    /// Whether areas can be marked for `onMarkImage`.
    #[prop(default)]
    pub markable: bool,
    /// Marks to display while not editing.
    #[prop(skip_none)]
    pub marks: Option<Vec<ImageMark>>,
    /// Mask of changes highlighted on open.
    #[prop(skip_none)]
    pub highlight: Option<SharedString>,
    /// Extra status-bar facts.
    #[prop(default)]
    pub details: Vec<Content>,
    /// Download link.
    #[prop(skip_none)]
    pub download: Option<SharedString>,
}

/// A `video` or `audio` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserMediaContent {
    /// Media source URL.
    pub src: SharedString,
    /// CORS mode.
    #[prop(skip_none)]
    pub cross_origin: Option<SharedString>,
    /// Poster image URL (video).
    #[prop(skip_none)]
    pub poster: Option<SharedString>,
    /// Caption tracks (video).
    #[prop(default)]
    pub captions: Vec<BrowserCaption>,
    /// Heading over an audio waveform.
    #[prop(skip_none)]
    pub heading: Option<Content>,
    /// Description under an audio waveform.
    #[prop(skip_none)]
    pub description: Option<Content>,
    /// Loudness waveform samples in `[0, 1]`.
    #[prop(skip_none)]
    pub peaks: Option<Vec<f64>>,
    /// Timed transcript cues.
    #[prop(skip_none)]
    pub transcript: Option<Vec<TranscriptCue>>,
    /// Extra status-bar facts.
    #[prop(default)]
    pub details: Vec<Content>,
    /// Download link.
    #[prop(skip_none)]
    pub download: Option<SharedString>,
}

/// A `pdf` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserPdfContent {
    /// PDF URL (used when `pages` is absent).
    #[prop(skip_none)]
    pub src: Option<SharedString>,
    /// Caller-rendered pages.
    #[prop(skip_none)]
    pub pages: Option<Vec<PdfPage>>,
    /// Total page count when only `src` is given.
    #[prop(skip_none)]
    pub page_count: Option<f64>,
    /// Extra status-bar facts.
    #[prop(default)]
    pub details: Vec<Content>,
    /// Download link.
    #[prop(skip_none)]
    pub download: Option<SharedString>,
}

/// A `table` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserTableContent {
    /// Raw CSV/TSV text.
    #[prop(skip_none)]
    pub csv: Option<SharedString>,
    /// Separator character (default `","`).
    #[prop(skip_none)]
    pub separator: Option<SharedString>,
    /// Explicit columns.
    #[prop(skip_none)]
    pub columns: Option<Vec<TableViewerColumn>>,
    /// Explicit rows.
    #[prop(skip_none)]
    pub rows: Option<Vec<Vec<SharedString>>>,
    /// Total rows if truncated.
    #[prop(skip_none)]
    pub total_rows: Option<f64>,
    /// Extra status-bar facts.
    #[prop(default)]
    pub details: Vec<Content>,
    /// Download link.
    #[prop(skip_none)]
    pub download: Option<SharedString>,
}

/// A `code` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserCodeContent {
    /// Source code text.
    pub code: SharedString,
    /// Syntax language override.
    #[prop(skip_none)]
    pub language: Option<SharedString>,
    /// Per-line highlight variants.
    #[prop(default)]
    pub line_variants: Vec<CodeLineLook>,
    /// Format JSON automatically on open.
    #[prop(skip_none)]
    pub default_formatted: Option<bool>,
}

/// A `diff` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserDiffContent {
    /// Unified diff text (parsed when `diff_files` is absent).
    #[prop(skip_none)]
    pub diff_text: Option<SharedString>,
    /// Pre-parsed diff files.
    #[prop(skip_none)]
    pub diff_files: Option<Vec<DiffFile>>,
    /// Key for custom footer action buttons rendered through `render_part`.
    #[prop(skip_none)]
    pub actions_key: Option<SharedString>,
    /// Status content at the start of the action bar.
    #[prop(skip_none)]
    pub status: Option<Content>,
    /// Line number columns (`One` or `Both`).
    #[prop(skip_none)]
    pub numbers: Option<DiffNumbers>,
}

/// A `terminal` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserTerminalContent {
    /// Primary session output.
    pub output: SharedString,
    /// Whether output is still streaming.
    #[prop(skip_none)]
    pub live: Option<bool>,
    /// Status text at the end of the status bar.
    #[prop(skip_none)]
    pub status: Option<Content>,
    /// Additional sessions shown as tabs after the page's own.
    #[prop(skip_none)]
    pub sessions: Option<Vec<TerminalSession>>,
}

/// A `files` page's content.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserFilesContent {
    /// Root files and directories.
    #[prop(default)]
    pub files: Vec<BrowserFile>,
    /// Initial view mode.
    #[prop(skip_none)]
    pub view: Option<FilesView>,
    /// Extra status-bar facts.
    #[prop(default)]
    pub details: Vec<Content>,
}

/// What a [`BrowserPage`] shows (agentui's `BrowserContent`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserContent {
    /// Which page kind this content holds.
    #[prop(rename = "type", default)]
    pub kind: BrowserContentKind,
    /// Web content (`kind == Web`).
    #[prop(skip_none)]
    pub web: Option<BrowserWebContent>,
    /// Image content (`kind == Image`).
    #[prop(skip_none)]
    pub image: Option<BrowserImageContent>,
    /// Video or audio content (`kind == Video | Audio`).
    #[prop(skip_none)]
    pub media: Option<BrowserMediaContent>,
    /// PDF content (`kind == Pdf`).
    #[prop(skip_none)]
    pub pdf: Option<BrowserPdfContent>,
    /// Table content (`kind == Table`).
    #[prop(skip_none)]
    pub table: Option<BrowserTableContent>,
    /// Code content (`kind == Code`).
    #[prop(skip_none)]
    pub code: Option<BrowserCodeContent>,
    /// Diff content (`kind == Diff`).
    #[prop(skip_none)]
    pub diff: Option<BrowserDiffContent>,
    /// Terminal content (`kind == Terminal`).
    #[prop(skip_none)]
    pub terminal: Option<BrowserTerminalContent>,
    /// Files content (`kind == Files`).
    #[prop(skip_none)]
    pub files: Option<BrowserFilesContent>,
    /// Custom content (text/Rust `Node` or slot key via `custom_key`).
    #[prop(skip_none)]
    pub custom: Option<Content>,
    /// Key for a TSX custom element rendered via `render_part`.
    #[prop(skip_none)]
    pub custom_key: Option<SharedString>,
}

impl BrowserContent {
    /// A web page.
    pub fn web(web: BrowserWebContent) -> Self {
        Self {
            kind: BrowserContentKind::Web,
            web: Some(web),
            ..Self::default()
        }
    }

    /// An image page.
    pub fn image(image: BrowserImageContent) -> Self {
        Self {
            kind: BrowserContentKind::Image,
            image: Some(image),
            ..Self::default()
        }
    }

    /// A video page.
    pub fn video(media: BrowserMediaContent) -> Self {
        Self {
            kind: BrowserContentKind::Video,
            media: Some(media),
            ..Self::default()
        }
    }

    /// An audio page.
    pub fn audio(media: BrowserMediaContent) -> Self {
        Self {
            kind: BrowserContentKind::Audio,
            media: Some(media),
            ..Self::default()
        }
    }

    /// A PDF page.
    pub fn pdf(pdf: BrowserPdfContent) -> Self {
        Self {
            kind: BrowserContentKind::Pdf,
            pdf: Some(pdf),
            ..Self::default()
        }
    }

    /// A table page.
    pub fn table(table: BrowserTableContent) -> Self {
        Self {
            kind: BrowserContentKind::Table,
            table: Some(table),
            ..Self::default()
        }
    }

    /// A code page.
    pub fn code(code: impl Into<SharedString>, language: Option<SharedString>) -> Self {
        Self {
            kind: BrowserContentKind::Code,
            code: Some(BrowserCodeContent {
                code: code.into(),
                language,
                ..Default::default()
            }),
            ..Self::default()
        }
    }

    /// A unified diff page from raw diff text.
    pub fn diff_text(diff: impl Into<SharedString>) -> Self {
        Self {
            kind: BrowserContentKind::Diff,
            diff: Some(BrowserDiffContent {
                diff_text: Some(diff.into()),
                ..Default::default()
            }),
            ..Self::default()
        }
    }

    /// A diff page from pre-parsed [`DiffFile`]s.
    pub fn diff_files(files: Vec<DiffFile>) -> Self {
        Self {
            kind: BrowserContentKind::Diff,
            diff: Some(BrowserDiffContent {
                diff_files: Some(files),
                ..Default::default()
            }),
            ..Self::default()
        }
    }

    /// A terminal page.
    pub fn terminal(output: impl Into<SharedString>) -> Self {
        Self {
            kind: BrowserContentKind::Terminal,
            terminal: Some(BrowserTerminalContent {
                output: output.into(),
                ..Default::default()
            }),
            ..Self::default()
        }
    }

    /// A files page.
    pub fn files(files: Vec<BrowserFile>) -> Self {
        Self {
            kind: BrowserContentKind::Files,
            files: Some(BrowserFilesContent {
                files,
                ..Default::default()
            }),
            ..Self::default()
        }
    }

    /// A custom page.
    pub fn custom(content: Content) -> Self {
        Self {
            kind: BrowserContentKind::Custom,
            custom: Some(content),
            ..Self::default()
        }
    }

    /// A start page (new tab).
    pub fn start() -> Self {
        Self {
            kind: BrowserContentKind::Start,
            ..Self::default()
        }
    }
}

/// Something open in a tab (agentui's `BrowserPage`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserPage {
    /// The same page has the same id: opening it again selects its tab.
    pub id: SharedString,
    /// Display title.
    pub title: SharedString,
    /// Where it is (a URL or a file path).
    #[prop(skip_none)]
    pub location: Option<SharedString>,
    /// Custom icon; by default the content type's icon.
    #[prop(skip_none)]
    pub icon: Option<Content>,
    /// Key for a TSX custom icon rendered via `render_part`.
    #[prop(skip_none)]
    pub icon_key: Option<SharedString>,
    /// Optional numeric badge after the title in its tab.
    #[prop(skip_none)]
    pub count: Option<f64>,
    /// Optional hover card preview content.
    #[prop(skip_none)]
    pub preview: Option<Content>,
    /// Key for a TSX hover card preview rendered via `render_part`.
    #[prop(skip_none)]
    pub preview_key: Option<SharedString>,
    /// What the page shows.
    #[prop(default)]
    pub content: BrowserContent,
    /// Whether to show the browser's toolbar (`Some(false)` hides it).
    #[prop(skip_none)]
    pub toolbar: Option<bool>,
}

/// A tab: the history of pages visited in it (agentui's `BrowserTab`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserTab {
    /// Tab identifier.
    pub id: SharedString,
    /// History entries, oldest first.
    #[prop(default)]
    pub pages: Vec<BrowserPage>,
    /// Index of the current page in `pages`.
    #[prop(default)]
    pub index: usize,
    /// Its pane's id when split; `None` in a single unsplit pane.
    #[prop(skip_none)]
    pub pane: Option<SharedString>,
    /// Whether this tab is pinned (no close button; Delete/middle-click ignore it).
    #[prop(default)]
    pub pinned: bool,
}

impl BrowserTab {
    /// Creates a new tab showing `page`.
    pub fn new(page: BrowserPage) -> Self {
        Self {
            id: next_tab_id(),
            pages: vec![page],
            index: 0,
            pane: None,
            pinned: false,
        }
    }

    /// The page currently shown in this tab.
    pub fn current(&self) -> Option<&BrowserPage> {
        self.pages.get(self.index)
    }

    /// Whether the tab can step backward.
    pub fn can_go_back(&self) -> bool {
        self.index > 0
    }

    /// Whether the tab can step forward.
    pub fn can_go_forward(&self) -> bool {
        self.index + 1 < self.pages.len()
    }
}

/// A pane's serialized entry in [`BrowserState::panes`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct BrowserPaneState {
    /// Pane identifier.
    pub id: SharedString,
    /// Active tab id in this pane.
    #[prop(skip_none)]
    pub active: Option<SharedString>,
}

/// Serialized state of a `Browser` (agentui's `BrowserState`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserState {
    /// All tabs across panes, in pane order.
    #[prop(default)]
    pub tabs: Vec<BrowserTab>,
    /// Active tab id in the focused pane.
    #[prop(skip_none)]
    pub active: Option<SharedString>,
    /// Panes when split; `None` when unsplit.
    #[prop(skip_none)]
    pub panes: Option<Vec<BrowserPaneState>>,
}

/// A resolved pane: its id, its tabs (without `tab.pane`), and its active tab.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct Pane {
    /// Pane identifier.
    pub id: SharedString,
    /// Tabs belonging to this pane.
    #[prop(default)]
    pub tabs: Vec<BrowserTab>,
    /// Active tab id in this pane.
    #[prop(skip_none)]
    pub active: Option<SharedString>,
}

/// All panes and which pane is focused (agentui's `Panes`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Panes {
    /// Non-empty panes, in display order.
    pub panes: Vec<Pane>,
    /// Focused pane id.
    pub focused: Option<SharedString>,
}

/// Which side of a pane to split a tab into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SplitSide {
    /// Before the target pane.
    Start,
    /// After the target pane (default).
    #[default]
    End,
}

/// An action card on the start page (agentui's `BrowserStartAction`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserStartAction {
    /// Stable identifier (emitted on press).
    pub id: SharedString,
    /// Button label.
    pub label: SharedString,
    /// Optional icon.
    #[prop(skip_none)]
    pub icon: Option<Content>,
    /// Optional TSX icon key rendered via `render_part`.
    #[prop(skip_none)]
    pub icon_key: Option<SharedString>,
    /// Optional keyboard shortcut hint (e.g. `"⌘P"`).
    #[prop(skip_none)]
    pub shortcut: Option<SharedString>,
}

/// A suggested or recent page link on the start page (agentui's `BrowserStartLink`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserStartLink {
    /// The page to open or navigate to.
    pub page: BrowserPage,
    /// Optional secondary description (recent rows).
    #[prop(skip_none)]
    pub description: Option<Content>,
    /// Optional timestamp (recent rows).
    #[prop(skip_none)]
    pub time: Option<Content>,
}

/// Start page configuration (agentui's `BrowserStart`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserStart {
    /// Quick action cards.
    #[prop(default)]
    pub actions: Vec<BrowserStartAction>,
    /// Suggested page tiles.
    #[prop(default)]
    pub suggested: Vec<BrowserStartLink>,
    /// Recent page rows.
    #[prop(default)]
    pub recent: Vec<BrowserStartLink>,
}

/// Count formatter (`count -> text`).
pub type SayBrowserCount = dyn Fn(f64) -> SharedString;
/// Two-number formatter (`pane, total -> text`).
pub type SayBrowserPanes = dyn Fn(f64, f64) -> SharedString;
/// Diff totals formatter (`added, removed -> text`).
pub type SayBrowserChanges = dyn Fn(f64, f64) -> SharedString;

/// Words of a code or diff page in its viewer (agentui's `CodePageLabels`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CodePageLabels {
    /// CodeViewer's own labels.
    #[prop(default)]
    pub viewer: CodeViewerLabels,
    /// Wrap button text (`"Wrap"`).
    #[prop(default = CodePageLabels::default().wrap)]
    pub wrap: SharedString,
    /// Line count (`"12 lines"`).
    #[prop(default = CodePageLabels::default().lines)]
    pub lines: Func<SayBrowserCount>,
    /// File count (`"2 files"`).
    #[prop(default = CodePageLabels::default().files)]
    pub files: Func<SayBrowserCount>,
    /// Added/removed summary (`"+3 −1"`).
    #[prop(default = CodePageLabels::default().changes)]
    pub changes: Func<SayBrowserChanges>,
    /// DiffBlock's own labels.
    #[prop(default)]
    pub diff: DiffLabels,
}

impl Default for CodePageLabels {
    fn default() -> Self {
        Self {
            viewer: CodeViewerLabels::default(),
            wrap: "Wrap".into(),
            lines: Func(Rc::new(|count: f64| {
                if count == 1.0 {
                    SharedString::from("1 line")
                } else {
                    SharedString::from(format!("{} lines", count as i64))
                }
            })),
            files: Func(Rc::new(|count: f64| {
                if count == 1.0 {
                    SharedString::from("1 file")
                } else {
                    SharedString::from(format!("{} files", count as i64))
                }
            })),
            changes: Func(Rc::new(|added: f64, removed: f64| {
                SharedString::from(format!("+{} −{}", added as i64, removed as i64))
            })),
            diff: DiffLabels::default(),
        }
    }
}

/// Viewer labels grouped inside [`BrowserLabels`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct BrowserViewerLabels {
    /// Shared viewer frame/bar labels.
    #[prop(default)]
    pub bar: ViewerLabels,
    /// FilesViewer labels.
    #[prop(default)]
    pub files: FilesViewerLabels,
    /// MediaViewer labels.
    #[prop(default)]
    pub media: MediaViewerLabels,
    /// PdfViewer labels.
    #[prop(default)]
    pub pdf: PdfViewerLabels,
    /// TableViewer labels.
    #[prop(default)]
    pub table: TableViewerLabels,
    /// TerminalViewer labels.
    #[prop(default)]
    pub terminal: TerminalViewerLabels,
    /// Code / Diff page labels.
    #[prop(default)]
    pub code: CodePageLabels,
}

/// All labels of a `Browser` (agentui's `BrowserLabels`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct BrowserLabels {
    /// Web page / tools labels.
    #[prop(default)]
    pub web: BrowserWebLabels,
    /// Tablist accessible name (`"Open pages"`).
    #[prop(default = BrowserLabels::default().tabs)]
    pub tabs: SharedString,
    /// Split pane tablist name (`"Open pages, pane 2"`).
    #[prop(default = BrowserLabels::default().pane_tabs)]
    pub pane_tabs: Func<SayBrowserCount>,
    /// Resize handle label (`"Pane width"`).
    #[prop(default = BrowserLabels::default().resize_panes)]
    pub resize_panes: SharedString,
    /// Narrow pane switcher label (`"Pane 1/2"`).
    #[prop(default = BrowserLabels::default().panes)]
    pub panes: Func<SayBrowserPanes>,
    /// Back button label.
    #[prop(default = BrowserLabels::default().back)]
    pub back: SharedString,
    /// Forward button label.
    #[prop(default = BrowserLabels::default().forward)]
    pub forward: SharedString,
    /// Reload button label.
    #[prop(default = BrowserLabels::default().reload)]
    pub reload: SharedString,
    /// Address field accessible name.
    #[prop(default = BrowserLabels::default().address)]
    pub address: SharedString,
    /// Address field placeholder.
    #[prop(default = BrowserLabels::default().address_placeholder)]
    pub address_placeholder: SharedString,
    /// Empty browser title.
    #[prop(default = BrowserLabels::default().nothing_open)]
    pub nothing_open: SharedString,
    /// Empty browser hint.
    #[prop(default = BrowserLabels::default().nothing_open_hint)]
    pub nothing_open_hint: SharedString,
    /// New tab button label and title.
    #[prop(default = BrowserLabels::default().new_tab)]
    pub new_tab: SharedString,
    /// Start page Suggested heading.
    #[prop(default = BrowserLabels::default().suggested)]
    pub suggested: SharedString,
    /// Start page Recent heading.
    #[prop(default = BrowserLabels::default().recent_pages)]
    pub recent_pages: SharedString,
    /// Image error fallback text.
    #[prop(default = BrowserLabels::default().image_failed)]
    pub image_failed: SharedString,
    /// Image editor labels.
    #[prop(default)]
    pub image: ImageEditorLabels,
    /// Terminal jump-to-end label.
    #[prop(default = BrowserLabels::default().jump_to_end)]
    pub jump_to_end: SharedString,
    /// Embedded viewers' labels.
    #[prop(default)]
    pub viewers: BrowserViewerLabels,
    /// Tab menu: Move left.
    #[prop(default = BrowserLabels::default().move_left)]
    pub move_left: SharedString,
    /// Tab menu: Move right.
    #[prop(default = BrowserLabels::default().move_right)]
    pub move_right: SharedString,
    /// Tab menu: Move to a new pane.
    #[prop(default = BrowserLabels::default().split)]
    pub split: SharedString,
    /// Tab menu: Move to pane N.
    #[prop(default = BrowserLabels::default().move_to_pane)]
    pub move_to_pane: Func<SayBrowserCount>,
    /// Tab menu / button: Close.
    #[prop(default = BrowserLabels::default().close_tab)]
    pub close_tab: SharedString,
}

impl Default for BrowserLabels {
    fn default() -> Self {
        Self {
            web: BrowserWebLabels::default(),
            tabs: "Open pages".into(),
            pane_tabs: Func(Rc::new(|pane: f64| {
                SharedString::from(format!("Open pages, pane {}", pane as i64))
            })),
            resize_panes: "Pane width".into(),
            panes: Func(Rc::new(|pane: f64, of: f64| {
                SharedString::from(format!("Pane {}/{}", pane as i64, of as i64))
            })),
            back: "Back".into(),
            forward: "Forward".into(),
            reload: "Reload".into(),
            address: "Address".into(),
            address_placeholder: "Enter an address".into(),
            nothing_open: "Nothing open".into(),
            nothing_open_hint: "Pages, files and output opened show here.".into(),
            new_tab: "New tab".into(),
            suggested: "Suggested".into(),
            recent_pages: "Recent".into(),
            image_failed: "This image cannot be shown".into(),
            image: ImageEditorLabels::default(),
            jump_to_end: "Jump to end".into(),
            viewers: BrowserViewerLabels::default(),
            move_left: "Move left".into(),
            move_right: "Move right".into(),
            split: "Move to a new pane".into(),
            move_to_pane: Func(Rc::new(|pane: f64| {
                SharedString::from(format!("Move to pane {}", pane as i64))
            })),
            close_tab: "Close".into(),
        }
    }
}

/// Default icon for a page content kind (agentui's `icons`).
pub fn default_page_icon(kind: BrowserContentKind) -> IconName {
    match kind {
        BrowserContentKind::Web | BrowserContentKind::Start => IconName::Globe02,
        BrowserContentKind::Image => IconName::Image01,
        BrowserContentKind::Video => IconName::Video01,
        BrowserContentKind::Audio => IconName::AudioWave01,
        BrowserContentKind::Pdf => IconName::Pdf01,
        BrowserContentKind::Table => IconName::Csv01,
        BrowserContentKind::Code => IconName::FileScript,
        BrowserContentKind::Diff => IconName::FileDiff,
        BrowserContentKind::Terminal => IconName::CommandLine,
        BrowserContentKind::Files => IconName::Folder01,
        BrowserContentKind::Custom => IconName::File01,
    }
}

/// Whether `page` renders in a viewer with its own toolbar (agentui's `inViewer`).
pub fn in_viewer(page: &BrowserPage) -> bool {
    matches!(
        page.content.kind,
        BrowserContentKind::Image
            | BrowserContentKind::Video
            | BrowserContentKind::Audio
            | BrowserContentKind::Pdf
            | BrowserContentKind::Table
            | BrowserContentKind::Terminal
            | BrowserContentKind::Files
            | BrowserContentKind::Code
            | BrowserContentKind::Diff
    )
}

fn has_scheme(s: &str) -> bool {
    let bytes = s.as_bytes();
    let Some(&first) = bytes.first() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }
    for &b in &bytes[1..] {
        if b == b':' {
            return true;
        }
        if !(b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.') {
            return false;
        }
    }
    false
}

fn is_host_and_port(s: &str) -> bool {
    let Some(colon) = s.find(':') else {
        return false;
    };
    if colon == 0 {
        return false;
    }
    let host = &s[..colon];
    if host
        .bytes()
        .any(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'?' | b'#'))
    {
        return false;
    }
    let rest = &s[colon + 1..];
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return false;
    }
    matches!(rest.as_bytes().get(digits), None | Some(b'/' | b'?' | b'#'))
}

fn is_local_host(hostname: &str) -> bool {
    let lower = hostname.to_ascii_lowercase();
    if lower == "localhost"
        || lower.ends_with(".localhost")
        || lower.ends_with(".local")
        || lower.starts_with('[')
        || !lower.contains('.')
    {
        return true;
    }
    // IPv4 dotted quad (`^\d{1,3}(\.\d{1,3}){3}$`)
    let mut parts = lower.split('.');
    let mut count = 0;
    for part in parts.by_ref() {
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }
    count == 4
}

/// Parses and normalizes an http/https URL into a web [`BrowserPage`]
/// (agentui's `resolveWebAddress`).
///
/// Without an explicit scheme, local addresses (`localhost`, `*.localhost`,
/// `*.local`, IP literals, single-label hostnames) use `http://` and all other
/// hosts use `https://`. Non-http(s) schemes (`javascript:`, `file:`, `data:`)
/// return `None`.
pub fn resolve_web_address(address: &str) -> Option<BrowserPage> {
    let text = address.trim();
    if text.is_empty()
        || text
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return None;
    }
    let written = has_scheme(text) && !is_host_and_port(text);
    let (scheme, after_scheme) = if written {
        let colon = text.find(':')?;
        let proto = text[..colon].to_ascii_lowercase();
        if proto != "http" && proto != "https" {
            return None;
        }
        let rest = text[colon + 1..].strip_prefix("//")?;
        (proto, rest)
    } else {
        ("https".to_string(), text)
    };

    // Split authority from path/query/hash.
    let auth_end = after_scheme
        .find(['/', '?', '#'])
        .unwrap_or(after_scheme.len());
    let authority = &after_scheme[..auth_end];
    if authority.is_empty() {
        return None;
    }
    let suffix = &after_scheme[auth_end..];

    // Strip optional userinfo (`user@host`) for host validation.
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp);
    if host_port.is_empty() {
        return None;
    }

    // Parse hostname and optional port (supporting IPv6 `[::1]:8080`).
    let (hostname, port) = if host_port.starts_with('[') {
        let end = host_port.find(']')?;
        let h = &host_port[..=end];
        let tail = &host_port[end + 1..];
        let p = if tail.is_empty() {
            None
        } else {
            let digits = tail.strip_prefix(':')?;
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let port_num: u16 = digits.parse().ok()?;
            Some(port_num)
        };
        (h.to_ascii_lowercase(), p)
    } else if let Some((h, digits)) = host_port.rsplit_once(':') {
        if h.is_empty() || h.contains(':') {
            return None;
        }
        let p = if digits.is_empty() {
            None
        } else {
            if !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let port_num: u16 = digits.parse().ok()?;
            Some(port_num)
        };
        (h.to_ascii_lowercase(), p)
    } else {
        (host_port.to_ascii_lowercase(), None)
    };

    if hostname.is_empty() {
        return None;
    }

    let final_scheme = if !written && is_local_host(&hostname) {
        "http"
    } else {
        scheme.as_str()
    };

    // Omit default port as WHATWG `URL` does.
    let omit_port = matches!(
        (final_scheme, port),
        ("http", Some(80)) | ("https", Some(443))
    );
    let host = match port {
        Some(p) if !omit_port => format!("{hostname}:{p}"),
        _ => hostname,
    };

    let normalized_suffix = if suffix.is_empty() {
        "/".to_string()
    } else if suffix.starts_with('/') {
        suffix.to_string()
    } else {
        format!("/{suffix}")
    };

    let href = SharedString::from(format!("{final_scheme}://{host}{normalized_suffix}"));
    Some(BrowserPage {
        id: href.clone(),
        title: SharedString::from(host),
        location: Some(href.clone()),
        content: BrowserContent::web(BrowserWebContent {
            url: href,
            ..Default::default()
        }),
        ..Default::default()
    })
}

/// The folder segments leading to `page` (agentui's `pathOf`).
/// Empty for URLs or pages without a location.
pub fn path_of(page: &BrowserPage) -> Vec<ViewerPathSegment> {
    let Some(location) = page.location.as_deref() else {
        return Vec::new();
    };
    if location.is_empty() || has_scheme(location) {
        return Vec::new();
    }
    let mut segments: Vec<&str> = location.split('/').filter(|s| !s.is_empty()).collect();
    if segments.last().copied() == Some(page.title.as_ref()) {
        segments.pop();
    }
    segments
        .into_iter()
        .map(|s| ViewerPathSegment {
            label: SharedString::from(s.to_string()),
            ..Default::default()
        })
        .collect()
}

/// Splits a URL for compact address display (agentui's `AddressText`):
/// strips `scheme://` and returns `(host, path)` with bare `"/"` omitted.
pub fn split_address_display(address: &str) -> Option<(&str, &str)> {
    let colon = address.find(':')?;
    if !has_scheme(&address[..=colon]) {
        return None;
    }
    let after = address[colon + 1..].strip_prefix("//")?;
    let host_end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let host = &after[..host_end];
    let rest = &after[host_end..];
    let path = if rest == "/" { "" } else { rest };
    Some((host, path))
}

fn without_pane(mut tab: BrowserTab) -> BrowserTab {
    tab.pane = None;
    tab
}

/// Projects a [`BrowserState`] into its normalized [`Panes`] (agentui's `panesOf`).
pub fn panes_of(state: &BrowserState) -> Panes {
    let Some(pane_defs) = state.panes.as_ref().filter(|p| !p.is_empty()) else {
        if state.tabs.is_empty() {
            return Panes {
                panes: Vec::new(),
                focused: None,
            };
        }
        return Panes {
            panes: vec![Pane {
                id: SharedString::from(FIRST_PANE),
                tabs: state.tabs.clone(),
                active: state.active.clone(),
            }],
            focused: Some(SharedString::from(FIRST_PANE)),
        };
    };

    let ids: Vec<&str> = pane_defs.iter().map(|p| p.id.as_ref()).collect();
    fn pane_of<'a>(tab: &'a BrowserTab, ids: &[&'a str]) -> &'a str {
        tab.pane
            .as_deref()
            .filter(|id| ids.contains(id))
            .unwrap_or(ids[0])
    }

    let mut kept = Vec::new();
    for def in pane_defs {
        let own: Vec<BrowserTab> = state
            .tabs
            .iter()
            .filter(|t| pane_of(t, &ids) == def.id.as_ref())
            .cloned()
            .map(without_pane)
            .collect();
        if own.is_empty() {
            continue;
        }
        let active = def
            .active
            .as_ref()
            .filter(|id| own.iter().any(|t| &t.id == *id))
            .cloned()
            .or_else(|| own.first().map(|t| t.id.clone()));
        kept.push(Pane {
            id: def.id.clone(),
            tabs: own,
            active,
        });
    }

    let focused = state
        .active
        .as_ref()
        .and_then(|active_id| {
            kept.iter()
                .find(|p| p.tabs.iter().any(|t| &t.id == active_id))
                .map(|p| p.id.clone())
        })
        .or_else(|| kept.first().map(|p| p.id.clone()));

    Panes {
        panes: kept,
        focused,
    }
}

/// Serializes normalized [`Panes`] back into a [`BrowserState`] (agentui's `stateOf`).
pub fn state_of(panes: &Panes) -> BrowserState {
    let kept: Vec<&Pane> = panes.panes.iter().filter(|p| !p.tabs.is_empty()).collect();
    let shown = panes
        .focused
        .as_deref()
        .and_then(|f| kept.iter().copied().find(|p| p.id.as_ref() == f))
        .or_else(|| kept.first().copied());
    let active = shown.and_then(|p| p.active.clone());

    if kept.len() <= 1 && kept.first().map_or(FIRST_PANE, |p| p.id.as_ref()) == FIRST_PANE {
        return BrowserState {
            tabs: kept.first().map_or_else(Vec::new, |p| p.tabs.clone()),
            active,
            panes: None,
        };
    }

    let mut tabs = Vec::new();
    for pane in &kept {
        for tab in &pane.tabs {
            let mut t = tab.clone();
            t.pane = Some(pane.id.clone());
            tabs.push(t);
        }
    }
    let pane_states = kept
        .iter()
        .map(|p| BrowserPaneState {
            id: p.id.clone(),
            active: p.active.clone(),
        })
        .collect();
    BrowserState {
        tabs,
        active,
        panes: Some(pane_states),
    }
}

/// Finds a tab's `(pane_index, tab_index)` inside `panes`.
pub fn find_tab(panes: &Panes, id: Option<&str>) -> Option<(usize, usize)> {
    let id = id?;
    for (pi, pane) in panes.panes.iter().enumerate() {
        if let Some(ti) = pane.tabs.iter().position(|t| t.id.as_ref() == id) {
            return Some((pi, ti));
        }
    }
    None
}

/// Removes tab `id` from its pane; drops any pane left empty (agentui's `take`).
pub fn take_tab(mut state: Panes, id: &str) -> Panes {
    let Some((pi, ti)) = find_tab(&state, Some(id)) else {
        return state;
    };
    let pane = &mut state.panes[pi];
    pane.tabs.remove(ti);
    if pane.tabs.is_empty() {
        let removed_id = pane.id.clone();
        state.panes.remove(pi);
        if state.focused.as_ref() == Some(&removed_id) {
            state.focused = if state.panes.is_empty() {
                None
            } else {
                let next_idx = pi.min(state.panes.len() - 1);
                Some(state.panes[next_idx].id.clone())
            };
        }
    } else if pane.active.as_deref() == Some(id) {
        let next_idx = ti.min(pane.tabs.len() - 1);
        pane.active = Some(pane.tabs[next_idx].id.clone());
    }
    state
}

/// Inserts `tab` into `pane_id` before `index` and focuses it (agentui's `put`).
pub fn put_tab(mut state: Panes, tab: BrowserTab, pane_id: &str, index: usize) -> Panes {
    for pane in &mut state.panes {
        if pane.id.as_ref() == pane_id {
            let at = index.min(pane.tabs.len());
            let tab_id = tab.id.clone();
            pane.tabs.insert(at, tab);
            pane.active = Some(tab_id);
            break;
        }
    }
    state.focused = Some(SharedString::from(pane_id.to_string()));
    state
}

fn open_in_new_tab(state: Panes, page: BrowserPage) -> Panes {
    let tab = BrowserTab::new(page);
    let focused_pane = state
        .focused
        .as_deref()
        .and_then(|f| state.panes.iter().find(|p| p.id.as_ref() == f));
    let Some(pane) = focused_pane else {
        let tab_id = tab.id.clone();
        return Panes {
            panes: vec![Pane {
                id: SharedString::from(FIRST_PANE),
                tabs: vec![tab],
                active: Some(tab_id),
            }],
            focused: Some(SharedString::from(FIRST_PANE)),
        };
    };
    let pane_id = pane.id.clone();
    let at = pane
        .active
        .as_deref()
        .and_then(|a| pane.tabs.iter().position(|t| t.id.as_ref() == a))
        .map_or(0, |i| i + 1);
    put_tab(state, tab, &pane_id, at)
}

/// Opens `page` in a new tab after the active tab, or selects an existing tab
/// currently showing `page.id`.
pub fn open_page(state: &BrowserState, page: BrowserPage) -> BrowserState {
    let mut ps = panes_of(state);
    for pane in &mut ps.panes {
        if let Some(existing) = pane
            .tabs
            .iter()
            .find(|t| t.current().is_some_and(|p| p.id == page.id))
        {
            pane.active = Some(existing.id.clone());
            ps.focused = Some(pane.id.clone());
            return state_of(&ps);
        }
    }
    state_of(&open_in_new_tab(ps, page))
}

/// Navigates to `page` inside `tab_id` (or the focused pane's active tab).
/// Replaces in place if the current page already has `page.id`; otherwise
/// truncates forward history and pushes `page`.
pub fn navigate_page(
    state: &BrowserState,
    page: BrowserPage,
    tab_id: Option<&str>,
) -> BrowserState {
    let mut ps = panes_of(state);
    let target = tab_id.map(str::to_string).or_else(|| {
        ps.focused
            .as_deref()
            .and_then(|f| ps.panes.iter().find(|p| p.id.as_ref() == f))
            .and_then(|p| p.active.as_deref())
            .map(str::to_string)
    });
    let Some((pi, ti)) = find_tab(&ps, target.as_deref()) else {
        return state_of(&open_in_new_tab(ps, page));
    };
    let tab = &mut ps.panes[pi].tabs[ti];
    if tab.current().is_some_and(|p| p.id == page.id) {
        tab.pages[tab.index] = page;
    } else {
        tab.pages.truncate(tab.index + 1);
        tab.pages.push(page);
        tab.index = tab.pages.len() - 1;
    }
    state_of(&ps)
}

/// Updates every history entry matching `page.id` across all tabs without
/// adding a new history entry.
pub fn update_page(state: &BrowserState, page: BrowserPage) -> BrowserState {
    let mut ps = panes_of(state);
    for pane in &mut ps.panes {
        for tab in &mut pane.tabs {
            for entry in &mut tab.pages {
                if entry.id == page.id {
                    *entry = page.clone();
                }
            }
        }
    }
    state_of(&ps)
}

fn in_tab_state(
    state: &BrowserState,
    tab_id: Option<&str>,
    f: impl FnOnce(&mut BrowserTab),
) -> BrowserState {
    let mut ps = panes_of(state);
    let target = tab_id.map(str::to_string).or_else(|| {
        ps.focused
            .as_deref()
            .and_then(|id| ps.panes.iter().find(|p| p.id.as_ref() == id))
            .and_then(|p| p.active.as_deref())
            .map(str::to_string)
    });
    let Some((pi, ti)) = find_tab(&ps, target.as_deref()) else {
        return state.clone();
    };
    f(&mut ps.panes[pi].tabs[ti]);
    state_of(&ps)
}

/// Steps backward one page in `tab_id` (or the active tab).
pub fn step_back(state: &BrowserState, tab_id: Option<&str>) -> BrowserState {
    in_tab_state(state, tab_id, |tab| {
        tab.index = tab.index.saturating_sub(1);
    })
}

/// Steps forward one page in `tab_id` (or the active tab).
pub fn step_forward(state: &BrowserState, tab_id: Option<&str>) -> BrowserState {
    in_tab_state(state, tab_id, |tab| {
        if !tab.pages.is_empty() {
            tab.index = (tab.index + 1).min(tab.pages.len() - 1);
        }
    })
}

/// Selects `tab_id` in its pane and focuses that pane.
pub fn select_tab(state: &BrowserState, tab_id: &str) -> BrowserState {
    let mut ps = panes_of(state);
    let Some((pi, _)) = find_tab(&ps, Some(tab_id)) else {
        return state.clone();
    };
    if ps.panes[pi].active.as_deref() == Some(tab_id)
        && ps.focused.as_deref() == Some(ps.panes[pi].id.as_ref())
    {
        return state.clone();
    }
    ps.panes[pi].active = Some(SharedString::from(tab_id.to_string()));
    ps.focused = Some(ps.panes[pi].id.clone());
    state_of(&ps)
}

/// Focuses `pane_id` without changing its active tab.
pub fn focus_pane(state: &BrowserState, pane_id: &str) -> BrowserState {
    let mut ps = panes_of(state);
    if ps.focused.as_deref() == Some(pane_id) || !ps.panes.iter().any(|p| p.id.as_ref() == pane_id)
    {
        return state.clone();
    }
    ps.focused = Some(SharedString::from(pane_id.to_string()));
    state_of(&ps)
}

/// Closes `tab_id`, activating the adjacent tab and removing empty panes.
pub fn close_tab(state: &BrowserState, tab_id: &str) -> BrowserState {
    let ps = panes_of(state);
    if find_tab(&ps, Some(tab_id)).is_none() {
        return state.clone();
    }
    state_of(&take_tab(ps, tab_id))
}

/// Moves `tab_id` to `to_pane` before `to_index` and focuses it.
pub fn move_tab(
    state: &BrowserState,
    tab_id: &str,
    to_pane: &str,
    to_index: usize,
) -> BrowserState {
    let ps = panes_of(state);
    let Some((pi, ti)) = find_tab(&ps, Some(tab_id)) else {
        return state.clone();
    };
    if !ps.panes.iter().any(|p| p.id.as_ref() == to_pane) {
        return state.clone();
    }
    let same_pane = ps.panes[pi].id.as_ref() == to_pane;
    let index = if same_pane && ti < to_index {
        to_index - 1
    } else {
        to_index
    };
    if same_pane && ti == index {
        return state.clone();
    }
    let tab = ps.panes[pi].tabs[ti].clone();
    let taken = take_tab(ps, tab_id);
    if !taken.panes.iter().any(|p| p.id.as_ref() == to_pane) {
        return state.clone();
    }
    state_of(&put_tab(taken, tab, to_pane, index))
}

/// Moves `tab_id` into a newly created pane beside `beside` (or its own pane).
pub fn split_tab(
    state: &BrowserState,
    tab_id: &str,
    side: SplitSide,
    beside: Option<&str>,
) -> BrowserState {
    let ps = panes_of(state);
    let Some((pi, ti)) = find_tab(&ps, Some(tab_id)) else {
        return state.clone();
    };
    let by = beside.unwrap_or(ps.panes[pi].id.as_ref()).to_string();
    let tab = ps.panes[pi].tabs[ti].clone();
    let mut taken = take_tab(ps, tab_id);
    let Some(index) = taken.panes.iter().position(|p| p.id.as_ref() == by) else {
        return state.clone();
    };
    let pane_id = next_pane_id();
    let new_pane = Pane {
        id: pane_id.clone(),
        active: Some(tab.id.clone()),
        tabs: vec![tab],
    };
    let insert_at = match side {
        SplitSide::Start => index,
        SplitSide::End => index + 1,
    };
    taken.panes.insert(insert_at, new_pane);
    taken.focused = Some(pane_id);
    state_of(&taken)
}

/// Builds a fresh start-tab [`BrowserPage`] whose id (`browser-start-N`) does
/// not collide with any page currently in `state`.
pub fn next_start_page(state: &BrowserState, title: SharedString) -> BrowserPage {
    let ids: HashSet<&str> = state
        .tabs
        .iter()
        .flat_map(|t| t.pages.iter().map(|p| p.id.as_ref()))
        .collect();
    let mut n = 1usize;
    let id = loop {
        let candidate = format!("browser-start-{n}");
        if !ids.contains(candidate.as_str()) {
            break SharedString::from(candidate);
        }
        n += 1;
    };
    BrowserPage {
        id,
        title,
        content: BrowserContent::start(),
        ..Default::default()
    }
}

/// Signal-backed browser controller for Rust callers (agentui's `useBrowser`).
#[derive(Clone, Copy)]
pub struct BrowserController {
    /// Current state signal.
    pub state: Signal<BrowserState>,
}

impl BrowserController {
    /// Creates a new controller initialized with `initial`.
    pub fn new(initial: BrowserState) -> Self {
        Self {
            state: signal(initial),
        }
    }

    /// Reads the current [`BrowserState`] reactively.
    pub fn get(&self) -> BrowserState {
        self.state.get()
    }

    /// Opens `page` in a new tab or selects the tab showing it.
    pub fn open(&self, page: BrowserPage) {
        self.state.update(|s| *s = open_page(s, page));
    }

    /// Navigates to `page` in `tab_id` (or the active tab).
    pub fn navigate(&self, page: BrowserPage, tab_id: Option<&str>) {
        self.state.update(|s| *s = navigate_page(s, page, tab_id));
    }

    /// Updates `page` wherever it appears in history.
    pub fn update(&self, page: BrowserPage) {
        self.state.update(|s| *s = update_page(s, page));
    }

    /// Steps backward in `tab_id` (or the active tab).
    pub fn back(&self, tab_id: Option<&str>) {
        self.state.update(|s| *s = step_back(s, tab_id));
    }

    /// Steps forward in `tab_id` (or the active tab).
    pub fn forward(&self, tab_id: Option<&str>) {
        self.state.update(|s| *s = step_forward(s, tab_id));
    }

    /// Selects `tab_id` and focuses its pane.
    pub fn select(&self, tab_id: &str) {
        self.state.update(|s| *s = select_tab(s, tab_id));
    }

    /// Focuses `pane_id`.
    pub fn focus(&self, pane_id: &str) {
        self.state.update(|s| *s = focus_pane(s, pane_id));
    }

    /// Closes `tab_id`.
    pub fn close(&self, tab_id: &str) {
        self.state.update(|s| *s = close_tab(s, tab_id));
    }

    /// Moves `tab_id` to `to_pane` before `to_index`.
    pub fn move_tab(&self, tab_id: &str, to_pane: &str, to_index: usize) {
        self.state
            .update(|s| *s = move_tab(s, tab_id, to_pane, to_index));
    }

    /// Splits `tab_id` into a new pane beside `beside` (or its own pane).
    pub fn split(&self, tab_id: &str, side: SplitSide, beside: Option<&str>) {
        self.state
            .update(|s| *s = split_tab(s, tab_id, side, beside));
    }
}

/// Creates a signal-backed [`BrowserController`] (agentui's `useBrowser`).
pub fn use_browser(default_value: BrowserState) -> BrowserController {
    BrowserController::new(default_value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code_page(id: &'static str) -> BrowserPage {
        BrowserPage {
            id: SharedString::from(id),
            title: SharedString::from(id),
            content: BrowserContent::code(id, None),
            ..Default::default()
        }
    }

    #[test]
    fn navigation_opens_once_preserves_history_and_updates_in_place() {
        let mut s = BrowserState::default();
        s = open_page(&s, code_page("one"));
        s = open_page(&s, code_page("two"));
        s = open_page(&s, code_page("one"));
        assert_eq!(s.tabs.len(), 2);

        s = navigate_page(&s, code_page("three"), None);
        s = navigate_page(&s, code_page("three"), None);
        let active = s.active.clone().unwrap();
        let tab = s.tabs.iter().find(|t| t.id == active).unwrap();
        assert_eq!(tab.pages.len(), 2);

        s = step_back(&s, None);
        let mut updated = code_page("three");
        updated.title = "Updated".into();
        s = update_page(&s, updated);
        s = step_forward(&s, None);
        let tab = s.tabs.iter().find(|t| t.id == active).unwrap();
        assert_eq!(tab.current().unwrap().title, "Updated");

        s = step_back(&s, None);
        s = navigate_page(&s, code_page("four"), None);
        let tab = s.tabs.iter().find(|t| t.id == active).unwrap();
        let ids: Vec<&str> = tab.pages.iter().map(|p| p.id.as_ref()).collect();
        assert_eq!(ids, vec!["one", "four"]);
    }

    #[test]
    fn repeated_visits_retain_history_and_same_id_replaces_current() {
        let mut s = BrowserState::default();
        s = open_page(&s, code_page("one"));
        s = navigate_page(&s, code_page("two"), None);
        let mut revisited = code_page("one");
        revisited.title = "Revisited".into();
        s = navigate_page(&s, revisited, None);
        let titles: Vec<&str> = s.tabs[0].pages.iter().map(|p| p.title.as_ref()).collect();
        assert_eq!(titles, vec!["one", "two", "Revisited"]);

        s = step_back(&s, None);
        let mut replaced = code_page("two");
        replaced.title = "Replaced".into();
        s = navigate_page(&s, replaced, None);
        assert_eq!(s.tabs[0].index, 1);
        let titles: Vec<&str> = s.tabs[0].pages.iter().map(|p| p.title.as_ref()).collect();
        assert_eq!(titles, vec!["one", "Replaced", "Revisited"]);

        s = step_forward(&s, None);
        assert_eq!(s.tabs[0].current().unwrap().title, "Revisited");
    }

    #[test]
    fn panes_split_move_and_collapse_empty_panes() {
        let mut s = BrowserState::default();
        s = open_page(&s, code_page("a"));
        let tab_a = s.active.clone().unwrap();
        s = open_page(&s, code_page("b"));
        let tab_b = s.active.clone().unwrap();

        // Splitting alone fails (no-op when only 1 tab in pane), splitting with 2 creates 2 panes.
        s = split_tab(&s, &tab_b, SplitSide::End, None);
        assert_eq!(s.panes.as_ref().unwrap().len(), 2);
        assert_eq!(s.active.as_deref(), Some(tab_b.as_ref()));

        // Splitting tab_b again when alone beside its own pane is a no-op.
        let before = s.clone();
        s = split_tab(&s, &tab_b, SplitSide::End, None);
        assert_eq!(s, before);

        // Moving tab_b back into first pane collapses the second pane and clears `panes`.
        let first_pane = s.panes.as_ref().unwrap()[0].id.clone();
        s = move_tab(&s, &tab_b, &first_pane, 0);
        assert!(s.panes.is_none());
        let order: Vec<&str> = s.tabs.iter().map(|t| t.id.as_ref()).collect();
        assert_eq!(order, vec![tab_b.as_ref(), tab_a.as_ref()]);

        // Closing the active tab selects the neighbor; closing the last empties state.
        s = close_tab(&s, &tab_b);
        assert_eq!(s.active.as_deref(), Some(tab_a.as_ref()));
        s = close_tab(&s, &tab_a);
        assert!(s.tabs.is_empty());
        assert!(s.active.is_none());
    }

    #[test]
    fn opaque_path_ids_survive_reorder_and_split() {
        let t1 = BrowserTab {
            id: r#"file:a"b.txt"#.into(),
            pages: vec![code_page("a")],
            index: 0,
            pane: None,
            pinned: false,
        };
        let t2 = BrowserTab {
            id: r#"file:c\d'].ts"#.into(),
            pages: vec![code_page("c")],
            index: 0,
            pane: None,
            pinned: false,
        };
        let s = BrowserState {
            tabs: vec![t1, t2],
            active: Some(r#"file:a"b.txt"#.into()),
            panes: None,
        };
        let s = move_tab(&s, r#"file:a"b.txt"#, FIRST_PANE, 2);
        let ids: Vec<&str> = s.tabs.iter().map(|t| t.id.as_ref()).collect();
        assert_eq!(ids, vec![r#"file:c\d'].ts"#, r#"file:a"b.txt"#]);
        let s = split_tab(&s, r#"file:a"b.txt"#, SplitSide::End, None);
        assert_eq!(s.panes.as_ref().unwrap().len(), 2);
        assert_eq!(s.active.as_deref(), Some(r#"file:a"b.txt"#));
    }

    #[test]
    fn resolve_web_address_normalizes_local_and_rejects_unsafe_schemes() {
        assert_eq!(
            resolve_web_address("example.com")
                .unwrap()
                .location
                .as_deref(),
            Some("https://example.com/")
        );
        assert_eq!(
            resolve_web_address("example.com:8443/docs")
                .unwrap()
                .location
                .as_deref(),
            Some("https://example.com:8443/docs")
        );
        assert_eq!(
            resolve_web_address("localhost:5173/pricing")
                .unwrap()
                .location
                .as_deref(),
            Some("http://localhost:5173/pricing")
        );
        assert_eq!(
            resolve_web_address("127.0.0.1:3000")
                .unwrap()
                .location
                .as_deref(),
            Some("http://127.0.0.1:3000/")
        );
        assert_eq!(
            resolve_web_address("linux-box:8080")
                .unwrap()
                .location
                .as_deref(),
            Some("http://linux-box:8080/")
        );
        assert_eq!(
            resolve_web_address("example.com:8443")
                .unwrap()
                .location
                .as_deref(),
            Some("https://example.com:8443/")
        );
        assert_eq!(
            resolve_web_address("example.com:443")
                .unwrap()
                .location
                .as_deref(),
            Some("https://example.com/")
        );
        assert!(resolve_web_address("javascript:alert(1)").is_none());
        assert!(resolve_web_address("file:///sample").is_none());
        assert!(resolve_web_address("data:text/html,hi").is_none());
        assert!(resolve_web_address("   ").is_none());
    }

    #[test]
    fn browser_file_from_validates_payload_strictly() {
        assert!(browser_file_from("").is_none());
        assert!(browser_file_from("invalid").is_none());
        assert!(browser_file_from(r#"{"name":1}"#).is_none());
        assert_eq!(
            browser_file_from(r#"{"name":"src","path":"src","directory":true}"#),
            Some(BrowserDraggedFile {
                name: "src".into(),
                path: "src".into(),
                directory: true,
            })
        );
        assert_eq!(
            browser_file_from(r#"{"name":"package.json","path":"package.json","directory":false}"#),
            Some(BrowserDraggedFile {
                name: "package.json".into(),
                path: "package.json".into(),
                directory: false,
            })
        );
    }

    #[test]
    fn path_of_and_address_display_match_agentui() {
        let mut p = code_page("hero.png");
        p.location = Some("public/assets/hero.png".into());
        let segs: Vec<SharedString> = path_of(&p).into_iter().map(|s| s.label).collect();
        assert_eq!(
            segs,
            vec![SharedString::from("public"), SharedString::from("assets")]
        );

        p.location = Some("https://example.com/pricing".into());
        assert!(path_of(&p).is_empty());

        assert_eq!(
            split_address_display("https://example.com/"),
            Some(("example.com", ""))
        );
        assert_eq!(
            split_address_display("http://localhost:5173/pricing"),
            Some(("localhost:5173", "/pricing"))
        );
        assert_eq!(split_address_display("plain text"), None);
    }

    #[test]
    fn next_start_page_avoids_existing_ids() {
        let mut s = BrowserState::default();
        let p1 = next_start_page(&s, "New tab".into());
        assert_eq!(p1.id, "browser-start-1");
        s = open_page(&s, p1);
        let p2 = next_start_page(&s, "New tab".into());
        assert_eq!(p2.id, "browser-start-2");
    }
}

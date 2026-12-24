//! FilesViewer: agentui's `src/components/files-viewer.tsx`, written by
//! hand: a folder's
//! files as a file manager has them, in a ViewerFrame: a tree of rows
//! (nsh's virtualized list), a grid of thumbnails (the crate's
//! VirtualGrid), columns of folder after folder, or a gallery of the
//! picked one over a strip. What it knows of the files apart from drawing
//! them is `crate::viewers::files`. agentui finds the row to focus with
//! `querySelectorAll("[data-file]")` and a MutationObserver; here each row
//! registers its element by the file's id while it exists, and a row made
//! after a key picked it focuses itself as it is laid out.
// tsx2rs-override: src/components/files-viewer.tsx#FilesViewer
// source-sha256: a36cecff3cbabc76f4800e1ac1c0b8a691a821d554f910b826ee53c74896acf5
// source-rev: 00d0a93
// tsx2rs-override: src/components/files-viewer.tsx#FilesColumns
// source-sha256: 6fef0fd5dba3368b8dfa1bfb17553fe8836f589c06f7177d1c209b2dbc26573e
// source-rev: 00d0a93
// tsx2rs-override: src/components/files-viewer.tsx#FilesGallery
// source-sha256: c926ba421c81b1ac590e2f2e24d2f4727563a3fb0cd3a9847c8cae3f6d1aae4b
// source-rev: 00d0a93
// tsx2rs-override: src/components/files-viewer.tsx#FilePreview
// source-sha256: aa7b7cc0beee8b8b0c0ebd7a27bcd9d28771ea81ff219c13c9b35164f4ba9152
// source-rev: 00d0a93

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use nsh_core::{
    AccessibilityState, AccessibilityValue, Cursor, LineHeight, LiveRegion, MouseEvent, PressEvent,
    RevealOptions, ScrollAlignment, element::Idiom, keymap::When, prelude::*,
};

use crate::scroll::{scroll, virtual_list};
use crate::{
    components::{
        viewer::{
            ViewerFilter, ViewerLabels, ViewerPathSegment, viewer_filter, viewer_frame, viewer_tool,
        },
        virtual_grid::{VirtualGridCell, VirtualGridEstimate, virtual_grid},
    },
    func::Func,
    node::{Node, Nodes},
    text_input::TextInputMethods,
    theme::{color, number},
    ui::{
        dropdown_menu::{
            dropdown_menu_group, dropdown_menu_label, dropdown_menu_radio_group,
            dropdown_menu_radio_item, dropdown_menu_separator,
        },
        icon::{IconName, glyph_stroked},
        kbd::kbd,
        spinner::spinner,
    },
    viewers::{
        file::ViewerFile,
        files::{
            self, FileRow, FilesFiltering, FilesGroup, FilesSort, FilesView, FilesViewerLabels,
            FolderAction, Level, LevelFilter, Matcher, Place, Row, SortBy, SortCache,
        },
    },
};

/// What runs before the viewer handles a press: `true` prevents it.
type OnFilePress = Func<dyn Fn(&PressEvent) -> bool>;

/// agentui's `fileProps`: a file's element's properties, by file.
type FilePropsFn = Func<dyn Fn(&ViewerFile) -> FileElementProps>;

/// App-provided properties for a file's element (agentui's `fileProps`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileElementProps {
    /// Overrides the file's accessible name (`aria-label`).
    pub accessibility_label: Option<SharedString>,
    /// Accessible description (`aria-description`); a group's label takes
    /// precedence, as in agentui.
    pub accessibility_description: Option<SharedString>,
    /// Automation id (`testID`), overriding the default `file-*:<id>`.
    pub test_id: Option<SharedString>,
    /// Additional style refinement applied to the file's element (`className`).
    pub style: Option<
        Func<dyn Fn(nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement>,
    >,
    /// Runs before the viewer handles a press (`onClick`). Returning `true`
    /// prevents the viewer's select/open (agentui's `event.preventDefault()`).
    pub on_press: Option<OnFilePress>,
    /// Runs before the viewer handles focus (`onFocus`).
    pub on_focus: Option<Func<dyn Fn()>>,
}

/// Port-only per-file attributes passed from TSX `fileProps` through the face.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FileAttrs {
    /// File id these attributes belong to.
    pub id: SharedString,
    /// Overrides the file's accessible name (`aria-label` / `accessibilityLabel`).
    pub accessibility_label: Option<SharedString>,
    /// Accessible description (`aria-description` / `accessibilityDescription`).
    pub accessibility_description: Option<SharedString>,
    /// Automation id (`testID`).
    pub test_id: Option<SharedString>,
    /// Whether the TSX app provided an `onClick`/`onPress` handler.
    #[prop(default)]
    pub has_press: bool,
    /// Whether the TSX app provided an `onFocus` handler.
    #[prop(default)]
    pub has_focus: bool,
}

/// agentui's `openOn`: what opens a file after picking it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FilesOpenOn {
    /// A double click (default).
    #[default]
    #[prop(rename = "double-click")]
    DoubleClick,
    /// A single click.
    Click,
}

/// agentui's `count`: what the facts count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FilesCount {
    /// All loaded descendants (default).
    #[default]
    All,
    /// Only the filtered top level.
    Level,
    /// Only one folder's files: `count_folder`.
    Folder,
}

/// A column's width the reader set (agentui's `columnWidths`: by depth).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct FilesColumnWidth {
    /// Its depth, 0 the folder shown.
    pub depth: f64,
    /// Its width, in points.
    pub width: f64,
}

/// What a files viewer asks its `render_part` for: a file's node given with
/// no Rust form (a TSX app's JSX).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FilesPart {
    /// The file's id.
    pub id: SharedString,
    /// `"icon"`, `"thumbnail"`, `"badge"`, `"caption"` or `"preview"`.
    pub part: SharedString,
}

/// The props of [`FilesViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilesViewerProps {
    /// agentui's `files`: the folder's files and folders, held once
    /// (`FileList`: a `Vec<ViewerFile>` turned into one is not copied
    /// again by the viewer).
    pub files: Prop<Option<crate::viewers::file::FileList>>,
    /// agentui's `groups`: or its files in groups, each under its heading.
    pub groups: Prop<Option<Vec<FilesGroup>>>,
    /// agentui's `view`: the app's to keep.
    pub view: Prop<Option<FilesView>>,
    /// agentui's `defaultView` (list).
    #[prop(default)]
    pub default_view: Prop<FilesView>,
    /// agentui's `views`: offered in the toolbar, in its order (all four).
    #[prop(default = FilesView::ALL.to_vec())]
    pub views: Prop<Vec<FilesView>>,
    /// agentui's `selected`: the one picked, by id.
    pub selected: Prop<Option<SharedString>>,
    /// agentui's `folderAction` (expand).
    #[prop(default)]
    pub folder_action: Prop<FolderAction>,
    /// agentui's `tree` (true): false shows only this level.
    #[prop(default = true)]
    pub tree: Prop<bool>,
    /// agentui's `openOn` (double click).
    #[prop(default)]
    pub open_on: Prop<FilesOpenOn>,
    /// agentui's `loading`: the files are still coming.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// agentui's `query`: the filter's text, the app's to keep.
    pub query: Prop<Option<SharedString>>,
    /// agentui's `filtering` (local).
    #[prop(default)]
    pub filtering: Prop<FilesFiltering>,
    /// agentui's `levelFilter`.
    pub level_filter: Prop<Option<LevelFilter>>,
    /// agentui's `count` (all).
    #[prop(default)]
    pub count: Prop<FilesCount>,
    /// The folder `count: { folder }` counts, by id; `None` the top level.
    pub count_folder: Prop<Option<SharedString>>,
    /// agentui's `header` (true): the list's column header.
    #[prop(default = true)]
    pub header: Prop<bool>,
    /// agentui's `filter` (true): the toolbar's filter.
    #[prop(default = true)]
    pub filter: Prop<bool>,
    /// agentui's `searching`: the app's search under way.
    #[prop(default)]
    pub searching: Prop<bool>,
    /// agentui's `expanded`: the folders open, the app's to keep.
    pub expanded: Prop<Option<Vec<SharedString>>>,
    /// agentui's `defaultExpanded`.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// agentui's `sort`, where the app keeps it (`sort_controlled`); `None`
    /// is its own order.
    pub sort: Prop<Option<FilesSort>>,
    /// Whether the app keeps the sort (agentui's `sort` given, `null` too).
    #[prop(default)]
    pub sort_controlled: Prop<bool>,
    /// agentui's `defaultSort` (by name); `None` the app's order.
    #[prop(default = Some(FilesSort::default()))]
    pub default_sort: Prop<Option<FilesSort>>,
    /// agentui's `columnWidths`: the app's to keep.
    pub column_widths: Prop<Option<Vec<FilesColumnWidth>>>,
    /// agentui's `defaultColumnWidths`.
    #[prop(default)]
    pub default_column_widths: Prop<Vec<FilesColumnWidth>>,
    /// agentui's `preview`: the picked file large, rendered by the app.
    pub render_preview: Prop<Option<Renderer<FilesPart>>>,
    /// The files the app's preview shows something for (port-only: where
    /// agentui's `preview` returns nothing, the file's own shows); `None`,
    /// all of them.
    pub previews: Prop<Option<Vec<SharedString>>>,
    /// Renders a file's node given with no Rust form (a TSX app's JSX).
    pub render_part: Prop<Option<Renderer<FilesPart>>>,
    /// agentui's `fileProps`: per-file attributes and handlers from Rust.
    pub file_props: Prop<Option<FilePropsFn>>,
    /// Port-only per-file attributes from TSX `fileProps`.
    pub file_attrs: Prop<Option<Vec<FileAttrs>>>,
    /// agentui's `now`: the time, for how long ago each changed.
    pub now: Prop<Option<f64>>,
    /// agentui's `controls`: at the start of the status bar.
    pub controls: Prop<Option<Slot>>,
    /// agentui's `details`: facts after its own.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// agentui's `labels`, its own words.
    #[prop(default)]
    pub labels: Prop<FilesViewerLabels>,
    /// Functions supplied alongside the caller's text labels.
    pub format_labels: Prop<Option<crate::func::FormatLabels>>,
    /// agentui's `labels`, its frame's words.
    #[prop(default)]
    pub frame_labels: Prop<ViewerLabels>,
    /// agentui's `icon` (a folder's).
    pub icon: Prop<Option<Slot>>,
    /// agentui's `menu`: after its sort items.
    pub menu: Prop<Option<Slot>>,
    /// agentui's `start`: in the path's place (the filter takes it while open).
    pub start: Prop<Option<Slot>>,
    /// The frame's `name`.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The frame's `path`.
    #[prop(default)]
    pub path: Prop<Vec<ViewerPathSegment>>,
    /// The frame's Back (`onBack` given).
    #[prop(default)]
    pub has_back: Prop<bool>,
    /// The frame's Forward (`onForward` given).
    #[prop(default)]
    pub has_forward: Prop<bool>,
    /// The frame's Add to chat (`onAddToChat` given).
    #[prop(default)]
    pub has_add_to_chat: Prop<bool>,
    /// agentui's `className`, on the frame.
    pub class: Prop<Option<SharedString>>,
}

/// The events of a [`FilesViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilesViewerEvent {
    /// `onSelect`.
    #[args(file)]
    Select(ViewerFile),
    /// `onOpen`.
    #[args(file)]
    Open(ViewerFile),
    /// Middle click or modifier-click (`Ctrl`/`Cmd` + click) to open a file in a new tab
    /// (agentui's `FilesPage` `fileProps.onClick`).
    #[args(file)]
    OpenNewTab(ViewerFile),
    /// `onUp`: the folder above, from a flat list.
    Up,
    /// `onViewChange`.
    #[args(view)]
    ViewChange(FilesView),
    /// `onQueryChange`.
    #[args(query)]
    QueryChange(SharedString),
    /// `onExpandedChange`: the folders open, and the one that changed.
    ExpandedChange {
        /// The folders open.
        expanded: Vec<SharedString>,
        /// The one opened or closed.
        file: ViewerFile,
    },
    /// `onSortChange`: `None` the app's order.
    #[args(sort)]
    SortChange(Option<FilesSort>),
    /// `onColumnWidthsChange`.
    #[args(widths)]
    ColumnWidthsChange(Vec<FilesColumnWidth>),
    /// The frame's Back.
    Back,
    /// The frame's Forward.
    Forward,
    /// The frame's Add to chat.
    AddToChat,
    /// The frame's path segment picked.
    #[args(index)]
    SelectSegment(f64),
    /// A file's TSX `fileProps` press handler (`onClick`/`onPress`).
    #[args(file)]
    FilePress(ViewerFile),
    /// A file's TSX `fileProps` focus handler (`onFocus`).
    #[args(file)]
    FileFocus(ViewerFile),
    /// Pointer entered (`Some`) or left (`None`) a file entry (`onIntent`).
    #[args(file)]
    Intent(Option<ViewerFile>),
}

/// A rem, in points (agentui's sizes in rem).
const REM: f64 = 16.0;
/// A column's width and the preview's narrowest, in rem.
const COLUMN_WIDTH: f64 = 11.0;
const PREVIEW_WIDTH: f64 = 15.0;
const MIN_COLUMN_WIDTH: f64 = 10.0;
const MAX_COLUMN_WIDTH: f64 = 30.0;

fn coarse() -> bool {
    !matches!(crate::platform::idiom(), Idiom::Desktop)
}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64)
}

fn icon(name: IconName, size: f32) -> nsh_core::element::Image {
    glyph_stroked(move || name, None, "2")
        .size(px(size))
        .flex_shrink_0()
        .accessible(false)
}

/// A directional arrow/chevron rotated 180° in right-to-left layouts
/// (agentui's `rtl:rotate-180`).
fn directional_icon(name: IconName, size: f32) -> nsh_core::element::Image {
    icon(name, size).style_with(|s| {
        if nsh_core::element::layout_rtl() {
            s.rotate(deg(180.0))
        } else {
            s
        }
    })
}

/// The arrow keys as they read: left and right swapped right to left
/// (agentui's `logicalKey`).
fn logical_key(key: &str) -> &str {
    if !nsh_core::element::layout_rtl() {
        return key;
    }
    match key {
        "left" => "right",
        "right" => "left",
        "shift+left" => "shift+right",
        "shift+right" => "shift+left",
        other => other,
    }
}

fn small_text(s: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
    s.text_size(px(number::text_xs()))
        .line_height(LineHeight::Points(px(number::leading_xs())))
}

fn tiny_text(s: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
    s.text_size(px(number::text_2xs()))
        .line_height(LineHeight::Points(px(number::leading_2xs())))
}

/// A name with what the filter found in it marked (agentui's
/// `SearchHighlight` of the query): nested texts, the marks as its.
fn highlighted(name: SharedString, query: &str) -> AnyElement {
    let query = query.trim();
    let marks = if query.is_empty() {
        Vec::new()
    } else {
        crate::components::conversation_find::text_matches(&name, query)
    };
    if marks.is_empty() {
        return text(name).number_of_lines(1).into_element();
    }
    let mut out = text("").number_of_lines(1);
    let mut at = 0;
    for (start, end) in marks {
        if start > at {
            out = out.child(text(SharedString::from(name[at..start].to_owned())));
        }
        out = out.child(
            text(SharedString::from(name[start..end].to_owned()))
                .font_weight(FontWeight::SEMIBOLD)
                .style_with(|s| {
                    s.bg(color::foreground().opacity(0.1))
                        .text_color(color::foreground())
                        .rounded(px(number::radius_xs()))
                }),
        );
        at = end;
    }
    if at < name.len() {
        out = out.child(text(SharedString::from(name[at..].to_owned())));
    }
    out.into_element()
}

/// A file's status after its name: a small boxed letter, said in words.
fn file_status(status: SharedString, label: SharedString) -> AnyElement {
    view()
        .test_id("file-status")
        .ml_1()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .accessible(true)
        .label(label)
        .style_with(|s| {
            s.rounded(px(number::radius_sm()))
                .ring(px(1.0))
                .ring_color(color::border())
        })
        .child(
            text(status)
                .accessible(false)
                .font_family(crate::ui::text::mono_family())
                .font_weight(FontWeight::SEMIBOLD)
                .style_with(|s| {
                    s.text_size(px(number::text_2xs()))
                        .line_height(LineHeight::Points(px(number::text_2xs())))
                        .text_color(color::foreground().opacity(0.8))
                }),
        )
        .into_element()
}

/// A group's heading among the rows or tiles: shown, not an item (its
/// files say it).
fn group_heading(heading: SharedString) -> AnyElement {
    view()
        .test_id("files-viewer-group")
        .flex_row()
        .h_8()
        .items_end()
        .px_2()
        .pb_1()
        .accessibility_elements_hidden(true)
        .font_weight(FontWeight::MEDIUM)
        .style_with(|s| tiny_text(s).text_color(color::muted_foreground()))
        .child(text(heading).accessible(false))
        .into_element()
}

/// The props the views read (each a `Copy` handle).
#[derive(Clone, Copy)]
struct P {
    selected: Prop<Option<SharedString>>,
    tree: Prop<bool>,
    folder_action: Prop<FolderAction>,
    open_on: Prop<FilesOpenOn>,
    render_part: Prop<Option<Renderer<FilesPart>>>,
    file_props: Prop<Option<FilePropsFn>>,
    file_attrs: Prop<Option<Vec<FileAttrs>>>,
    render_preview: Prop<Option<Renderer<FilesPart>>>,
    previews: Prop<Option<Vec<SharedString>>>,
    loading: Prop<bool>,
    searching: Prop<bool>,
    header: Prop<bool>,
    name: Prop<SharedString>,
    column_widths: Prop<Option<Vec<FilesColumnWidth>>>,
}

/// The files' places by id, with the address of the file list they index.
type PlaceIndex = (usize, Rc<HashMap<SharedString, Place>>);

/// The state the views share (agentui's `FilesViewer` closure).
#[derive(Clone, Copy)]
struct St {
    p: P,
    cx: Scope<FilesViewerEvent>,
    labels: Memo<FilesViewerLabels>,
    files: Memo<Rc<Vec<ViewerFile>>>,
    /// Each loaded file's place by its id, made the first time one is
    /// looked up and again once the files change (agentui's `byId`, a memo
    /// there; here not built at mount, where nothing is looked up).
    index: Stored<Option<PlaceIndex>>,
    view: Memo<FilesView>,
    query: Memo<SharedString>,
    matching: Memo<SharedString>,
    results: Memo<bool>,
    scope: Memo<Option<LevelFilter>>,
    sort: Memo<Option<FilesSort>>,
    expanded: Memo<Rc<HashSet<SharedString>>>,
    rows: Memo<Rc<Vec<Row>>>,
    /// The rows' keys and each key's row.
    keys: Memo<Rc<Vec<SharedString>>>,
    by_key: Memo<Rc<HashMap<SharedString, usize>>>,
    /// The file rows, by their place among the rows.
    entries: Memo<Rc<Vec<usize>>>,
    cache: Stored<SortCache>,
    pending: Stored<bool>,
    focused: Stored<HashMap<SharedString, ElementRef>>,
    group_of: Memo<Rc<HashMap<SharedString, SharedString>>>,
    has_modified: Memo<bool>,
    has_size: Memo<bool>,
    at: Memo<f64>,
    own_expanded: Signal<HashSet<SharedString>>,
    own_widths: Signal<Vec<FilesColumnWidth>>,
    own_sort: Signal<Option<FilesSort>>,
}

impl St {
    /// The index of the files shown now (subscribing to them).
    fn index(&self) -> Rc<HashMap<SharedString, Place>> {
        let (at, files) = self.files.with(|f| (Rc::as_ptr(f) as usize, f.clone()));
        if let Some((made, index)) = self.index.with(|i| i.clone())
            && made == at
        {
            return index;
        }
        let index = Rc::new(files::index_of(&files));
        self.index.replace(Some((at, index.clone())));
        index
    }

    fn place(&self, id: &str) -> Option<Place> {
        self.index().get(id).cloned()
    }

    fn file(&self, id: &str) -> Option<ViewerFile> {
        let place = self.place(id)?;
        self.files.with(|f| files::at(f, &place.path).cloned())
    }

    fn parent_of(&self, id: &str) -> Option<SharedString> {
        self.index().get(id).and_then(|p| p.parent.clone())
    }

    fn row(&self, key: &str) -> Option<Row> {
        let at = self.by_key.with(|b| b.get(key).copied())?;
        self.rows.with(|r| r.get(at).cloned())
    }

    fn entry_rows(&self) -> Vec<FileRow> {
        self.rows.with(|rows| {
            self.entries
                .with(|e| e.iter().filter_map(|&i| rows[i].file().cloned()).collect())
        })
    }

    fn selected(&self) -> Option<SharedString> {
        self.p.selected.get()
    }

    fn select(&self, file: &ViewerFile) {
        let full = self.file(&file.id).unwrap_or_else(|| file.clone());
        self.cx.emit(FilesViewerEvent::Select(full));
    }

    fn open(&self, file: &ViewerFile) {
        let full = self.file(&file.id).unwrap_or_else(|| file.clone());
        self.cx.emit(FilesViewerEvent::Open(full));
    }

    /// agentui's `pick`: a key's pick, focused once it is shown.
    fn pick(&self, file: Option<ViewerFile>) {
        let Some(file) = file.filter(|f| !f.disabled) else {
            return;
        };
        self.pending.replace(true);
        self.select(&file);
        self.focus_pending(Some(file.id));
    }

    /// The picked one focused, if a key asked and it is shown.
    fn focus_pending(&self, id: Option<SharedString>) {
        if !self.pending.get() {
            return;
        }
        let id = id
            .or_else(|| untracked(|| self.selected()))
            .or_else(|| untracked(|| self.first_enabled().map(|f| f.file.id)));
        let Some(id) = id else { return };
        let found = self
            .focused
            .with(|f| f.get(&id).copied())
            .filter(|e| e.node().is_some());
        if let Some(element) = found {
            self.pending.replace(false);
            element.focus();
        }
    }

    fn first_enabled(&self) -> Option<FileRow> {
        self.entry_rows().into_iter().find(|r| !r.file.disabled)
    }

    fn expanded_has(&self, id: &str) -> bool {
        self.expanded.with(|e| e.contains(id))
    }

    /// agentui's `toggle`.
    fn toggle(&self, file: &ViewerFile, open: Option<bool>) {
        if file.disabled {
            return;
        }
        let now = untracked(|| self.expanded_has(&file.id));
        let open = open.unwrap_or(!now);
        if open == now {
            return;
        }
        let mut next: HashSet<SharedString> = untracked(|| self.expanded.with(|e| (**e).clone()));
        if open {
            next.insert(file.id.clone());
        } else {
            next.remove(&file.id);
        }
        let mut list: Vec<SharedString> = next.iter().cloned().collect();
        list.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        self.own_expanded.set(next);
        let full = self.file(&file.id).unwrap_or_else(|| file.clone());
        self.cx.emit(FilesViewerEvent::ExpandedChange {
            expanded: list,
            file: full,
        });
    }

    /// agentui's `activate`: Enter or a double click in the list.
    fn activate(&self, file: &ViewerFile) {
        if file.disabled {
            return;
        }
        let tree = untracked(|| self.p.tree.get());
        let view = untracked(|| self.view.get());
        if file.directory
            && untracked(|| self.p.folder_action.get()) == FolderAction::Expand
            && (tree || view != FilesView::List)
        {
            self.toggle(file, None);
        } else {
            self.open(file);
        }
    }

    /// A press on a file: picked, and opened on a click or a double click
    /// (agentui's `onClick` and `onDoubleClick`).
    /// App-provided properties for `file` from Rust `file_props` or TSX `file_attrs`.
    fn file_props_of(&self, file: &ViewerFile) -> Option<FileElementProps> {
        if let Some(f) = self.p.file_props.get_untracked() {
            return Some((f)(file));
        }
        let attrs = self.p.file_attrs.with_untracked(|list| {
            list.as_ref()
                .and_then(|v| v.iter().find(|a| a.id == file.id).cloned())
        })?;
        let cx = self.cx;
        let on_press = attrs.has_press.then(|| {
            let file = file.clone();
            Func(Rc::new(move |_: &PressEvent| {
                cx.emit(FilesViewerEvent::FilePress(file.clone()));
                false
            }) as Rc<dyn Fn(&PressEvent) -> bool>)
        });
        let on_focus = attrs.has_focus.then(|| {
            let file = file.clone();
            Func(Rc::new(move || {
                cx.emit(FilesViewerEvent::FileFocus(file.clone()));
            }) as Rc<dyn Fn()>)
        });
        Some(FileElementProps {
            accessibility_label: attrs.accessibility_label,
            accessibility_description: attrs.accessibility_description,
            test_id: attrs.test_id,
            style: None,
            on_press,
            on_focus,
        })
    }

    fn press(&self, file: &ViewerFile, e: &PressEvent, double: impl Fn(&ViewerFile)) {
        if let Some(own) = self.file_props_of(file)
            && let Some(handler) = own.on_press
            && (handler)(e)
        {
            return;
        }
        if file.disabled {
            return;
        }
        // Pressed, it has the focus (a browser's for an element with a tab
        // stop).
        if let Some(element) = self.focused.with(|f| f.get(&file.id).copied()) {
            element.focus();
        }
        if e.clicks >= 2 {
            if untracked(|| self.p.open_on.get()) == FilesOpenOn::DoubleClick {
                double(file);
            }
            return;
        }
        self.select(file);
        if (e.modifiers.ctrl || e.modifiers.cmd) && !file.directory {
            let full = self.file(&file.id).unwrap_or_else(|| file.clone());
            self.cx.emit(FilesViewerEvent::OpenNewTab(full));
            return;
        }
        if untracked(|| self.p.open_on.get()) == FilesOpenOn::Click {
            let view = untracked(|| self.view.get());
            if view == FilesView::List {
                self.activate(file);
            } else if view != FilesView::Columns
                || !file.directory
                || untracked(|| self.p.folder_action.get()) == FolderAction::Open
            {
                self.open(file);
            }
        }
    }

    /// A file's node: its text, a Rust app's node, or the app's render.
    fn part(
        &self,
        id: SharedString,
        name: &'static str,
        content: &Option<crate::node::Content>,
    ) -> Option<AnyElement> {
        match content {
            Some(crate::node::Content::None) => untracked(|| self.p.render_part.get()).map(|r| {
                r.render(
                    format!("{id}:{name}"),
                    FilesPart {
                        id,
                        part: name.into(),
                    },
                )
                .into_element()
            }),
            Some(c) => Some(c.place()),
            None => None,
        }
    }

    /// Its icon: the app's, or by its kind.
    fn file_icon(&self, file: &ViewerFile, open: bool, size: f32) -> AnyElement {
        self.part(file.id.clone(), "icon", &file.icon)
            .map(|e| {
                view()
                    .size(px(size))
                    .flex_shrink_0()
                    .child(e)
                    .into_element()
            })
            .unwrap_or_else(|| icon(files::file_icon(file, open), size).into_element())
    }

    /// The attributes every file's element has (agentui's `attributes`):
    /// picked, disabled, dimmed, its group said, a tab stop or not, its
    /// focus picking it, registered for a key's focus.
    fn file_element<E: Interactive + Styled + Accessible>(
        &self,
        el: E,
        file: &ViewerFile,
        tabbable: impl Fn() -> bool + 'static,
        all_disabled: impl Fn() -> bool + 'static,
        expanded: Option<bool>,
        default_test_id: &str,
    ) -> E {
        let _ = tabbable;
        let st = *self;
        let id = file.id.clone();
        let disabled = file.disabled;
        let own = st.file_props_of(file);
        let me = element_ref();
        {
            let id = id.clone();
            st.focused.with(|f| {
                f.insert(id, me);
            });
        }
        {
            let id = id.clone();
            cleanup(move || {
                st.focused.try_with(|f| {
                    if f.get(&id) == Some(&me) {
                        f.remove(&id);
                    }
                });
            });
        }
        let own_label = own.as_ref().and_then(|o| o.accessibility_label.clone());
        let el = match own_label {
            Some(l) => el.label(l),
            None => el,
        };
        let group = st.group_of.with(|g| g.get(&id).cloned());
        let desc = group.or_else(|| {
            own.as_ref()
                .and_then(|o| o.accessibility_description.clone())
        });
        let el = match desc {
            Some(g) => el.accessibility_description(g),
            None => el,
        };
        let own_style = own.as_ref().and_then(|o| o.style.clone());
        // `style_fn` is a `Func<dyn Fn>`: the suggested `*style_fn` is unsized and cannot be passed.
        #[allow(clippy::redundant_closure)]
        let el = match own_style {
            Some(style_fn) => el.style_with(move |s| (style_fn)(s)),
            None => el,
        };
        let test_id = own
            .as_ref()
            .and_then(|o| o.test_id.clone())
            .unwrap_or_else(|| SharedString::from(format!("{default_test_id}:{id}")));
        let own_focus = own.and_then(|o| o.on_focus);
        let focus_id = id.clone();
        let layout_id = id.clone();
        let hover_file = file.clone();
        let middle_file = file.clone();
        let entered_down = stored(false);
        let picked = {
            let id = id.clone();
            move || !disabled && st.p.selected.with(|s| s.as_ref() == Some(&id))
        };
        el.element_ref(&me)
            .test_id(&test_id)
            // A disabled one takes no focus, by a click either, unless all are.
            .focusable(move || !disabled || all_disabled())
            .disabled(disabled)
            .accessibility_state(move || AccessibilityState {
                selected: picked(),
                disabled,
                expanded,
                ..AccessibilityState::default()
            })
            .on_focus(move || {
                if let Some(f) = &own_focus {
                    (f)();
                }
                if !disabled
                    && st
                        .p
                        .selected
                        .with_untracked(|s| s.as_ref() != Some(&focus_id))
                    && let Some(f) = st.file(&focus_id)
                {
                    st.select(&f);
                }
            })
            .on_mouse_up(move |e: &MouseEvent| {
                if opens_on_release(&middle_file, e.button, entered_down.replace(false)) {
                    let full = st
                        .file(&middle_file.id)
                        .unwrap_or_else(|| middle_file.clone());
                    st.cx.emit(FilesViewerEvent::OpenNewTab(full));
                }
            })
            .on_mouse_enter(move |e: &MouseEvent| {
                entered_down.replace(e.pressed_button == Some(MouseButton::Middle));
                st.cx
                    .emit(FilesViewerEvent::Intent(Some(hover_file.clone())));
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                st.cx.emit(FilesViewerEvent::Intent(None));
            })
            .on_layout(move |_: &Bounds<Points>| {
                // Made after a key picked or opened into it: focused now it exists.
                if st.pending.get() {
                    let target =
                        st.p.selected
                            .with_untracked(|s| s.clone())
                            .or_else(|| untracked(|| st.first_enabled().map(|f| f.file.id)));
                    if target.as_ref() == Some(&layout_id) {
                        st.focus_pending(Some(layout_id.clone()));
                    }
                }
            })
    }

    /// A row's name, its status, changes and description after it.
    fn row_name(&self, file: &ViewerFile) -> AnyElement {
        let st = *self;
        let name = file.name.clone();
        let status = file.status.clone();
        let changes = (file.added.is_some() || file.removed.is_some())
            .then(|| (file.added.unwrap_or(0.0), file.removed.unwrap_or(0.0)));
        let description = file.description.clone();
        view()
            .flex_row()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_2()
            .child(
                view()
                    .test_id("files-viewer-name")
                    .min_w_0()
                    .flex_shrink(1.0)
                    .child(dynamic(move || highlighted(name.clone(), &st.query.get()))),
            )
            .child(
                status
                    .map(|s| dynamic(move || file_status(s.clone(), (st.labels.get().status)(&s)))),
            )
            .child(changes.map(|(a, r)| {
                text("")
                    .test_id("files-viewer-changes")
                    .flex_shrink_0()
                    .tabular_nums()
                    .style_with(|s| tiny_text(s).text_color(color::subtle_foreground()))
                    .child(
                        text(SharedString::from(format!("+{a}")))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(|s| s.text_color(color::muted_foreground())),
                    )
                    .child(text(SharedString::from(format!(" −{r}"))))
            }))
            .child(description.filter(|d| !d.is_empty()).map(|d| {
                // Gives way first: cut to nothing before the name is cut.
                text(d)
                    .test_id("files-viewer-description")
                    .number_of_lines(1)
                    .min_w_0()
                    .flex_shrink(1000.0)
                    .style_with(|s| small_text(s).text_color(color::muted_foreground()))
            }))
            .into_element()
    }

    /// A tile: its thumbnail (or icon) with its badge, its name under it.
    fn tile(&self, file: &ViewerFile, caption: bool) -> AnyElement {
        let st = *self;
        let id = file.id.clone();
        let picked = {
            let id = id.clone();
            move || st.p.selected.with(|s| s.as_ref() == Some(&id))
        };
        let disabled = file.disabled;
        let thumb = st
            .part(id.clone(), "thumbnail", &file.thumbnail)
            .unwrap_or_else(|| st.file_icon(file, false, 24.0));
        let badge = st.part(id.clone(), "badge", &file.badge);
        let name = file.name.clone();
        let cap = if caption {
            st.part(id.clone(), "caption", &file.caption)
        } else {
            None
        };
        view()
            .flex_col()
            .gap_1()
            .style_with(move |s| {
                let s = small_text(s);
                if disabled { s.opacity(0.5) } else { s }
            })
            .child(
                view()
                    .test_id("files-viewer-thumbnail")
                    .relative()
                    .w_full()
                    .aspect_ratio(1.0)
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .accessible(false)
                    .style_with(move |s| {
                        let s = s
                            .rounded(px(number::radius_lg()))
                            .bg(color::muted().opacity(0.5))
                            .text_color(color::muted_foreground())
                            .ring(px(1.0))
                            .ring_color(color::border());
                        if picked() && !disabled {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(color::foreground())
                        } else {
                            s
                        }
                    })
                    .group_focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
                    .child(thumb)
                    .child(badge.map(|b| {
                        view()
                            .absolute()
                            .left(px(4.0))
                            .bottom(px(4.0))
                            .flex_row()
                            .h_4()
                            .items_center()
                            .gap_0p5()
                            .px_1()
                            .style_with(|s| {
                                tiny_text(s)
                                    .rounded(px(number::radius_xs()))
                                    .bg(color::background().opacity(0.9))
                                    .text_color(color::foreground().opacity(0.8))
                            })
                            .child(b)
                    })),
            )
            .child(
                view()
                    .items_center()
                    .child(dynamic(move || highlighted(name.clone(), &st.query.get()))),
            )
            .child(cap.map(|c| {
                view()
                    .mt(px(-4.0))
                    .items_center()
                    .style_with(|s| tiny_text(s).text_color(color::muted_foreground()))
                    .child(c)
            }))
            .into_element()
    }

    /// The picked file large: the app's preview, or its thumbnail and name.
    fn preview(&self, file: &ViewerFile) -> AnyElement {
        let st = *self;
        let id = file.id.clone();
        let own = untracked(|| {
            let shows =
                st.p.previews
                    .with(|p| p.as_ref().is_none_or(|p| p.contains(&id)));
            st.p.render_preview.get().filter(|_| shows)
        });
        if let Some(r) = own {
            return r
                .render(
                    format!("{id}:preview"),
                    FilesPart {
                        id,
                        part: "preview".into(),
                    },
                )
                .flex_1()
                .min_h_0()
                .into_element();
        }
        let thumb = st
            .part(id.clone(), "thumbnail", &file.thumbnail)
            .unwrap_or_else(|| st.file_icon(file, false, 48.0));
        let cap = st.part(id.clone(), "caption", &file.caption);
        view()
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .gap_3()
            .p_6()
            .child(
                view()
                    .w_full()
                    .max_w(px(192.0))
                    .aspect_ratio(1.0)
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .accessible(false)
                    .style_with(|s| {
                        s.rounded(px(number::radius_lg()))
                            .bg(color::muted().opacity(0.5))
                            .text_color(color::muted_foreground())
                            .ring(px(1.0))
                            .ring_color(color::border())
                    })
                    .child(thumb),
            )
            .child(
                view()
                    .max_w(relative(1.0))
                    .items_center()
                    .gap_0p5()
                    .child(
                        text(file.name.clone())
                            .number_of_lines(1)
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(|s| {
                                s.text_size(px(number::text_sm()))
                                    .line_height(LineHeight::Points(px(number::leading_sm())))
                            }),
                    )
                    .child(cap.map(|c| {
                        view()
                            .style_with(|s| small_text(s).text_color(color::muted_foreground()))
                            .child(c)
                    })),
            )
            .into_element()
    }

    /// The empty view: loading, searching, no matches, an empty folder.
    fn empty(&self) -> AnyElement {
        let st = *self;
        let labels = move || st.labels.get();
        dynamic(move || {
            let none = st.files.with(|f| f.is_empty());
            if st.p.loading.get() && none {
                view()
                    .flex_row()
                    .h_8()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .style_with(|s| small_text(s).text_color(color::muted_foreground()))
                    .child(spinner().size(px(14.0)))
                    .child(text(move || labels().loading))
                    .into_element()
            } else {
                text(move || {
                    let l = labels();
                    if st.p.searching.get() {
                        l.searching
                    } else if !st.query.with(|q: &SharedString| q.is_empty())
                        || st.scope.with(Option::is_some)
                    {
                        l.no_matches
                    } else {
                        l.empty
                    }
                })
                .test_id("files-viewer-empty")
                .p_6()
                .text_center()
                .accessibility_live_region(|| LiveRegion::Polite)
                .style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                        .text_color(color::muted_foreground())
                })
                .into_element()
            }
        })
    }
}

/// A row's look (agentui's `rowClass`): 32 points, 44 under a finger;
/// picked, on the way, dimmed.
fn row_look(
    el: View,
    picked: impl Fn() -> bool + 'static,
    open: impl Fn() -> bool + 'static,
    muted: bool,
) -> View {
    let tall = coarse();
    el.flex_row()
        .items_center()
        .rounded(px(number::radius_md()))
        .pr_2()
        .outline_none()
        .map(|v| if tall { v.h_11() } else { v.h_8() })
        .cursor(Cursor::Default)
        .style_with(move |s| {
            let s = s
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())));
            let s = if muted {
                s.text_color(color::muted_foreground())
            } else {
                s
            };
            if picked() {
                s.bg(color::muted())
            } else if open() {
                s.bg(color::muted().opacity(0.6))
            } else {
                s
            }
        })
        .hover(move |s| s.bg(color::muted().opacity(0.5)))
        .focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
}

/// agentui's `FilesViewer`: a folder's files as a file manager has them.
#[component]
pub fn FilesViewer(props: FilesViewerProps, cx: Scope<FilesViewerEvent>) -> impl IntoElement {
    let updates = crate::func::LabelUpdates::new();
    let p = props;
    let labels = computed(move || {
        let mut labels = p.labels.get();
        if let Some(formats) = p.format_labels.get() {
            for (name, field) in [
                ("status", &mut labels.status),
                ("searchIn", &mut labels.search_in),
                ("backTo", &mut labels.back_to),
                ("forwardTo", &mut labels.forward_to),
                ("resizeColumn", &mut labels.resize_column),
            ] {
                if let Some(format) = formats.formatter(updates, name) {
                    let default = field.clone();
                    *field = Func(Rc::new(move |value: &str| {
                        format(value.into(), String::new(), default(value))
                    }));
                }
            }
            for (name, field) in [
                ("items", &mut labels.items),
                ("changed", &mut labels.changed),
                ("bytes", &mut labels.bytes),
                ("results", &mut labels.results),
            ] {
                if let Some(format) = formats.formatter(updates, name) {
                    let default = field.clone();
                    *field = Func(Rc::new(move |value: f64| {
                        format(value.to_string(), String::new(), default(value))
                    }));
                }
            }
            for (name, field) in [
                ("resultsOf", &mut labels.results_of),
                ("time", &mut labels.time),
            ] {
                if let Some(format) = formats.formatter(updates, name) {
                    let default = field.clone();
                    *field = Func(Rc::new(move |first: f64, second: f64| {
                        format(
                            first.to_string(),
                            second.to_string(),
                            default(first, second),
                        )
                    }));
                }
            }
        }
        labels
    });
    let files = computed(move || {
        // The app's list itself (its items not copied); groups' files joined.
        match p.files.with(|f| f.as_ref().map(|l| l.0.clone())) {
            Some(f) => f,
            None => Rc::new(
                p.groups
                    .with(|g| g.iter().flatten().flat_map(|g| g.files.clone()).collect()),
            ),
        }
    });
    let own_view = signal(untracked(|| p.default_view.get()));
    let view_now = computed(move || p.view.get().unwrap_or_else(|| own_view.get()));
    let own_expanded = signal(untracked(|| {
        p.default_expanded.get().into_iter().collect::<HashSet<_>>()
    }));
    let expanded = computed(move || {
        Rc::new(match p.expanded.get() {
            Some(e) => e.into_iter().collect(),
            None => own_expanded.get(),
        })
    });
    let own_sort = signal(untracked(|| p.default_sort.get()));
    let sort = computed(move || {
        if p.sort_controlled.get() {
            p.sort.get()
        } else {
            own_sort.get()
        }
    });
    let filter_open = signal(false);
    let own_query = signal(SharedString::default());
    let query = computed(move || p.query.get().unwrap_or_else(|| own_query.get()));
    // The app's query emptied by the app: the field closes.
    let last_query = stored(untracked(|| p.query.get()));
    effect(move || {
        let now = p.query.get();
        if last_query.replace(now.clone()) != now
            && now.as_deref() == Some("")
            && !own_query.with_untracked(|q: &SharedString| q.is_empty())
        {
            filter_open.set(false);
            own_query.set(SharedString::default());
        }
    });
    let filter_shown = move || filter_open.get() || !query.with(|q: &SharedString| q.is_empty());
    let matching = computed(move || {
        if p.filtering.get() == FilesFiltering::Manual {
            SharedString::default()
        } else {
            query.get()
        }
    });
    let results = computed(move || {
        p.filtering.get() == FilesFiltering::Manual && !query.with(|q: &SharedString| q.is_empty())
    });
    let start_time = now_ms();
    let at = computed(move || p.now.get().unwrap_or(start_time));
    let has_modified = computed(move || files.with(|f| any_file(f, &|f| f.modified.is_some())));
    let has_size =
        computed(move || files.with(|f| any_file(f, &|f| !f.directory && f.size.is_some())));
    let groups_shown = move || p.files.with(Option::is_none);
    let group_of = computed(move || {
        Rc::new(if groups_shown() {
            p.groups.with(|g| {
                g.iter()
                    .flatten()
                    .flat_map(|g| g.files.iter().map(move |f| (f.id.clone(), g.label.clone())))
                    .collect()
            })
        } else {
            HashMap::new()
        })
    });
    let scope = computed(move || {
        let prefix = if query.with(|q: &SharedString| q.is_empty()) {
            p.level_filter
                .with(|l| l.as_ref().map(|l| l.prefix.clone()).unwrap_or_default())
        } else {
            SharedString::default()
        };
        if prefix.is_empty() {
            return None;
        }
        p.level_filter.with(|l| {
            l.as_ref().map(|l| LevelFilter {
                folder: l.folder.clone(),
                prefix,
            })
        })
    });
    let cache = stored(SortCache::default());
    effect(move || {
        files.with(|_| ());
        cache.with(|c| c.clear());
    });
    let rows = computed(move || {
        let view = view_now.get();
        let tree = p.tree.get();
        let results = results.get();
        let sort = sort.get();
        let matching = matching.get();
        let scope = scope.get();
        files.with(|f| {
            cache.with(|cache| {
                let m = Matcher::new(
                    if tree || view != FilesView::List {
                        &matching
                    } else {
                        ""
                    },
                    scope.as_ref(),
                );
                // A flat list filters by name alone.
                let flat_m = Matcher::new(&matching, scope.as_ref());
                let flat = !tree && view == FilesView::List;
                let level = Level {
                    cache,
                    sort,
                    matcher: if flat { &flat_m } else { &m },
                    flat,
                };
                let groups = p.groups.get();
                let groups = if groups_shown() {
                    groups.as_deref()
                } else {
                    None
                };
                if view == FilesView::List && tree && !results {
                    expanded.with(|e| Rc::new(files::rows_of(f, groups, e, &level)))
                } else {
                    Rc::new(
                        files::rows_of(f, groups, &HashSet::new(), &level)
                            .into_iter()
                            .filter(|r| match r {
                                Row::Heading { .. } => true,
                                Row::File(r) => r.depth == 0,
                                Row::Loading { .. } => false,
                            })
                            .collect(),
                    )
                }
            })
        })
    });
    let keys = computed(move || Rc::new(rows.with(|r| r.iter().map(Row::key).collect::<Vec<_>>())));
    let by_key = computed(move || {
        Rc::new(keys.with(|k| k.iter().cloned().enumerate().map(|(i, k)| (k, i)).collect()))
    });
    let entries = computed(move || {
        Rc::new(rows.with(|r| {
            r.iter()
                .enumerate()
                .filter(|(_, r)| matches!(r, Row::File(_)))
                .map(|(i, _)| i)
                .collect()
        }))
    });
    let st = St {
        p: P {
            selected: p.selected,
            tree: p.tree,
            folder_action: p.folder_action,
            open_on: p.open_on,
            render_part: p.render_part,
            file_props: p.file_props,
            file_attrs: p.file_attrs,
            render_preview: p.render_preview,
            previews: p.previews,
            loading: p.loading,
            searching: p.searching,
            header: p.header,
            name: p.name,
            column_widths: p.column_widths,
        },
        cx,
        labels,
        files,
        index: stored(None),
        view: view_now,
        query,
        matching,
        results,
        scope,
        sort,
        expanded,
        rows,
        keys,
        by_key,
        entries,
        cache,
        pending: stored(false),
        focused: stored(HashMap::new()),
        group_of,
        has_modified,
        has_size,
        at,
        own_expanded,
        own_widths: signal(untracked(|| p.default_column_widths.get())),
        own_sort,
    };

    // Results need a picked row before the first keyboard action.
    effect(move || {
        if !results.get() || p.searching.get() {
            return;
        }
        let entries = st.entry_rows();
        let selected = p.selected.get();
        let enabled = |r: &&FileRow| !r.file.disabled;
        if entries.iter().any(|r| enabled(&r))
            && !entries
                .iter()
                .filter(enabled)
                .any(|r| Some(&r.file.id) == selected.as_ref())
            && let Some(first) = entries.iter().find(enabled)
        {
            untracked(|| st.select(&first.file));
        }
    });

    let set_view = move |next: FilesView| {
        own_view.set(next);
        cx.emit(FilesViewerEvent::ViewChange(next));
    };
    let set_sort = move |next: Option<FilesSort>| {
        own_sort.set(next);
        cx.emit(FilesViewerEvent::SortChange(next));
    };
    let sort_by = move |by: SortBy| {
        let now = untracked(|| sort.get());
        set_sort(Some(FilesSort {
            by,
            descending: now.is_some_and(|s| s.by == by && !s.descending),
        }));
    };
    let set_query = move |next: SharedString| {
        own_query.set(next.clone());
        cx.emit(FilesViewerEvent::QueryChange(next));
    };
    let close_filter = move |refocus: bool| {
        filter_open.set(false);
        if !untracked(|| query.with(|q: &SharedString| q.is_empty())) {
            set_query(SharedString::default());
        }
        if refocus {
            st.pending.replace(true);
            // Focus goes back to the picked one once the field is gone.
            request_animation_frame(move |_| st.focus_pending(None));
        }
    };

    // The facts.
    let facts = move || {
        let l = labels.get();
        let mut out: Vec<SharedString> = Vec::new();
        let details = p.details.get();
        if let Some(scope) = scope.get() {
            let (shown, total) = files.with(|f| {
                let folder: &[ViewerFile] = match &scope.folder {
                    None => f,
                    Some(id) => st
                        .place(id)
                        .and_then(|place| files::at(f, &place.path))
                        .and_then(|d| d.children.as_deref())
                        .unwrap_or(&[]),
                };
                let m = Matcher::new("", Some(&scope));
                let shown = cache.with(|cache| {
                    Level {
                        cache,
                        sort: None,
                        matcher: &m,
                        flat: false,
                    }
                    .of(folder, scope.folder.as_deref())
                    .len()
                });
                (shown, folder.len())
            });
            out.push((l.results_of)(shown as f64, total as f64));
        } else if p.searching.get() {
            out.push(l.searching.clone());
        } else if results.get() {
            let total = files.with(|f| files::count_of(f.iter(), true).items);
            out.push((l.results_of)(
                entries.with(|e| e.len()) as f64,
                total as f64,
            ));
        } else {
            let view = view_now.get();
            if view == FilesView::List || view == FilesView::Columns {
                let count = files.with(|f| match p.count.get() {
                    FilesCount::All => files::count_of(f.iter(), true),
                    FilesCount::Level => {
                        let m = Matcher::new(&matching.get(), None);
                        files::count_of(f.iter().filter(|x| m.shown(x, None)), false)
                    }
                    FilesCount::Folder => {
                        let folder = p.count_folder.get();
                        let level: &[ViewerFile] = match &folder {
                            None => f,
                            Some(id) => st
                                .place(id)
                                .and_then(|place| files::at(f, &place.path))
                                .and_then(|d| d.children.as_deref())
                                .unwrap_or(&[]),
                        };
                        let m = Matcher::new(&matching.get(), None);
                        cache.with(|cache| {
                            files::count_of(
                                Level {
                                    cache,
                                    sort: sort.get(),
                                    matcher: &m,
                                    flat: false,
                                }
                                .of(level, folder.as_deref()),
                                false,
                            )
                        })
                    }
                });
                out.push((l.items)(count.items as f64));
                if count.changed > 0 {
                    out.push((l.changed)(count.changed as f64));
                }
            } else {
                let shown = if view == FilesView::Gallery {
                    strip(st)
                } else {
                    st.entry_rows().into_iter().map(|r| r.file).collect()
                };
                let bytes: f64 = shown.iter().map(|f| f.size.unwrap_or(0.0)).sum();
                out.push((l.items)(shown.len() as f64));
                if bytes > 0.0 {
                    out.push((l.bytes)(bytes));
                }
            }
        }
        out.extend(details);
        out
    };

    // The filter, in the toolbar in the path's place.
    let field_focused = signal(false);
    effect(move || {
        if !field_focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            };
            on_key_with("escape", keys, move |_| close_filter(true));
            let step = move |by: isize| {
                let rows = st.entry_rows();
                if rows.is_empty() {
                    return;
                }
                let sel = st.p.selected.get_untracked();
                let at = rows
                    .iter()
                    .position(|r| !r.file.disabled && Some(&r.file.id) == sel.as_ref())
                    .map_or(-1, |a| a as isize);
                let next = (at + by).clamp(0, rows.len() as isize - 1) as usize;
                st.select(&rows[next].file);
            };
            on_key_with("down", keys, move |_| {
                if results.get_untracked() {
                    step(1);
                } else {
                    st.pick(st.first_enabled().map(|r| r.file));
                }
            });
            on_key_with("up", keys, move |_| {
                if results.get_untracked() {
                    step(-1);
                }
            });
            on_key_with("enter", keys, move |_| {
                if !results.get_untracked() {
                    return;
                }
                let sel = st.p.selected.get_untracked();
                if let Some(r) = st
                    .entry_rows()
                    .into_iter()
                    .find(|r| !r.file.disabled && Some(&r.file.id) == sel.as_ref())
                {
                    st.activate(&r.file);
                }
            });
        });
    });
    let filter_ref = component_ref::<ViewerFilter>();
    let focus_filter = stored(false);
    let filter_field = move || {
        viewer_filter()
            .component_ref(&filter_ref)
            .test_id("files-filter")
            .label(move || labels.get().filter)
            .clear_label(move || p.frame_labels.get().clear_filter)
            .value(move || query.get())
            .icon(dynamic(move || {
                if p.searching.get() {
                    spinner().into_element()
                } else {
                    icon(IconName::Search01, 16.0).into_element()
                }
            }))
            .status(dynamic(move || {
                if results.get() && !p.searching.get() {
                    text(move || (labels.get().results)(entries.with(|e| e.len()) as f64))
                        .into_element()
                } else {
                    view().hidden().into_element()
                }
            }))
            .on_value_change(move |next: &SharedString| {
                if next.is_empty() {
                    close_filter(false);
                } else {
                    set_query(next.clone());
                }
            })
            .on_focus(move || field_focused.set(true))
            .on_blur(move || field_focused.set(false))
            .on_layout(move |_: &Bounds<Points>| {
                if focus_filter.replace(false)
                    && let Some(api) = filter_ref.api::<TextInputMethods>()
                {
                    api.focus();
                }
            })
            .mr_1()
            .min_w_0()
            .flex_1()
    };

    let tools = Node::new(move || {
        [
            when(
                move || p.filter.get() && !filter_shown(),
                move || {
                    viewer_tool()
                        .label(move || labels.get().filter)
                        .on_press(move || {
                            focus_filter.replace(true);
                            filter_open.set(true);
                        })
                        .child(icon(IconName::Search01, 16.0))
                },
            )
            .into_element(),
            dynamic(move || {
                let views = p.views.get();
                if views.len() < 2 {
                    return view().hidden().into_element();
                }
                view()
                    .flex_row()
                    .items_center()
                    .gap_0p5()
                    .children(views.into_iter().map(|each| {
                        viewer_tool()
                            .label(move || {
                                let l = labels.get();
                                match each {
                                    FilesView::List => l.list,
                                    FilesView::Grid => l.grid,
                                    FilesView::Columns => l.columns,
                                    FilesView::Gallery => l.gallery,
                                }
                            })
                            .pressed(move || Some(view_now.get() == each))
                            .on_press(move || set_view(each))
                            .child(icon(each.icon(), 16.0))
                            .into_element()
                    }))
                    .into_element()
            }),
        ]
    });
    let menu = Node::new(move || {
        [
            dropdown_menu_group()
                .child(dropdown_menu_label().child(text(move || labels.get().sort_by)))
                .child(
                    dropdown_menu_radio_group()
                        .value(move || {
                            Some(SharedString::from(match sort.get().map(|s| s.by) {
                                Some(SortBy::Name) => "name",
                                Some(SortBy::Modified) => "modified",
                                Some(SortBy::Size) => "size",
                                None => "none",
                            }))
                        })
                        .on_value_change(move |by: &SharedString| {
                            set_sort(match by.as_str() {
                                "name" => Some(FilesSort {
                                    by: SortBy::Name,
                                    descending: false,
                                }),
                                "modified" => Some(FilesSort {
                                    by: SortBy::Modified,
                                    descending: false,
                                }),
                                "size" => Some(FilesSort {
                                    by: SortBy::Size,
                                    descending: false,
                                }),
                                _ => None,
                            })
                        })
                        .child(
                            dropdown_menu_radio_item()
                                .value("name")
                                .child(text(move || labels.get().name)),
                        )
                        .child(
                            dropdown_menu_radio_item()
                                .value("modified")
                                .child(text(move || labels.get().modified)),
                        )
                        .child(
                            dropdown_menu_radio_item()
                                .value("size")
                                .child(text(move || labels.get().size)),
                        )
                        .child(
                            dropdown_menu_radio_item()
                                .value("none")
                                .child(text(move || labels.get().unsorted)),
                        ),
                )
                .into_element(),
            when(
                move || p.menu.with(Option::is_some),
                move || {
                    [
                        dropdown_menu_separator().into_element(),
                        p.menu.place(|e| e).into_element(),
                    ]
                },
            )
            .into_element(),
        ]
    });
    let controls = Node::new(move || {
        [dynamic(move || {
            if results.get() && !p.searching.get() {
                view()
                    .flex_row()
                    .flex_1()
                    .items_center()
                    .child(
                        text(move || (labels.get().search_in)(&p.name.get()))
                            .pl_2()
                            .style_with(|s| s.text_color(color::muted_foreground())),
                    )
                    .child(p.controls.place(|e| e))
                    .child(view().flex_1())
                    .child(
                        text(move || labels.get().search_hints)
                            .style_with(|s| s.text_color(color::subtle_foreground())),
                    )
                    .into_element()
            } else {
                p.controls.place(|e| e).into_element()
            }
        })]
    });
    let start = Node::new(move || {
        [dynamic(move || {
            if filter_shown() {
                filter_field().into_element()
            } else {
                p.start.place(|e| e).into_element()
            }
        })]
    });
    let has_start = move || filter_shown() || p.start.with(Option::is_some);
    let folder_icon = Node::new(move || [icon(IconName::Folder01, 16.0).into_element()]);

    // Escape from the results, too, leaves the filter.
    let root = element_ref();
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() || !filter_shown() || field_focused.get() {
            return;
        }
        untracked(|| {
            on_key_with(
                "escape",
                KeyOptions {
                    for_focus: true,
                    ..KeyOptions::default()
                },
                move |_| close_filter(true),
            );
        });
    });

    let body = view()
        .element_ref(&root)
        .flex_col()
        .flex_1()
        .min_h_0()
        .accessibility_state(move || AccessibilityState {
            busy: p.searching.get() || p.loading.get(),
            ..AccessibilityState::default()
        })
        .child(dynamic(move || match view_now.get() {
            FilesView::List => list_view(st).into_element(),
            FilesView::Grid => grid_view(st),
            FilesView::Columns => columns_view(st),
            FilesView::Gallery => gallery_view(st),
        }));

    viewer_frame()
        .flex_1()
        .name(move || p.name.get())
        .path(p.path)
        .has_back(p.has_back)
        .has_forward(p.has_forward)
        .has_add_to_chat(p.has_add_to_chat)
        .labels(p.frame_labels)
        .icon(p.icon.place(|e| e))
        .on_back(move || cx.emit(FilesViewerEvent::Back))
        .on_forward(move || cx.emit(FilesViewerEvent::Forward))
        .on_add_to_chat(move || cx.emit(FilesViewerEvent::AddToChat))
        .on_select_segment(move |i: &f64| cx.emit(FilesViewerEvent::SelectSegment(*i)))
        .facts(facts)
        .slot_nodes(move || {
            Nodes::of([
                ("tools", Some(tools.clone())),
                ("menu", Some(menu.clone())),
                ("controls", Some(controls.clone())),
                ("start", has_start().then(|| start.clone())),
                (
                    "icon",
                    p.icon.with(Option::is_none).then(|| folder_icon.clone()),
                ),
            ])
        })
        .app_class(p.class)
        // No fill of its own: it takes the surface it sits on.
        .style_with(|s| s.bg(AdaptiveColor::TRANSPARENT))
        .child(body)
}

fn any_file(files: &[ViewerFile], test: &dyn Fn(&ViewerFile) -> bool) -> bool {
    files
        .iter()
        .any(|f| test(f) || f.children.as_deref().is_some_and(|c| any_file(c, test)))
}

/// The gallery's strip: the picked one's folder's files, or the top's.
fn strip(st: St) -> Vec<ViewerFile> {
    let folder = st
        .selected()
        .and_then(|s| st.parent_of(&s))
        .and_then(|parent| st.file(&parent));
    match folder {
        Some(folder) => {
            let children = folder.children.clone().unwrap_or_default();
            let (matching, scope) = (st.matching.get(), st.scope.get());
            let m = Matcher::new(&matching, scope.as_ref());
            st.cache.with(|cache| {
                Level {
                    cache,
                    sort: st.sort.get(),
                    matcher: &m,
                    flat: false,
                }
                .of(&children, Some(&folder.id))
                .into_iter()
                .cloned()
                .collect()
            })
        }
        None => st.entry_rows().into_iter().map(|r| r.file).collect(),
    }
}

/// The list: a tree of rows (nsh's virtualized list), its header.
fn list_view(st: St) -> View {
    let p = st.p;
    let labels = move || st.labels.get();
    let list = element_ref();
    // The picked one in view: in the middle as the view switches to it,
    // else only as far as it takes (agentui's `align: "auto"`), clear of
    // the list's padding both ways (its `scrollPaddingEnd`). Rows are 32
    // points (44 under a finger) after 4 of padding.
    let switched = stored(true);
    let offset = stored(0.0f32);
    let height = stored(0.0f32);
    let pending_scroll = stored(None::<u32>);
    let row_h = if coarse() { 44.0f32 } else { 32.0 };
    effect(move || {
        let Some(sel) = p.selected.get() else { return };
        let at = st.by_key.with(|b| b.get(&sel).copied());
        if let Some(at) = at {
            let middle = switched.replace(false);
            if middle || height.get() <= 0.0 {
                if height.get() > 0.0 && list.node().is_some() {
                    pending_scroll.replace(None);
                    list.scroll_to_index(at as u32, Percentage(0.5), px(0.0), false);
                } else {
                    pending_scroll.replace(Some(at as u32));
                }
                return;
            }
            let top = 4.0 + at as f32 * row_h;
            let (now, h) = (offset.get(), height.get());
            let to = if top - now < 8.0 {
                Some((top - 8.0).max(0.0))
            } else if top + row_h - now > h - 8.0 {
                Some(top + row_h - h + 8.0)
            } else {
                None
            };
            if let Some(to) = to {
                offset.replace(to);
                list.scroll_to_offset(px(to), false);
            }
        }
    });
    let columns = move || (st.has_modified.get(), st.has_size.get());
    let header = move |by: SortBy, label: fn(&FilesViewerLabels) -> SharedString, end: bool| {
        // Pressed while it sorts (agentui's `aria-pressed`).
        crate::press::press_button()
            .pressed(move || Some(st.sort.get().is_some_and(|s| s.by == by)))
            .test_id("files-viewer-sort")
            .accessibility_label(move || {
                let l = labels();
                Some(format!("{} {}", l.sort_by, label(&l)).into())
            })
            .flex_row()
            .h_full()
            .items_center()
            .gap_1()
            .rounded(px(number::radius_sm()))
            .outline_none()
            // As wide as its name (agentui's inline-flex button), at the
            // end of its column over the values.
            .map(|b| if end { b.justify_end() } else { b })
            .hover(|s| s.text_color(color::foreground()))
            .focus_visible(|s| s.ring(px(3.0)).ring_color(color::ring().opacity(0.5)))
            .on_press(move || {
                let now = st.sort.get_untracked();
                let next = FilesSort {
                    by,
                    descending: now.is_some_and(|s| s.by == by && !s.descending),
                };
                st.own_sort.set(Some(next));
                st.cx.emit(FilesViewerEvent::SortChange(Some(next)));
            })
            .child(text(move || label(&labels())))
            .child(dynamic(move || match st.sort.get() {
                Some(s) if s.by == by => icon(
                    if s.descending {
                        IconName::ArrowDown02
                    } else {
                        IconName::ArrowUp02
                    },
                    12.0,
                )
                .into_element(),
                _ => view().hidden().into_element(),
            }))
    };
    let header_row = view()
        .test_id("files-header")
        .flex_row()
        .h_8()
        .flex_shrink_0()
        .items_center()
        .px_3()
        .border_b(px(1.0))
        .font_weight(FontWeight::MEDIUM)
        .style_with(move |s| {
            let s = tiny_text(s)
                .border_color(color::border())
                .text_color(color::muted_foreground());
            if st.results.get() || !p.header.get() {
                s.hidden()
            } else {
                s
            }
        })
        .child(view().flex_row().flex_1().min_w_0().h_full().child(header(
            SortBy::Name,
            |l| l.name.clone(),
            false,
        )))
        .child(when(
            move || columns().0,
            move || {
                view()
                    .flex_row()
                    .w(px(84.0))
                    .h_full()
                    .justify_end()
                    .child(header(SortBy::Modified, |l| l.modified.clone(), true))
            },
        ))
        .child(when(
            move || columns().1,
            move || {
                view()
                    .flex_row()
                    .w(px(60.0))
                    .h_full()
                    .justify_end()
                    .child(header(SortBy::Size, |l| l.size.clone(), true))
            },
        ));

    // Keys while the focus is in the list.
    let within = signal(false);
    list.on_focus_in(move || within.set(true));
    list.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            for key in [
                "down",
                "up",
                "home",
                "end",
                "right",
                "left",
                "enter",
                "backspace",
            ] {
                on_key_with(key, keys, move |_| list_key(st, key));
            }
        });
    });

    let count = computed(move || st.keys.with(|k| k.len()));
    let rows = virtual_list(count, move |at: Position| {
        // A cell made again only when its own row changes (its key, or the
        // row: opened, its depth), not with every pick.
        let row = computed(move || {
            let key = st.keys.with(|k| k.get(at.index()).cloned())?;
            st.row(&key)
        });
        dynamic(move || match row.get() {
            Some(row) => untracked(|| list_row(st, row)),
            None => view().into_element(),
        })
    })
    .keys(move || (*st.keys.get()).clone())
    .estimated_item_size(px(row_h))
    .element_ref(&list)
    .on_scroll(move |e: &ScrollEvent| {
        offset.replace(e.offset.y.0);
        height.replace(e.size.height.0);
    })
    .on_layout(move |b: &Bounds<Points>| {
        height.replace(b.size.height.0);
        if b.size.height.0 > 0.0
            && let Some(at) = pending_scroll.replace(None)
        {
            list.scroll_to_index(at, Percentage(0.5), px(0.0), false);
        }
    })
    .role(move || {
        if p.tree.get() {
            AccessibilityRole::Tree
        } else {
            AccessibilityRole::Listbox
        }
    })
    .label(move || p.name.get())
    .flex_1()
    .min_h_0()
    // agentui's `p-1`: around the rows, scrolled with them.
    .content_padding(px(4.0));

    view()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(header_row)
        .child(dynamic(move || {
            if st.entries.with(|e| e.is_empty()) {
                st.empty()
            } else {
                view().into_element()
            }
        }))
        .child(
            view()
                .flex_1()
                .min_h_0()
                .style_with(move |s| {
                    if st.entries.with(|e| e.is_empty()) {
                        s.hidden()
                    } else {
                        s
                    }
                })
                .child(rows),
        )
}

/// A list's keys (agentui's `onTreeKeyDown`).
fn list_key(st: St, key: &str) {
    let key = logical_key(key);
    let tree = st.p.tree.get_untracked();
    if !tree && (key == "left" || key == "backspace") {
        st.pending.replace(true);
        st.cx.emit(FilesViewerEvent::Up);
        return;
    }
    let entries = st.entry_rows();
    let sel = st.p.selected.get_untracked();
    let index = entries
        .iter()
        .position(|r| !r.file.disabled && Some(&r.file.id) == sel.as_ref());
    let current = index.map(|i| entries[i].clone());
    let enabled = |r: &&FileRow| !r.file.disabled;
    match key {
        "down" => st.pick(
            entries
                .iter()
                .skip(index.map_or(0, |i| i + 1))
                .find(enabled)
                .map(|r| r.file.clone()),
        ),
        "up" => st.pick(
            entries[..index.unwrap_or(0)]
                .iter()
                .rev()
                .find(enabled)
                .map(|r| r.file.clone()),
        ),
        "home" => st.pick(entries.iter().find(enabled).map(|r| r.file.clone())),
        "end" => st.pick(entries.iter().rev().find(enabled).map(|r| r.file.clone())),
        "right" => {
            let Some(c) = current else { return };
            if !c.file.directory || c.file.disabled || (tree && st.results.get_untracked()) {
                return;
            }
            if !tree {
                st.pending.replace(true);
                st.open(&c.file);
                return;
            }
            if !st.expanded_has(&c.file.id) {
                st.toggle(&c.file, Some(true));
            } else if let Some(next) = index.and_then(|i| entries.get(i + 1))
                && next.parent.as_ref() == Some(&c.file.id)
            {
                st.pick(Some(next.file.clone()));
            }
        }
        "left" => {
            let Some(c) = current else { return };
            if c.file.directory && st.expanded_has(&c.file.id) {
                st.toggle(&c.file, Some(false));
            } else {
                st.pick(
                    entries
                        .iter()
                        .find(|r| Some(&r.file.id) == c.parent.as_ref())
                        .map(|r| r.file.clone()),
                );
            }
        }
        "enter" => {
            let Some(c) = current else { return };
            if c.file.disabled {
                return;
            }
            if !tree && c.file.directory {
                st.pending.replace(true);
            }
            st.activate(&c.file);
        }
        _ => {}
    }
}

/// A list's row: a heading, a folder's files coming, or a file.
fn list_row(st: St, row: Row) -> AnyElement {
    let p = st.p;
    let labels = move || st.labels.get();
    let indent = |depth: usize| px(8.0 + depth as f32 * 18.0);
    match row {
        Row::Heading { heading, .. } => group_heading(heading),
        Row::Loading { depth, empty, .. } => view()
            .flex_row()
            .h_8()
            .items_center()
            .gap_2()
            .pl(indent(depth))
            .role(AccessibilityRole::TreeItem)
            .disabled(true)
            .accessibility_level((depth + 1) as u32)
            .accessibility_state(|| AccessibilityState {
                disabled: true,
                ..AccessibilityState::default()
            })
            .label(move || {
                if empty {
                    labels().no_matches
                } else {
                    labels().loading
                }
            })
            .style_with(|s| small_text(s).text_color(color::muted_foreground()))
            .child((!empty).then(|| spinner().size(px(14.0))))
            .child(
                text(move || {
                    if empty {
                        labels().no_matches
                    } else {
                        labels().loading
                    }
                })
                .accessible(false),
            )
            .into_element(),
        Row::File(row) => {
            let FileRow {
                file, depth, open, ..
            } = row;
            let tree = untracked(|| p.tree.get());
            let results = untracked(|| st.results.get());
            let id = file.id.clone();
            let picked = {
                let id = id.clone();
                let disabled = file.disabled;
                move || !disabled && p.selected.with(|s| s.as_ref() == Some(&id))
            };
            let tabbable = {
                let id = id.clone();
                let picked = picked.clone();
                move || {
                    picked()
                        || (st.p.selected.with(|s| {
                            s.as_ref().is_none_or(|s| {
                                st.entry_rows()
                                    .iter()
                                    .all(|r| r.file.disabled || &r.file.id != s)
                            })
                        }) && st
                            .first_enabled()
                            .or_else(|| st.entry_rows().into_iter().next())
                            .is_some_and(|r| r.file.id == id))
                }
            };
            let all_disabled = move || st.entry_rows().iter().all(|r| r.file.disabled);
            let el = row_look(
                view(),
                picked.clone(),
                || false,
                file.dimmed || file.disabled,
            )
            .pl(indent(depth))
            .role(if tree {
                AccessibilityRole::TreeItem
            } else {
                AccessibilityRole::Option
            })
            .label(file.name.clone())
            .map(|v| {
                if tree {
                    v.accessibility_level((depth + 1) as u32)
                } else {
                    v
                }
            });
            let expanded = (file.directory && tree && !results).then_some(open);
            let el = st.file_element(el, &file, tabbable, all_disabled, expanded, "file-row");
            let pressed = file.clone();
            let chevron_file = file.clone();
            let el = el.on_press(move |e: &PressEvent| st.press(&pressed, e, |f| st.activate(f)));
            let (has_modified, has_size) = untracked(|| (st.has_modified.get(), st.has_size.get()));
            let modified = file.modified;
            let size = (!file.directory).then_some(file.size).flatten();
            el.child(
                view()
                    .flex_row()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .child(tree.then(|| {
                        view()
                            .w_3()
                            .flex_shrink_0()
                            .items_center()
                            .accessible(false)
                            .style_with(move |s| {
                                let s = s.text_color(color::muted_foreground());
                                if results { s.hidden() } else { s }
                            })
                            .on_press(move || {
                                if !chevron_file.directory || chevron_file.disabled {
                                    return;
                                }
                                st.select(&chevron_file);
                                st.toggle(&chevron_file, None);
                            })
                            .child(file.directory.then(|| {
                                icon(IconName::ArrowRight01, 12.0).style_with(move |s| {
                                    if open {
                                        s.rotate(deg(90.0))
                                    } else if nsh_core::element::layout_rtl() {
                                        s.rotate(deg(180.0))
                                    } else {
                                        s
                                    }
                                })
                            }))
                    }))
                    .child(
                        view()
                            .flex_shrink_0()
                            .accessible(false)
                            .style_with(|s| s.text_color(color::muted_foreground()))
                            .child(st.file_icon(&file, open, 16.0)),
                    )
                    .child(st.row_name(&file))
                    .child((!tree && file.directory).then(|| {
                        view()
                            .style_with(|s| s.ml(Length::Auto))
                            .style_with(|s| s.text_color(color::muted_foreground()))
                            .child(directional_icon(IconName::ArrowRight01, 12.0))
                    })),
            )
            .child(results.then(|| {
                let picked = picked.clone();
                view()
                    .flex_row()
                    .style_with(|s| s.ml(Length::Auto))
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .pl_2()
                    .style_with(move |s| {
                        let s = tiny_text(s).text_color(color::muted_foreground());
                        if picked() { s } else { s.hidden() }
                    })
                    .child(kbd().child(text("↵")))
                    .child(text(move || labels().open))
            }))
            .child((!results && has_modified).then(|| {
                text(move || match modified {
                    Some(m) => (labels().time)(m, st.at.get()),
                    None => "—".into(),
                })
                .w(px(84.0))
                .text_right()
                .tabular_nums()
                .style_with(|s| small_text(s).text_color(color::muted_foreground()))
            }))
            .child((!results && has_size).then(|| {
                text(move || match size {
                    Some(s) => (labels().bytes)(s),
                    None => "—".into(),
                })
                .test_id(&format!("files-size:{id}"))
                .w(px(60.0))
                .text_right()
                .tabular_nums()
                .style_with(|s| small_text(s).text_color(color::muted_foreground()))
            }))
            .into_element()
        }
    }
}

/// The grid: thumbnails in columns (the crate's VirtualGrid).
fn grid_view(st: St) -> AnyElement {
    let p = st.p;
    if st.entries.with(|e| e.is_empty()) {
        return st.empty();
    }
    let keys = move || (*st.keys.get()).clone();
    let full = move || {
        st.rows.with(|r| {
            r.iter()
                .map(|r| matches!(r, Row::Heading { .. }))
                .collect::<Vec<bool>>()
        })
    };
    let skip = move || {
        st.rows.with(|r| {
            r.iter()
                .map(|r| r.file().is_some_and(|f| f.file.disabled))
                .collect::<Vec<bool>>()
        })
    };
    let estimates = move || {
        st.rows.with(|r| {
            r.iter()
                .map(|r| match r {
                    Row::Heading { .. } => VirtualGridEstimate {
                        per_width: 0.0,
                        plus: 32.0,
                    },
                    _ => VirtualGridEstimate {
                        per_width: 1.0,
                        plus: 44.0,
                    },
                })
                .collect::<Vec<_>>()
        })
    };
    // Enter opens the picked one while a tile has the focus.
    let within = signal(false);
    let grid = element_ref();
    grid.on_focus_in(move || within.set(true));
    grid.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() {
            return;
        }
        untracked(|| {
            on_key_with(
                "enter",
                KeyOptions {
                    for_focus: true,
                    ..KeyOptions::default()
                },
                move |_| {
                    let sel = st.p.selected.get_untracked();
                    if let Some(f) = sel.and_then(|s| st.file(&s)).filter(|f| !f.disabled) {
                        st.open(&f);
                    }
                },
            );
        });
    });
    view()
        .element_ref(&grid)
        .flex_1()
        .min_h_0()
        .child(
            virtual_grid()
                .keys(keys)
                .full_width(full)
                .skip(skip)
                .estimates(estimates)
                .initial_key(untracked(|| p.selected.get()))
                .min_item_width(104.0)
                .gap(12.0)
                .padding(16.0)
                .label(move || Some(p.name.get()))
                .role(Some(AccessibilityRole::Listbox))
                // The grid moves the focus from cell to cell: the cell's
                // file is picked (agentui's tile's own focus).
                .on_focus_key(move |key: &SharedString| {
                    if let Some(f) = st.file(key).filter(|f| !f.disabled)
                        && st.p.selected.get_untracked().as_ref() != Some(&f.id)
                    {
                        st.select(&f);
                    }
                })
                .flex_1()
                .min_h_0()
                .render_item(move |cell: &VirtualGridCell| {
                    let key = cell.key.clone();
                    untracked(|| grid_tile(st, key))
                }),
        )
        .into_element()
}

fn grid_tile(st: St, key: SharedString) -> AnyElement {
    match st.row(&key) {
        Some(Row::Heading { heading, .. }) => group_heading(heading),
        Some(Row::File(row)) => tile_element(st, &row.file, true, false).into_element(),
        _ => view().into_element(),
    }
}

/// A tile as an option of its listbox: picked, opened, a tab stop.
fn tile_element(st: St, file: &ViewerFile, caption: bool, in_strip: bool) -> View {
    let id = file.id.clone();
    let tabbable = {
        let id = id.clone();
        move || st.p.selected.with(|s| s.as_ref() == Some(&id))
    };
    let all_disabled = move || false;
    let el = view()
        .group()
        .role(AccessibilityRole::Option)
        .label(file.name.clone())
        .outline_none()
        .cursor(Cursor::Default)
        .rounded(px(number::radius_lg()))
        .map(|v| {
            if in_strip {
                v.w(px(72.0)).flex_shrink_0()
            } else {
                v
            }
        });
    let own = (!in_strip).then(|| st.file_props_of(file)).flatten();
    let el = if in_strip {
        st.file_element(el, file, tabbable, all_disabled, None, "file-tile")
    } else {
        // In the grid its cell takes the focus (VirtualGrid's), its
        // `FocusKey` picking it.
        let own_label = own.as_ref().and_then(|o| o.accessibility_label.clone());
        let el = match own_label {
            Some(l) => el.label(l),
            None => el,
        };
        let group = st.group_of.with(|g| g.get(&id).cloned());
        let desc = group.or_else(|| {
            own.as_ref()
                .and_then(|o| o.accessibility_description.clone())
        });
        let el = match desc {
            Some(g) => el.accessibility_description(g),
            None => el,
        };
        let own_style = own.as_ref().and_then(|o| o.style.clone());
        // `style_fn` is a `Func<dyn Fn>`: the suggested `*style_fn` is unsized and cannot be passed.
        #[allow(clippy::redundant_closure)]
        let el = match own_style {
            Some(style_fn) => el.style_with(move |s| (style_fn)(s)),
            None => el,
        };
        let test_id = own
            .as_ref()
            .and_then(|o| o.test_id.clone())
            .unwrap_or_else(|| SharedString::from(format!("file-tile:{id}")));
        // `f` is a `Func<dyn Fn>`: the suggested `*f` is unsized and cannot be passed.
        #[allow(clippy::redundant_closure)]
        let own_focus = own
            .as_ref()
            .and_then(|o| o.on_focus.clone())
            .map(|f| move || (f)());
        let el = el
            .accessibility_state({
                let id = id.clone();
                let disabled = file.disabled;
                move || AccessibilityState {
                    selected: !disabled && st.p.selected.with(|s| s.as_ref() == Some(&id)),
                    disabled,
                    ..AccessibilityState::default()
                }
            })
            .disabled(file.disabled)
            .test_id(&test_id);
        match own_focus {
            Some(on_focus) => el.on_focus(on_focus),
            None => el,
        }
    };
    let pressed = file.clone();
    let own_press = own.and_then(|o| o.on_press);
    let open = move |f: &ViewerFile| {
        if !f.disabled {
            st.open(f);
        }
    };
    if in_strip {
        el.on_press(move |e: &PressEvent| st.press(&pressed, e, open))
    } else {
        // The grid's cell takes the press (and the focus, which picks it);
        // on macOS a child press_down handler eats the mouseDown before the
        // parent cell sees it, so focus the cell and select the tile here.
        let cell_focus = use_context::<super::virtual_grid::GridCellFocus>();
        el.on_press_down(move |e: &PressEvent| {
            if let Some(handler) = &own_press
                && (handler)(e)
            {
                return;
            }
            if !pressed.disabled {
                if let Some(cell) = cell_focus {
                    cell.0.focus();
                }
                if st.p.selected.get_untracked().as_ref() != Some(&pressed.id) {
                    st.select(&pressed);
                }
            }
            if (e.clicks >= 2 && st.p.open_on.get_untracked() == FilesOpenOn::DoubleClick)
                || (e.clicks == 1 && st.p.open_on.get_untracked() == FilesOpenOn::Click)
            {
                open(&pressed);
            }
        })
    }
    .child(st.tile(file, caption))
}

/// The gallery: the picked one large over a strip of its folder's files.
fn gallery_view(st: St) -> AnyElement {
    let p = st.p;
    let labels = move || st.labels.get();
    let files = computed(move || strip(st));
    if files.with(Vec::is_empty) {
        return st.empty();
    }
    let at = computed(move || {
        files.with(|f| {
            let sel = p.selected.get();
            f.iter()
                .position(|x| !x.disabled && Some(&x.id) == sel.as_ref())
                .or_else(|| f.iter().position(|x| !x.disabled))
                .unwrap_or(0)
        })
    });
    let shown = computed(move || files.with(|f| f.get(at.get()).cloned()));
    // The folders the strip's is in, from the top.
    let trail = computed(move || {
        let mut out = Vec::new();
        let mut here = p.selected.get().and_then(|s| st.parent_of(&s));
        while let Some(id) = here {
            if let Some(f) = st.file(&id) {
                out.insert(0, f);
            }
            here = st.parent_of(&id);
        }
        out
    });
    let strip_ref = element_ref();
    let within = signal(false);
    strip_ref.on_focus_in(move || within.set(true));
    strip_ref.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            for key in ["right", "left", "home", "end", "enter"] {
                on_key_with(key, keys, move |_| {
                    let list = files.get_untracked();
                    let a = at.get_untracked();
                    let to = match logical_key(key) {
                        "right" => list.iter().skip(a + 1).find(|f| !f.disabled),
                        "left" => list[..a].iter().rev().find(|f| !f.disabled),
                        "home" => list.iter().find(|f| !f.disabled),
                        "end" => list.iter().rev().find(|f| !f.disabled),
                        _ => {
                            if let Some(s) = shown.get_untracked().filter(|s| !s.disabled) {
                                st.open(&s);
                            }
                            return;
                        }
                    };
                    st.pick(to.cloned());
                });
            }
        });
    });
    // The picked one's tile in the strip's view, as near as it takes
    // (agentui's `scrollIntoView({ inline: "nearest" })` on `at`).
    effect(move || {
        let Some(id) = shown.with(|s| s.as_ref().map(|f| f.id.clone())) else {
            return;
        };
        request_animation_frame(move |_| {
            if let Some(tile) = st.focused.try_with(|f| f.get(&id).copied()).flatten() {
                tile.reveal(
                    RevealOptions::default()
                        .vertical(ScrollAlignment::Nearest)
                        .horizontal(ScrollAlignment::Nearest)
                        .animated(false),
                );
            }
        });
    });
    view()
        .test_id("files-gallery")
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(
            scroll()
                .test_id("files-preview")
                .flex_1()
                .min_h_0()
                .child(dynamic(move || match shown.get() {
                    Some(f) => untracked(|| st.preview(&f)),
                    None => view().into_element(),
                })),
        )
        .child(dynamic(move || {
            let trail = trail.get();
            let Some(folder) = trail.last().cloned() else {
                return view().hidden().into_element();
            };
            let back_name = trail
                .len()
                .checked_sub(2)
                .and_then(|i| trail.get(i))
                .map_or_else(|| p.name.get_untracked(), |f| f.name.clone());
            let mut above: Vec<SharedString> = vec![p.name.get_untracked()];
            above.extend(trail[..trail.len() - 1].iter().map(|f| f.name.clone()));
            let above: String = above
                .into_iter()
                .filter(|s| !s.is_empty())
                .map(|s| format!("{s} / "))
                .collect();
            let back_to = folder.clone();
            view()
                .test_id("files-gallery-path")
                .flex_row()
                .h_9()
                .flex_shrink_0()
                .items_center()
                .gap_1()
                .border_t(px(1.0))
                .pl_1()
                .pr_4()
                .style_with(|s| {
                    small_text(s)
                        .border_color(color::border())
                        .text_color(color::muted_foreground())
                })
                .child(
                    viewer_tool()
                        .label(move || (labels().back_to)(&back_name))
                        .on_press(move || st.pick(Some(back_to.clone())))
                        .child(directional_icon(IconName::ArrowLeft01, 16.0)),
                )
                .child(
                    text(SharedString::from(above))
                        .number_of_lines(1)
                        .min_w_0()
                        .child(
                            text(folder.name.clone())
                                .style_with(|s| s.text_color(color::foreground())),
                        ),
                )
                .into_element()
        }))
        .child(
            scroll()
                .horizontal()
                .element_ref(&strip_ref)
                .test_id("files-strip")
                .role(AccessibilityRole::Listbox)
                .label(move || {
                    trail
                        .with(|t| t.last().map(|f| f.name.clone()))
                        .unwrap_or_else(|| p.name.get())
                })
                .flex_shrink_0()
                .style_with(move |s| {
                    if trail.with(Vec::is_empty) {
                        s.border_t(px(1.0)).border_color(color::border())
                    } else {
                        s
                    }
                })
                .child(view().flex_row().gap_3().px_4().py_3().child(each(
                    move || files.get(),
                    |f| f.id.clone(),
                    move |f: ReadSignal<ViewerFile>, _| {
                        let f = f.get_untracked();
                        untracked(|| tile_element(st, &f, false, true))
                    },
                ))),
        )
        .into_element()
}

/// A column of the columns view (agentui's `Column`).
#[derive(Debug, Clone, PartialEq)]
struct Column {
    /// The folder's id ("" the one shown).
    id: SharedString,
    name: SharedString,
    rows: Vec<Row>,
    loading: bool,
}

/// Folder after folder, side by side (agentui's `FilesColumns`).
fn columns_view(st: St) -> AnyElement {
    let p = st.p;
    let labels = move || st.labels.get();
    let width = signal(0.0f64);
    let rem = REM;
    // The folders on the way to the picked one, and it if it is one.
    let chain = computed(move || {
        let mut chain: Vec<ViewerFile> = Vec::new();
        let Some(sel) = p.selected.get() else {
            return chain;
        };
        let Some(picked) = st.file(&sel) else {
            return chain;
        };
        if picked.directory {
            chain.push(picked.clone());
        }
        let mut parent = st.parent_of(&sel);
        while let Some(id) = parent {
            match st.file(&id) {
                Some(f) => chain.insert(0, f),
                None => break,
            }
            parent = st.parent_of(&id);
        }
        chain
    });
    let columns = computed(move || {
        let mut columns = vec![Column {
            id: SharedString::default(),
            name: p.name.get(),
            rows: st.rows.with(|r| {
                r.iter()
                    .filter(|r| !matches!(r, Row::Loading { .. }))
                    .cloned()
                    .collect()
            }),
            loading: false,
        }];
        let sort = st.sort.get();
        let matching = st.matching.get();
        let scope = st.scope.get();
        for folder in chain.get() {
            let has = columns.last().is_some_and(|c| {
                c.rows
                    .iter()
                    .any(|r| r.file().is_some_and(|f| f.file.id == folder.id))
            });
            if !has {
                break;
            }
            let children = folder.children.clone().unwrap_or_default();
            let m = Matcher::new(&matching, scope.as_ref());
            let rows = st.cache.with(|cache| {
                Level {
                    cache,
                    sort,
                    matcher: &m,
                    flat: false,
                }
                .of(&children, Some(&folder.id))
                .into_iter()
                .map(|f| {
                    Row::File(FileRow {
                        file: f.without_children(),
                        loaded: f.children.is_some(),
                        depth: 0,
                        parent: Some(folder.id.clone()),
                        open: false,
                        group: None,
                    })
                })
                .collect()
            });
            columns.push(Column {
                id: folder.id.clone(),
                name: folder.name.clone(),
                rows,
                loading: folder.children.is_none(),
            });
        }
        columns
    });
    // A folder picked whose files are not here yet: the app is asked, once.
    let asked = stored(HashSet::<SharedString>::new());
    effect(move || {
        let chain = chain.get();
        let found = chain.into_iter().find(|f| {
            f.children.is_none() && !st.expanded_has(&f.id) && !asked.with(|a| a.contains(&f.id))
        });
        if let Some(folder) = found {
            asked.with(|a| {
                a.insert(folder.id.clone());
            });
            untracked(|| st.toggle(&folder, Some(true)));
        }
    });
    let files_of =
        |c: &Column| -> Vec<FileRow> { c.rows.iter().filter_map(Row::file).cloned().collect() };
    // Where the picked one is: its column, and its place.
    let at = computed(move || {
        let sel = p.selected.get();
        let mut at = (None::<usize>, 0usize);
        columns.with(|cols| {
            for (i, c) in cols.iter().enumerate() {
                if let Some(found) = files_of(c)
                    .iter()
                    .position(|r| !r.file.disabled && Some(&r.file.id) == sel.as_ref())
                {
                    at = (Some(i), found);
                }
            }
        });
        at
    });
    let picked_file = computed(move || {
        p.selected
            .get()
            .and_then(|s| st.file(&s))
            .filter(|f| !f.directory)
    });
    let widths = computed(move || p.column_widths.get().unwrap_or_else(|| st.own_widths.get()));
    let clamp_width = move |w: f64| w.clamp(MIN_COLUMN_WIDTH * rem, MAX_COLUMN_WIDTH * rem);
    let given_width =
        move |i: usize| widths.with(|w| w.iter().find(|c| c.depth as usize == i).map(|c| c.width));
    let width_of = move |i: usize| clamp_width(given_width(i).unwrap_or(COLUMN_WIDTH * rem));
    let besides = computed(move || {
        picked_file.with(Option::is_some)
            && width.get() >= width_of(columns.with(Vec::len) - 1) + PREVIEW_WIDTH * rem
    });
    let room = move || {
        width.get()
            - if besides.get() {
                PREVIEW_WIDTH * rem
            } else {
                0.0
            }
    };
    // Gone back by the button, so many columns; another pick, none.
    let back = signal((untracked(|| p.selected.get()), 0usize));
    let gone = computed(move || {
        let (sel, n) = back.get();
        if sel == p.selected.get() {
            n.min(columns.with(Vec::len).saturating_sub(1))
        } else {
            0
        }
    });
    let end = computed(move || columns.with(Vec::len) - gone.get());
    let fit = computed(move || {
        let end = end.get();
        let w = width.get();
        let total: f64 = (0..end).map(width_of).sum();
        if w == 0.0 || total <= room() {
            return end;
        }
        let mut fit = 0;
        let mut sum = 0.0;
        for i in (0..end).rev() {
            sum += width_of(i);
            if sum > room() - 2.0 * rem {
                break;
            }
            fit += 1;
        }
        fit.max(1)
    });
    let first = computed(move || end.get().saturating_sub(fit.get()));
    let widest_for = move |index: usize| {
        let w = width.get_untracked();
        if w == 0.0 {
            return MAX_COLUMN_WIDTH * rem;
        }
        let (first, end) = (first.get_untracked(), end.get_untracked());
        let mut others = if first > 0 { 2.0 * rem } else { 0.0 };
        for at in first..end {
            if at != index {
                others += untracked(|| width_of(at));
            }
        }
        (untracked(room) - others).clamp(MIN_COLUMN_WIDTH * rem, MAX_COLUMN_WIDTH * rem)
    };
    let set_widths = move |next: Vec<FilesColumnWidth>| {
        st.own_widths.set(next.clone());
        st.cx.emit(FilesViewerEvent::ColumnWidthsChange(next));
    };
    let resize = move |index: usize, to: Option<f64>| {
        let mut next: Vec<FilesColumnWidth> = widths
            .get_untracked()
            .into_iter()
            .filter(|c| c.depth as usize != index)
            .collect();
        if let Some(w) = to {
            next.push(FilesColumnWidth {
                depth: index as f64,
                width: widest_for(index).min(clamp_width(w)).round(),
            });
            next.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        }
        set_widths(next);
    };

    // Keys while the focus is in the columns (not on a border, not in the preview).
    let root = element_ref();
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    let on_border = signal(false);
    let in_preview = signal(false);
    effect(move || {
        if !within.get() || on_border.get() || in_preview.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            for key in ["up", "down", "left", "right", "home", "end", "enter"] {
                on_key_with(key, keys, move |_| {
                    let cols = columns.get_untracked();
                    let (col, index) = at.get_untracked();
                    let Some(col) = col else {
                        st.pick(
                            files_of(&cols[0])
                                .into_iter()
                                .find(|r| !r.file.disabled)
                                .map(|r| r.file),
                        );
                        return;
                    };
                    let column = files_of(&cols[col]);
                    let current = column[index].file.clone();
                    let inside = cols.get(col + 1).cloned();
                    let into = || {
                        if let Some(inside) = &inside
                            && current.directory
                            && inside.id == current.id
                        {
                            st.pick(
                                files_of(inside)
                                    .into_iter()
                                    .find(|r| !r.file.disabled)
                                    .map(|r| r.file),
                            );
                        }
                    };
                    match logical_key(key) {
                        "down" => st.pick(
                            column[index + 1..]
                                .iter()
                                .find(|r| !r.file.disabled)
                                .map(|r| r.file.clone()),
                        ),
                        "up" => st.pick(
                            column[..index]
                                .iter()
                                .rev()
                                .find(|r| !r.file.disabled)
                                .map(|r| r.file.clone()),
                        ),
                        "home" => st.pick(
                            column
                                .iter()
                                .find(|r| !r.file.disabled)
                                .map(|r| r.file.clone()),
                        ),
                        "end" => st.pick(
                            column
                                .iter()
                                .rev()
                                .find(|r| !r.file.disabled)
                                .map(|r| r.file.clone()),
                        ),
                        "right" => into(),
                        "left" => {
                            if col > 0 {
                                let this = cols[col].id.clone();
                                st.pick(
                                    files_of(&cols[col - 1])
                                        .into_iter()
                                        .find(|r| r.file.id == this)
                                        .map(|r| r.file),
                                );
                            }
                        }
                        _ => {
                            if current.directory
                                && st.p.folder_action.get_untracked() == FolderAction::Expand
                            {
                                into();
                            } else if !current.disabled {
                                st.open(&current);
                            }
                        }
                    }
                });
            }
        });
    });

    let column_view = move |index: usize| -> AnyElement {
        let column = move || columns.with(|c| c.get(index).cloned());
        let open = move || columns.with(|c| c.get(index + 1).map(|c| c.id.clone()));
        let fills = move || {
            !besides.get()
                && end.get() - first.get() == 1
                && (first.get() > 0 || gone.get() > 0)
                && !(picked_file.with(Option::is_some) && gone.get() == 0)
        };
        let col_width = move || {
            if fills() {
                None
            } else {
                Some(width_of(index).round())
            }
        };
        let col_name = move || column().map(|c| c.name).unwrap_or_default();
        let list = element_ref();
        let pending_scroll = stored(None::<u32>);
        // The picked one, or the folder on the way to it, in view. Scroll
        // synchronously when the virtual list is mounted so `End`/`Home`
        // recycle and restore keyboard focus without waiting on a frame.
        effect(move || {
            let target = open().or_else(|| p.selected.get());
            let Some(target) = target else { return };
            let found = columns.with(|c| {
                c.get(index)
                    .and_then(|c| c.rows.iter().position(|r| r.key() == target))
            });
            if let Some(at) = found {
                if list.node().is_some() {
                    pending_scroll.replace(None);
                    list.scroll_to_index(at as u32, Percentage(0.0), px(0.0), false);
                } else {
                    pending_scroll.replace(Some(at as u32));
                }
            }
        });
        let count = computed(move || columns.with(|c| c.get(index).map_or(0, |c| c.rows.len())));
        let key_at = move |i: usize| {
            columns.with(|c| c.get(index).and_then(|c| c.rows.get(i).map(Row::key)))
        };
        // Made again only as it loads or empties, not per pick.
        let shape = computed(move || {
            columns.with(|cols| {
                cols.get(index).map(|c| {
                    (
                        c.id.clone(),
                        c.name.clone(),
                        c.loading,
                        c.rows.iter().all(|r| r.file().is_none()),
                    )
                })
            })
        });
        let body = dynamic(move || {
            let Some((id, name, loading, empty)) = shape.get() else {
                return view().into_element();
            };
            let c = Column {
                id,
                name,
                rows: Vec::new(),
                loading,
            };
            if c.loading || empty {
                let loading = c.loading;
                let scoped = st.scope.with(|s| {
                    s.as_ref()
                        .is_some_and(|s| s.folder.as_deref().unwrap_or("") == c.id.as_str())
                });
                return view()
                    .flex_col()
                    .p_1()
                    .flex_1()
                    .child(
                        view()
                            .flex_row()
                            .h_8()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .style_with(|s| small_text(s).text_color(color::muted_foreground()))
                            .child(loading.then(|| spinner().size(px(14.0))))
                            .child(text(move || {
                                let l = labels();
                                if loading {
                                    l.loading
                                } else if scoped {
                                    l.no_matches
                                } else {
                                    l.empty
                                }
                            })),
                    )
                    .into_element();
            }
            virtual_list(count, move |at: Position| {
                let row = computed(move || {
                    let key = key_at(at.index())?;
                    columns.with(|c| {
                        c.get(index)
                            .and_then(|c| c.rows.iter().find(|r| r.key() == key).cloned())
                    })
                });
                dynamic(move || match row.get() {
                    Some(row) => untracked(|| column_row(st, columns, index, row, open)),
                    None => view().into_element(),
                })
            })
            .keys(move || {
                columns.with(|c| {
                    c.get(index)
                        .map(|c| c.rows.iter().map(Row::key).collect::<Vec<SharedString>>())
                        .unwrap_or_default()
                })
            })
            .estimated_item_size(px(33.0))
            .element_ref(&list)
            .on_layout(move |_: &Bounds<Points>| {
                if let Some(at) = pending_scroll.replace(None) {
                    list.scroll_to_index(at, Percentage(0.0), px(0.0), false);
                }
            })
            .flex_1()
            .min_h_0()
            .content_padding(px(4.0))
            .into_element()
        });
        // The column, its border in, is the listbox (agentui's).
        let column_el = view()
            .test_id("files-column")
            .role(move || match shape.get() {
                Some((_, _, false, true)) => AccessibilityRole::Group,
                _ => AccessibilityRole::Listbox,
            })
            .label(col_name)
            .accessibility_state(move || AccessibilityState {
                busy: shape.with(|s| s.as_ref().is_some_and(|s| s.2)),
                ..AccessibilityState::default()
            })
            .flex_col()
            .min_w_0()
            .min_h_0()
            .border_r(px(1.0))
            .style_with(move |s| {
                let s = s.border_color(color::border());
                match col_width() {
                    Some(w) => s.w(px(w as f32)).flex_shrink_0(),
                    None => s.flex_1(),
                }
            })
            .child(body);
        // Its border, to drag or move by keys.
        let handle_focus = signal(false);
        effect(move || {
            if !handle_focus.get() {
                return;
            }
            untracked(|| {
                let keys = KeyOptions {
                    for_focus: true,
                    ..KeyOptions::default()
                };
                for key in [
                    "left",
                    "right",
                    "home",
                    "end",
                    "enter",
                    "shift+left",
                    "shift+right",
                ] {
                    on_key_with(key, keys, move |_| {
                        let step = if key.starts_with("shift") { 4.0 } else { 1.0 } * rem;
                        let now = width_of(index).round();
                        let to = match logical_key(key) {
                            "enter" => None,
                            "home" => Some(MIN_COLUMN_WIDTH * rem),
                            "end" => Some(widest_for(index)),
                            k if k.ends_with("right") => Some(now + step),
                            _ => Some(now - step),
                        };
                        resize(index, to);
                    });
                }
            });
        });
        let dragging = stored(None::<(f64, f64)>);
        let live = signal(None::<f64>);
        let cancel_key = signal(false);
        effect(move || {
            if !cancel_key.get() {
                return;
            }
            untracked(|| {
                on_key_with(
                    "escape",
                    KeyOptions {
                        when: When::Always,
                        ..KeyOptions::default()
                    },
                    move |_| {
                        dragging.replace(None);
                        live.set(None);
                        cancel_key.set(false);
                    },
                );
            });
        });
        let handle = when(
            move || !fills() && !coarse(),
            move || {
                let me = element_ref();
                view()
                    .element_ref(&me)
                    // A press focuses it (a separator with a tab stop).
                    .on_press_down(move |_: &PressEvent| me.focus())
                    // A press is the separator's (nsh-base's ResizeHandle's
                    // way: the drag stays the responder's); a double click
                    // puts its width back (agentui's `onDoubleClick`).
                    .on_press(move |e: &PressEvent| {
                        if e.clicks == 2 {
                            resize(index, None);
                        }
                    })
                    .keep_touches(true)
                    .test_id("files-column-resize")
                    .relative()
                    .z_index(10)
                    // 9 points to take it by (agentui's 1px border and its
                    // `after:-inset-x-1`), over the border, taking no room.
                    .ml(px(-5.0))
                    .mr(px(-4.0))
                    .w(px(9.0))
                    .flex_shrink_0()
                    .group()
                    .focusable(true)
                    .accessible(true)
                    .role(AccessibilityRole::Adjustable)
                    .label(move || (labels().resize_column)(&col_name()))
                    .accessibility_value(move || {
                        let now = live.get().unwrap_or_else(|| width_of(index).round());
                        Some(AccessibilityValue {
                            min: Some((MIN_COLUMN_WIDTH * rem).round() as f32),
                            max: Some(untracked(|| widest_for(index)).round() as f32),
                            now: Some(now as f32),
                            text: None,
                        })
                    })
                    .cursor(Cursor::ColResize)
                    .outline_none()
                    // The columns' keys give way to a border's (agentui's
                    // `closest("[data-slot=files-column-resize]")`).
                    .on_focus(move || {
                        on_border.set(true);
                        handle_focus.set(true);
                    })
                    .on_blur(move || {
                        on_border.set(false);
                        handle_focus.set(false);
                    })
                    .claim_touches(TouchClaim::on_start())
                    .on_responder_grant(move |_: &ResponderEvent| {
                        dragging.replace(Some((width_of(index), 0.0)));
                        cancel_key.set(true);
                    })
                    .on_responder_move(move |e: &ResponderEvent| {
                        let Some((start, _)) = dragging.get() else {
                            return;
                        };
                        let dir = if nsh_core::element::layout_rtl() {
                            -1.0
                        } else {
                            1.0
                        };
                        let delta = f64::from(e.gesture.delta.x.0) * dir;
                        let w = widest_for(index).min(clamp_width(start + delta)).round();
                        dragging.replace(Some((start, delta)));
                        live.set(Some(w));
                    })
                    .on_responder_release(move |_: &ResponderEvent| {
                        cancel_key.set(false);
                        let moved = dragging.replace(None).filter(|(_, d)| *d != 0.0);
                        let to = live.get_untracked();
                        live.set(None);
                        if moved.is_some()
                            && let Some(w) = to
                        {
                            resize(index, Some(w));
                        }
                    })
                    .on_responder_terminate(move |_: &ResponderEvent| {
                        cancel_key.set(false);
                        dragging.replace(None);
                        live.set(None);
                    })
                    // The line: the ring's colour hovered or focused.
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .left(px(4.0))
                            .w(px(1.0))
                            .accessible(false)
                            .group_hover(|s| s.bg(color::ring()))
                            .group_focus_visible(|s| {
                                s.bg(color::ring())
                                    .ring(px(3.0))
                                    .ring_color(color::ring().opacity(0.5))
                            }),
                    )
            },
        );
        // While dragged, the column follows the pointer, not rendered again.
        let column_el = column_el.style_with(move |s| match live.get() {
            Some(w) => s.w(px(w as f32)),
            None => s,
        });
        view()
            .flex_row()
            .min_h_0()
            .child(column_el)
            .child(handle)
            .into_element()
    };

    let top_empty = computed(move || columns.with(|c| files_of(&c[0]).is_empty()));
    let picked_preview = move || {
        when(
            move || picked_file.with(Option::is_some) && gone.get() == 0,
            move || {
                let focus = element_ref();
                focus.on_focus_in(move || in_preview.set(true));
                focus.on_focus_out(move || in_preview.set(false));
                scroll()
                    .test_id("files-preview")
                    .element_ref(&focus)
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .style_with(move |s| {
                        if besides.get() {
                            s
                        } else {
                            s.border_t(px(1.0)).border_color(color::border())
                        }
                    })
                    .child(dynamic(move || match picked_file.get() {
                        Some(f) => untracked(|| st.preview(&f)),
                        None => view().into_element(),
                    }))
            },
        )
    };

    view()
        .test_id("files-columns")
        .element_ref(&root)
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| width.set(f64::from(b.size.width.0)))
        .style_with(move |s| {
            if picked_file.with(Option::is_some) && !besides.get() && gone.get() == 0 {
                s.flex_col()
            } else {
                s.flex_row()
            }
        })
        .child(dynamic(move || {
            if top_empty.get() {
                return st.empty();
            }
            view()
                .flex_row()
                .min_h_0()
                .min_w_0()
                .style_with(move |s| {
                    if besides.get() {
                        s.flex_shrink_0()
                    } else {
                        s.flex_1()
                    }
                })
                .child(when(
                    move || first.get() > 0,
                    move || {
                        viewer_tool()
                            .label(move || {
                                let name = columns
                                    .with(|c| {
                                        c.get(first.get().wrapping_sub(1)).map(|c| c.name.clone())
                                    })
                                    .unwrap_or_default();
                                (labels().back_to)(&name)
                            })
                            .on_press(move || {
                                let n = gone.get_untracked();
                                back.set((p.selected.get_untracked(), n + 1));
                            })
                            .ml_1()
                            .mt_1()
                            .child(directional_icon(IconName::ArrowLeft01, 16.0))
                    },
                ))
                // Each column kept by its folder as others come and go.
                .child(view().flex_row().min_h_0().min_w_0().flex_1().child(each(
                    move || {
                        let (f, e) = (first.get(), end.get());
                        columns.with(|c| {
                            (f..e)
                                .filter_map(|i| c.get(i).map(|c| (i, c.id.clone())))
                                .collect::<Vec<_>>()
                        })
                    },
                    |(i, id)| (*i, id.clone()),
                    move |column: ReadSignal<(usize, SharedString)>, _| {
                        column_view(column.with_untracked(|c| c.0))
                    },
                )))
                .child(when(
                    move || gone.get() > 0,
                    move || {
                        viewer_tool()
                            .label(move || {
                                let name = columns
                                    .with(|c| c.get(end.get()).map(|c| c.name.clone()))
                                    .unwrap_or_default();
                                (labels().forward_to)(&name)
                            })
                            .on_press(move || {
                                let n = gone.get_untracked();
                                back.set((p.selected.get_untracked(), n.saturating_sub(1)));
                            })
                            .ml_1()
                            .mt_1()
                            .child(directional_icon(IconName::ArrowRight01, 16.0))
                    },
                ))
                .into_element()
        }))
        .child(picked_preview())
        .into_element()
}

/// A column's row: a heading or a file, lit on the way to the picked one.
fn column_row(
    st: St,
    columns: Memo<Vec<Column>>,
    index: usize,
    row: Row,
    open: impl Fn() -> Option<SharedString> + Copy + 'static,
) -> AnyElement {
    let file = match row {
        Row::Heading { heading, .. } => return group_heading(heading),
        Row::File(r) => r.file,
        Row::Loading { .. } => return view().into_element(),
    };
    let id = file.id.clone();
    let disabled = file.disabled;
    let picked = {
        let id = id.clone();
        move || !disabled && st.p.selected.with(|s| s.as_ref() == Some(&id))
    };
    let on_way = {
        let id = id.clone();
        let picked = picked.clone();
        move || open().as_ref() == Some(&id) && !picked()
    };
    let column_entries = move || {
        columns.with(|c| {
            c.get(index)
                .map(|c| {
                    c.rows
                        .iter()
                        .filter_map(Row::file)
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    };
    let tabbable = {
        let id = id.clone();
        let picked = picked.clone();
        move || {
            picked()
                || (index == 0
                    && st.p.selected.with(|s| {
                        s.as_ref().is_none_or(|s| {
                            columns.with(|cols| {
                                !cols.iter().any(|c| {
                                    c.rows.iter().any(|r| {
                                        r.file()
                                            .is_some_and(|f| &f.file.id == s && !f.file.disabled)
                                    })
                                })
                            })
                        })
                    })
                    && {
                        let rows = column_entries();
                        rows.iter()
                            .find(|r| !r.file.disabled)
                            .or(rows.first())
                            .is_some_and(|r| r.file.id == id)
                    })
        }
    };
    let all_disabled = move || column_entries().iter().all(|r| r.file.disabled);
    let el = row_look(
        view(),
        picked.clone(),
        on_way.clone(),
        file.dimmed || file.disabled,
    )
    .pl_2()
    .gap_2()
    .flex_shrink_0()
    .role(AccessibilityRole::Option)
    .label(file.name.clone());
    let el = st.file_element(el, &file, tabbable, all_disabled, None, "file-column");
    let pressed = file.clone();
    let opened = open;
    el.on_press(move |e: &PressEvent| {
        st.press(&pressed, e, |f| {
            if !f.directory || st.p.folder_action.get_untracked() == FolderAction::Open {
                st.open(f);
            }
        })
    })
    .child(dynamic({
        let file = file.clone();
        move || {
            let lit = opened().as_ref() == Some(&file.id);
            view()
                .flex_shrink_0()
                .accessible(false)
                .style_with(|s| s.text_color(color::muted_foreground()))
                .child(untracked(|| st.file_icon(&file, lit, 16.0)))
                .into_element()
        }
    }))
    .child(st.row_name(&file))
    .child(file.directory.then(|| {
        view()
            .style_with(|s| s.text_color(color::muted_foreground()))
            .child(directional_icon(IconName::ArrowRight01, 12.0))
    }))
    .into_element()
}

// As on a Browser tab, ignore a release after entering with the wheel held.
fn opens_on_release(file: &ViewerFile, button: Option<MouseButton>, entered_down: bool) -> bool {
    button == Some(MouseButton::Middle) && !entered_down && !file.disabled && !file.directory
}

#[test]
fn only_a_middle_click_on_an_enabled_file_requests_a_new_tab() {
    let mut file = ViewerFile::default();
    let middle = Some(MouseButton::Middle);
    assert!(opens_on_release(&file, middle, false));
    assert!(!opens_on_release(&file, middle, true));
    assert!(!opens_on_release(&file, Some(MouseButton::Left), false));
    assert!(!opens_on_release(&file, Some(MouseButton::Right), false));
    file.directory = true;
    assert!(!opens_on_release(&file, middle, false));
    file.directory = false;
    file.disabled = true;
    assert!(!opens_on_release(&file, middle, false));
}

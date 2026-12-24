//! What agentui's `FilesViewer` (`src/components/files-viewer.tsx`) knows
//! of the app's files apart from drawing them, written by hand (tools/tsx2rs
//!, "FilesViewer"): its views, sorts and labels;
//! a level's files sorted (folders first, names as `Intl.Collator` with
//! `numeric` orders them) once per order; who matches a filter; the rows
//! the list shows (open folders' files under them, in groups); each file
//! by its id; the counts its facts say; when a file changed and its size
//! in short.

use std::{
    cell::RefCell,
    cmp::Ordering,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use nsh_core::prelude::*;

use super::file::ViewerFile;
use crate::{func::Func, ui::icon::IconName};

/// agentui's `FilesView`: how the files are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FilesView {
    /// A tree of rows (default).
    #[default]
    List,
    /// A grid of thumbnails.
    Grid,
    /// Folder after folder, side by side.
    Columns,
    /// The picked one large over a strip.
    Gallery,
}

impl FilesView {
    /// All four, in agentui's order.
    pub const ALL: [FilesView; 4] = [Self::List, Self::Grid, Self::Columns, Self::Gallery];

    /// Its icon in the toolbar.
    pub fn icon(self) -> IconName {
        match self {
            Self::List => IconName::ListView,
            Self::Grid => IconName::GridView,
            Self::Columns => IconName::LayoutThreeColumn,
            Self::Gallery => IconName::GalleryThumbnails,
        }
    }
}

/// agentui's `SortBy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum SortBy {
    /// By name (default).
    #[default]
    Name,
    /// By when it changed.
    Modified,
    /// By its size.
    Size,
}

/// agentui's `FilesSort`: by a column, either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, JsObject)]
pub struct FilesSort {
    /// The column.
    pub by: SortBy,
    /// Largest, latest or Z first.
    #[prop(default)]
    pub descending: bool,
}

/// agentui's `FolderAction`: what Enter or a double click on a folder does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FolderAction {
    /// Expand it in place (default).
    #[default]
    Expand,
    /// Open it as a file is.
    Open,
}

/// agentui's `FilesFiltering`: who matches the filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FilesFiltering {
    /// The viewer, by the loaded files' names (default).
    #[default]
    Local,
    /// The app: `files` are its results.
    Manual,
}

/// agentui's `FilesGroup`: files under a heading.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FilesGroup {
    /// Its key.
    pub key: SharedString,
    /// Its heading.
    pub label: SharedString,
    /// Its files.
    #[prop(default)]
    pub files: Vec<ViewerFile>,
}

/// agentui's `LevelFilter`: one folder's files filtered as a typed path's
/// last segment filters them.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct LevelFilter {
    /// The folder, by id; `None` the top level.
    pub folder: Option<SharedString>,
    /// What their names start with.
    #[prop(default)]
    pub prefix: SharedString,
}

/// A label of a count (agentui's `items`, `changed`, `results`).
pub type SayCount = dyn Fn(f64) -> SharedString;
/// A label of a folder's name (`searchIn`, `backTo`, `forwardTo`, `resizeColumn`).
pub type SayName = dyn Fn(&str) -> SharedString;
/// "6 of 14 items" (`resultsOf`).
pub type SayOf = dyn Fn(f64, f64) -> SharedString;
/// When a file changed, short (`time`: its time, now).
pub type SayTime = dyn Fn(f64, f64) -> SharedString;

/// agentui's `FilesViewerLabels`: each agentui's default unless given.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FilesViewerLabels {
    /// "Name".
    #[prop(default = FilesViewerLabels::default().name)]
    pub name: SharedString,
    /// "Modified".
    #[prop(default = FilesViewerLabels::default().modified)]
    pub modified: SharedString,
    /// "Size".
    #[prop(default = FilesViewerLabels::default().size)]
    pub size: SharedString,
    /// "List".
    #[prop(default = FilesViewerLabels::default().list)]
    pub list: SharedString,
    /// "Grid".
    #[prop(default = FilesViewerLabels::default().grid)]
    pub grid: SharedString,
    /// "Columns".
    #[prop(default = FilesViewerLabels::default().columns)]
    pub columns: SharedString,
    /// "Gallery".
    #[prop(default = FilesViewerLabels::default().gallery)]
    pub gallery: SharedString,
    /// "Filter".
    #[prop(default = FilesViewerLabels::default().filter)]
    pub filter: SharedString,
    /// "Sort by".
    #[prop(default = FilesViewerLabels::default().sort_by)]
    pub sort_by: SharedString,
    /// The sort menu's item for the app's own order ("None").
    #[prop(default = FilesViewerLabels::default().unsorted)]
    pub unsorted: SharedString,
    /// "Loading…".
    #[prop(default = FilesViewerLabels::default().loading)]
    pub loading: SharedString,
    /// "Empty folder".
    #[prop(default = FilesViewerLabels::default().empty)]
    pub empty: SharedString,
    /// "No matches".
    #[prop(default = FilesViewerLabels::default().no_matches)]
    pub no_matches: SharedString,
    /// The app's search under way ("Searching…").
    #[prop(default = FilesViewerLabels::default().searching)]
    pub searching: SharedString,
    /// "Open".
    #[prop(default = FilesViewerLabels::default().open)]
    pub open: SharedString,
    /// "In {folder}".
    #[prop(default = FilesViewerLabels::default().search_in)]
    pub search_in: Func<SayName>,
    /// "↑↓ move · ↵ open · Esc clear".
    #[prop(default = FilesViewerLabels::default().search_hints)]
    pub search_hints: SharedString,
    /// "{shown} of {total} items".
    #[prop(default = FilesViewerLabels::default().results_of)]
    pub results_of: Func<SayOf>,
    /// "6 results".
    #[prop(default = FilesViewerLabels::default().results)]
    pub results: Func<SayCount>,
    /// "Back to {folder}".
    #[prop(default = FilesViewerLabels::default().back_to)]
    pub back_to: Func<SayName>,
    /// "Forward to {folder}".
    #[prop(default = FilesViewerLabels::default().forward_to)]
    pub forward_to: Func<SayName>,
    /// "Resize {folder} column".
    #[prop(default = FilesViewerLabels::default().resize_column)]
    pub resize_column: Func<SayName>,
    /// "14 items".
    #[prop(default = FilesViewerLabels::default().items)]
    pub items: Func<SayCount>,
    /// "3 changed".
    #[prop(default = FilesViewerLabels::default().changed)]
    pub changed: Func<SayCount>,
    /// A status's meaning: "M" → "modified".
    #[prop(default = FilesViewerLabels::default().status)]
    pub status: Func<SayName>,
    /// When it changed, short: "now", "5h", "2d".
    #[prop(default = FilesViewerLabels::default().time)]
    pub time: Func<SayTime>,
    /// A size: "1.2 KB".
    #[prop(default = FilesViewerLabels::default().bytes)]
    pub bytes: Func<SayCount>,
}

fn func<F: ?Sized>(f: Rc<F>) -> Func<F> {
    Func(f)
}

impl Default for FilesViewerLabels {
    fn default() -> Self {
        Self {
            name: "Name".into(),
            modified: "Modified".into(),
            size: "Size".into(),
            list: "List".into(),
            grid: "Grid".into(),
            columns: "Columns".into(),
            gallery: "Gallery".into(),
            filter: "Filter".into(),
            sort_by: "Sort by".into(),
            unsorted: "None".into(),
            loading: "Loading…".into(),
            empty: "Empty folder".into(),
            no_matches: "No matches".into(),
            searching: "Searching…".into(),
            open: "Open".into(),
            search_in: func(Rc::new(|f: &str| SharedString::from(format!("In {f}")))),
            search_hints: "↑↓ move · ↵ open · Esc clear".into(),
            results_of: func(Rc::new(|shown: f64, total: f64| {
                SharedString::from(format!("{shown} of {total} items"))
            })),
            results: func(Rc::new(|n: f64| {
                SharedString::from(format!(
                    "{n} {}",
                    if n == 1.0 { "result" } else { "results" }
                ))
            })),
            back_to: func(Rc::new(|f: &str| {
                SharedString::from(format!("Back to {f}"))
            })),
            forward_to: func(Rc::new(|f: &str| {
                SharedString::from(format!("Forward to {f}"))
            })),
            resize_column: func(Rc::new(|f: &str| {
                SharedString::from(format!("Resize {f} column"))
            })),
            items: func(Rc::new(|n: f64| {
                SharedString::from(format!("{n} {}", if n == 1.0 { "item" } else { "items" }))
            })),
            changed: func(Rc::new(|n: f64| SharedString::from(format!("{n} changed")))),
            status: func(Rc::new(|s: &str| {
                SharedString::from(match s {
                    "M" => "modified",
                    "A" => "added",
                    "D" => "deleted",
                    "R" => "renamed",
                    "U" => "untracked",
                    other => return SharedString::from(other.to_owned()),
                })
            })),
            time: func(Rc::new(|modified: f64, now: f64| format_age(modified, now))),
            bytes: func(Rc::new(format_bytes)),
        }
    }
}

/// A size in bytes, short (agentui's `formatBytes`): "512 B", "1.2 KB".
pub fn format_bytes(size: f64) -> SharedString {
    if size < 1024.0 {
        return format!("{size} B").into();
    }
    let units = ["KB", "MB", "GB", "TB"];
    let mut value = size / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value < 100.0 {
        format!("{value:.1} {}", units[unit]).into()
    } else {
        format!("{} {}", value.round(), units[unit]).into()
    }
}

/// How long ago, short (agentui's `formatAge`): "now", "5m", "2d", "3mo".
pub fn format_age(modified: f64, now: f64) -> SharedString {
    let seconds = ((now - modified) / 1000.0).max(0.0);
    if seconds < 60.0 {
        return "now".into();
    }
    let minutes = seconds / 60.0;
    if minutes < 60.0 {
        return format!("{}m", minutes.floor()).into();
    }
    let hours = minutes / 60.0;
    if hours < 24.0 {
        return format!("{}h", hours.floor()).into();
    }
    let days = hours / 24.0;
    if days < 7.0 {
        return format!("{}d", days.floor()).into();
    }
    if days < 30.0 {
        return format!("{}w", (days / 7.0).floor()).into();
    }
    if days < 365.0 {
        return format!("{}mo", (days / 30.0).floor()).into();
    }
    format!("{}y", (days / 365.0).floor()).into()
}

/// Folded for matching (agentui's `normalize("NFKC").toLowerCase()`).
pub fn fold(text: &str) -> String {
    use icu_normalizer::ComposingNormalizerBorrowed;
    ComposingNormalizerBorrowed::new_nfkc()
        .normalize(text)
        .to_lowercase()
}

/// Names in order as `Intl.Collator(undefined, { numeric: true })` puts
/// them: letters by their lower case, digits by their value.
pub fn collate(a: &str, b: &str) -> Ordering {
    // By byte offsets, nothing allocated: a sort compares often. Digit runs
    // are ASCII, so they slice on character boundaries.
    let (x, y) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    loop {
        match (i < x.len(), j < y.len()) {
            (false, false) => return a.cmp(b),
            (false, true) => return Ordering::Less,
            (true, false) => return Ordering::Greater,
            (true, true) => {}
        }
        if x[i].is_ascii_digit() && y[j].is_ascii_digit() {
            let (from_i, from_j) = (i, j);
            while i < x.len() && x[i].is_ascii_digit() {
                i += 1;
            }
            while j < y.len() && y[j].is_ascii_digit() {
                j += 1;
            }
            let m = a[from_i..i].trim_start_matches('0');
            let n = b[from_j..j].trim_start_matches('0');
            let o = m.len().cmp(&n.len()).then_with(|| m.cmp(n));
            if o != Ordering::Equal {
                return o;
            }
            continue;
        }
        let (c, d) = (x[i], y[j]);
        if c.is_ascii() && d.is_ascii() {
            let o = c.to_ascii_lowercase().cmp(&d.to_ascii_lowercase());
            if o != Ordering::Equal {
                return o;
            }
            i += 1;
            j += 1;
            continue;
        }
        let c = a[i..].chars().next().unwrap_or_default();
        let d = b[j..].chars().next().unwrap_or_default();
        if c != d {
            let o = c.to_lowercase().cmp(d.to_lowercase());
            if o != Ordering::Equal {
                return o;
            }
        }
        i += c.len_utf8();
        j += d.len_utf8();
    }
}

/// A level's order (agentui's `sorted`): folders first; by the column,
/// equal ones by name A to Z either way. Indices into `files`.
pub fn sorted(files: &[ViewerFile], sort: FilesSort) -> Vec<usize> {
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by(|&i, &j| {
        let (a, b) = (&files[i], &files[j]);
        if a.directory != b.directory {
            return if a.directory {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        // By name only where it decides (it is the costly comparison).
        let by_name = || collate(&a.name, &b.name);
        let flip = |o: Ordering| if sort.descending { o.reverse() } else { o };
        match sort.by {
            SortBy::Name => flip(by_name()),
            SortBy::Modified => flip(
                a.modified
                    .unwrap_or(0.0)
                    .total_cmp(&b.modified.unwrap_or(0.0)),
            )
            .then_with(by_name),
            SortBy::Size => {
                flip(a.size.unwrap_or(0.0).total_cmp(&b.size.unwrap_or(0.0))).then_with(by_name)
            }
        }
    });
    order
}

/// Each level sorted once per order, not again per keystroke (agentui's
/// `sortedOnce`), by the level's place in memory; cleared when the files
/// change.
#[derive(Default)]
pub struct SortCache(RefCell<HashMap<SortKey, Rc<Vec<usize>>>>);

/// A level (its place and length) and an order.
type SortKey = (usize, usize, SortBy, bool);

impl SortCache {
    /// The order of `files` by `sort`; `None`, the app's.
    pub fn order(&self, files: &[ViewerFile], sort: Option<FilesSort>) -> Option<Rc<Vec<usize>>> {
        let sort = sort?;
        let key = (
            files.as_ptr() as usize,
            files.len(),
            sort.by,
            sort.descending,
        );
        if let Some(found) = self.0.borrow().get(&key) {
            return Some(found.clone());
        }
        let found = Rc::new(sorted(files, sort));
        self.0.borrow_mut().insert(key, found.clone());
        Some(found)
    }

    /// Forgets every order (the files changed).
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}

/// Who a filter shows (agentui's `matcher`): a name that matches, or a
/// folder with one under it; in the scoped folder, enabled names that
/// start with the prefix.
pub struct Matcher<'a> {
    /// The term, folded; empty matches all.
    pub term: String,
    prefix: Option<(Option<&'a str>, String)>,
    seen: RefCell<HashMap<SharedString, bool>>,
}

impl<'a> Matcher<'a> {
    /// A matcher of `query`, `scope` its level filter.
    pub fn new(query: &str, scope: Option<&'a LevelFilter>) -> Self {
        Self {
            term: fold(query.trim()),
            prefix: scope.map(|s| (s.folder.as_deref(), fold(&s.prefix))),
            seen: RefCell::default(),
        }
    }

    fn matches(&self, file: &ViewerFile) -> bool {
        if self.term.is_empty() {
            return true;
        }
        if let Some(&found) = self.seen.borrow().get(&file.id) {
            return found;
        }
        let found = fold(&file.name).contains(&self.term)
            || file.children.iter().flatten().any(|c| self.matches(c));
        self.seen.borrow_mut().insert(file.id.clone(), found);
        found
    }

    /// Whether `file`, in folder `parent`, is shown.
    pub fn shown(&self, file: &ViewerFile, parent: Option<&str>) -> bool {
        match &self.prefix {
            Some((folder, prefix)) if *folder == parent => {
                !file.disabled && fold(&file.name).starts_with(prefix.as_str())
            }
            _ => self.matches(file),
        }
    }

    /// Whether the scope is the folder `parent`.
    pub fn scoped(&self, parent: Option<&str>) -> bool {
        self.prefix.as_ref().is_some_and(|(f, _)| *f == parent)
    }
}

/// A row of the list (agentui's `FileRow`): the file without its entries,
/// whether they are loaded, where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct FileRow {
    /// The file, its `children` left out.
    pub file: ViewerFile,
    /// A folder whose entries are loaded.
    pub loaded: bool,
    /// How deep, 0 the top.
    pub depth: usize,
    /// Its folder's id; `None` the top.
    pub parent: Option<SharedString>,
    /// A folder open under it.
    pub open: bool,
    /// Its group's heading, said with it.
    pub group: Option<SharedString>,
}

/// agentui's `Row`: a group's heading, a file, or a folder's files coming
/// (or none matching in the scoped one).
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant, reason = "a list's rows: most are files")]
pub enum Row {
    /// A group's heading.
    Heading {
        /// Its label.
        heading: SharedString,
        /// `group:{key}`.
        key: SharedString,
    },
    /// A file or a folder.
    File(FileRow),
    /// A folder's files not loaded yet, or none matching.
    Loading {
        /// The folder's id.
        folder: SharedString,
        /// How deep.
        depth: usize,
        /// None match (the scoped folder): "No matches".
        empty: bool,
    },
}

impl Row {
    /// Its key in a list.
    pub fn key(&self) -> SharedString {
        match self {
            Row::Heading { key, .. } => key.clone(),
            Row::File(r) => r.file.id.clone(),
            Row::Loading { folder, .. } => format!("loading:{folder}").into(),
        }
    }

    /// Its file, if it is one.
    pub fn file(&self) -> Option<&FileRow> {
        match self {
            Row::File(r) => Some(r),
            _ => None,
        }
    }
}

/// A level as shown: sorted, filtered.
pub struct Level<'a> {
    /// The order.
    pub cache: &'a SortCache,
    /// The sort.
    pub sort: Option<FilesSort>,
    /// Who it shows.
    pub matcher: &'a Matcher<'a>,
    /// A flat list's filter: by name alone, no folder kept for what is under it.
    pub flat: bool,
}

impl Level<'_> {
    /// `files` of folder `parent`, as shown (agentui's `level`).
    pub fn of<'f>(&self, files: &'f [ViewerFile], parent: Option<&str>) -> Vec<&'f ViewerFile> {
        let ordered: Vec<&ViewerFile> = match self.cache.order(files, self.sort) {
            Some(order) => order.iter().map(|&i| &files[i]).collect(),
            None => files.iter().collect(),
        };
        let m = self.matcher;
        if m.term.is_empty() && !m.scoped(parent) {
            return ordered;
        }
        ordered
            .into_iter()
            .filter(|f| {
                if self.flat && !m.term.is_empty() {
                    fold(&f.name).contains(&m.term)
                } else {
                    m.shown(f, parent)
                }
            })
            .collect()
    }
}

/// Makes a file's row: the file, its depth, its folder, its group.
type MakeRow<'r> = dyn Fn(&ViewerFile, usize, Option<&str>, Option<SharedString>) -> FileRow + 'r;

/// The rows shown (agentui's `rowsOf`): the open folders' files under
/// them, filtered, sorted; in groups, each under its heading.
pub fn rows_of(
    files: &[ViewerFile],
    groups: Option<&[FilesGroup]>,
    expanded: &HashSet<SharedString>,
    level: &Level<'_>,
) -> Vec<Row> {
    let m = level.matcher;
    // At least the top's rows: a flat level of thousands grows no copies.
    let mut rows = Vec::with_capacity(
        groups.map_or(files.len(), |g| g.iter().map(|g| g.files.len() + 1).sum()),
    );
    let row =
        |file: &ViewerFile, depth: usize, parent: Option<&str>, group: Option<SharedString>| {
            let open = file.directory
                && (expanded.contains(&file.id)
                    || (!m.term.is_empty()
                        && file
                            .children
                            .iter()
                            .flatten()
                            .any(|c| m.shown(c, Some(&file.id)))));
            FileRow {
                file: file.without_children(),
                loaded: file.children.is_some(),
                depth,
                parent: parent.map(|p| SharedString::from(p.to_owned())),
                open,
                group,
            }
        };
    fn walk(
        rows: &mut Vec<Row>,
        files: &[ViewerFile],
        depth: usize,
        parent: Option<&str>,
        level: &Level<'_>,
        row: &MakeRow<'_>,
    ) {
        let start = rows.len();
        for file in level.of(files, parent) {
            let r = row(file, depth, parent, None);
            let open = r.open;
            rows.push(Row::File(r));
            if open {
                under(rows, file, depth, level, row);
            }
        }
        if level.matcher.scoped(parent) && rows.len() == start {
            rows.push(Row::Loading {
                folder: SharedString::from(parent.unwrap_or_default().to_owned()),
                depth,
                empty: true,
            });
        }
    }
    fn under(
        rows: &mut Vec<Row>,
        file: &ViewerFile,
        depth: usize,
        level: &Level<'_>,
        row: &MakeRow<'_>,
    ) {
        match &file.children {
            Some(children) => walk(rows, children, depth + 1, Some(&file.id), level, row),
            None => rows.push(Row::Loading {
                folder: file.id.clone(),
                depth: depth + 1,
                empty: false,
            }),
        }
    }
    let top: Vec<(Option<&FilesGroup>, &ViewerFile)> = match groups {
        None => level
            .of(files, None)
            .into_iter()
            .map(|f| (None, f))
            .collect(),
        Some(groups) => groups
            .iter()
            .flat_map(|g| {
                level
                    .of(&g.files, None)
                    .into_iter()
                    .map(move |f| (Some(g), f))
            })
            .collect(),
    };
    let mut last_group: Option<&SharedString> = None;
    for (group, file) in top {
        if let Some(g) = group
            && last_group != Some(&g.key)
        {
            last_group = Some(&g.key);
            rows.push(Row::Heading {
                heading: g.label.clone(),
                key: format!("group:{}", g.key).into(),
            });
        }
        let r = row(file, 0, None, group.map(|g| g.label.clone()));
        let open = r.open;
        rows.push(Row::File(r));
        if open {
            under(&mut rows, file, 0, level, &row);
        }
    }
    rows
}

/// Where a loaded file is: its folder's id and the indices down to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Its folder's id; `None` the top.
    pub parent: Option<SharedString>,
    /// The indices from the top down to it.
    pub path: Vec<usize>,
}

/// Each loaded file by its id, with its folder's (agentui's `indexOf`).
pub fn index_of(files: &[ViewerFile]) -> HashMap<SharedString, Place> {
    let mut by_id = HashMap::new();
    fn walk(
        by_id: &mut HashMap<SharedString, Place>,
        level: &[ViewerFile],
        parent: Option<&SharedString>,
        path: &mut Vec<usize>,
    ) {
        for (i, file) in level.iter().enumerate() {
            path.push(i);
            by_id.insert(
                file.id.clone(),
                Place {
                    parent: parent.cloned(),
                    path: path.clone(),
                },
            );
            if let Some(children) = &file.children {
                walk(by_id, children, Some(&file.id), path);
            }
            path.pop();
        }
    }
    walk(&mut by_id, files, None, &mut Vec::new());
    by_id
}

/// The file at `path` (an [`index_of`] place's) under `files`.
pub fn at<'f>(files: &'f [ViewerFile], path: &[usize]) -> Option<&'f ViewerFile> {
    let (&first, rest) = path.split_first()?;
    let mut here = files.get(first)?;
    for &i in rest {
        here = here.children.as_ref()?.get(i)?;
    }
    Some(here)
}

/// What the facts count (agentui's `countOf`): items, changed, bytes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Count {
    /// Files and folders.
    pub items: usize,
    /// Those with a status.
    pub changed: usize,
    /// Their sizes summed.
    pub bytes: f64,
}

/// The count of `files`, and of all under them if `recursive`.
pub fn count_of<'f>(files: impl IntoIterator<Item = &'f ViewerFile>, recursive: bool) -> Count {
    let mut count = Count::default();
    fn walk<'f>(
        count: &mut Count,
        level: impl IntoIterator<Item = &'f ViewerFile>,
        recursive: bool,
    ) {
        for file in level {
            count.items += 1;
            if file.status.is_some() {
                count.changed += 1;
            }
            count.bytes += file.size.unwrap_or(0.0);
            if recursive && let Some(children) = &file.children {
                walk(count, children, true);
            }
        }
    }
    walk(&mut count, files, recursive);
    count
}

/// A file's icon by its name's extension (agentui's `typeIcons`), a
/// folder's open or closed.
pub fn file_icon(file: &ViewerFile, open: bool) -> IconName {
    if file.directory {
        return if open {
            IconName::FolderOpen
        } else {
            IconName::Folder01
        };
    }
    let name = file.name.to_lowercase();
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let has = |list: &[&str]| list.contains(&ext);
    if has(&[
        "png", "jpg", "jpeg", "gif", "webp", "avif", "svg", "bmp", "ico", "heic",
    ]) {
        IconName::Image01
    } else if has(&["mp4", "webm", "mov", "mkv", "avi", "m4v"]) {
        IconName::Video01
    } else if has(&["mp3", "wav", "ogg", "oga", "flac", "m4a", "aac", "opus"]) {
        IconName::MusicNote01
    } else if ext == "pdf" {
        IconName::Pdf01
    } else if has(&["csv", "tsv", "xls", "xlsx", "ods", "parquet"]) {
        IconName::Csv01
    } else if has(&["zip", "tar", "gz", "tgz", "bz2", "xz", "7z", "rar"]) {
        IconName::FileZip
    } else if has(&[
        "js", "jsx", "ts", "tsx", "cjs", "cts", "mjs", "mts", "cjsx", "mjsx", "ctsx", "mtsx", "py",
        "rb", "go", "rs", "java", "kt", "swift", "c", "cc", "cpp", "h", "hpp", "cs", "php", "sh",
        "zsh", "bash", "css", "scss", "html", "htm", "vue", "svelte", "sql", "yml", "yaml", "toml",
        "json", "xml", "lua",
    ]) {
        IconName::FileScript
    } else {
        IconName::File01
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<ViewerFile> {
        vec![
            ViewerFile {
                modified: Some(3.0),
                ..ViewerFile::file("a10", "file10.txt")
            },
            ViewerFile::folder(
                "src",
                "src",
                Some(vec![
                    ViewerFile {
                        size: Some(10.0),
                        status: Some("M".into()),
                        ..ViewerFile::file("src/main.rs", "main.rs")
                    },
                    ViewerFile::folder("src/ui", "ui", None),
                ]),
            ),
            ViewerFile {
                modified: Some(5.0),
                size: Some(2048.0),
                ..ViewerFile::file("a2", "file2.txt")
            },
            ViewerFile::folder("docs", "Docs", Some(vec![])),
        ]
    }

    fn names(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|r| match r {
                Row::Heading { heading, .. } => format!("# {heading}"),
                Row::File(f) => format!("{}{}", "  ".repeat(f.depth), f.file.name),
                Row::Loading { folder, empty, .. } => {
                    format!("{} {folder}", if *empty { "none" } else { "loading" })
                }
            })
            .collect()
    }

    #[test]
    fn names_collate_by_lower_case_and_number_values() {
        let mut names = vec![
            "file-10.txt",
            "File-9.txt",
            "file-009b",
            "Ärger",
            "apple",
            "Zeta",
            "a2",
            "a02",
            "a",
        ];
        names.sort_by(|a, b| collate(a, b));
        assert_eq!(
            names,
            [
                "a",
                "a02",
                "a2",
                "apple",
                "File-9.txt",
                "file-009b",
                "file-10.txt",
                "Zeta",
                "Ärger"
            ]
        );
        assert_eq!(collate("é1", "É1"), "é1".cmp("É1"));
    }

    #[test]
    fn folders_first_names_by_their_numbers_and_the_sorts() {
        let files = tree();
        let by = |by, descending| {
            sorted(&files, FilesSort { by, descending })
                .into_iter()
                .map(|i| files[i].name.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            by(SortBy::Name, false),
            ["Docs", "src", "file2.txt", "file10.txt"]
        );
        assert_eq!(
            by(SortBy::Name, true),
            ["src", "Docs", "file10.txt", "file2.txt"]
        );
        assert_eq!(
            by(SortBy::Modified, true),
            ["Docs", "src", "file2.txt", "file10.txt"]
        );
        assert_eq!(
            by(SortBy::Size, false),
            ["Docs", "src", "file10.txt", "file2.txt"]
        );
    }

    #[test]
    fn rows_open_folders_under_them_and_filter_by_name() {
        let files = tree();
        let cache = SortCache::default();
        let m = Matcher::new("", None);
        let level = Level {
            cache: &cache,
            sort: Some(FilesSort::default()),
            matcher: &m,
            flat: false,
        };
        let open: HashSet<SharedString> = ["src".into(), "src/ui".into()].into();
        assert_eq!(
            names(&rows_of(&files, None, &open, &level)),
            [
                "Docs",
                "src",
                "  ui",
                "loading src/ui",
                "  main.rs",
                "file2.txt",
                "file10.txt"
            ]
        );
        // Filtered: a folder with a match under it opens, the rest go.
        let m = Matcher::new(" MAIN ", None);
        let level = Level {
            matcher: &m,
            ..level
        };
        assert_eq!(
            names(&rows_of(&files, None, &HashSet::new(), &level)),
            ["src", "  main.rs"]
        );
        // A scoped prefix filters its folder alone; none: "No matches".
        let scope = LevelFilter {
            folder: Some("src".into()),
            prefix: "zz".into(),
        };
        let m = Matcher::new("", Some(&scope));
        let level = Level {
            matcher: &m,
            ..level
        };
        assert_eq!(
            names(&rows_of(&files, None, &open, &level)),
            ["Docs", "src", "none src", "file2.txt", "file10.txt"]
        );
    }

    #[test]
    fn groups_head_their_files_and_an_empty_group_is_left_out() {
        let cache = SortCache::default();
        let m = Matcher::new("", None);
        let level = Level {
            cache: &cache,
            sort: None,
            matcher: &m,
            flat: false,
        };
        let groups = vec![
            FilesGroup {
                key: "images".into(),
                label: "Images".into(),
                files: vec![ViewerFile::file("a.png", "a.png")],
            },
            FilesGroup {
                key: "none".into(),
                label: "None".into(),
                files: vec![],
            },
            FilesGroup {
                key: "docs".into(),
                label: "Documents".into(),
                files: vec![ViewerFile::file("b.pdf", "b.pdf")],
            },
        ];
        let rows = rows_of(&[], Some(&groups), &HashSet::new(), &level);
        assert_eq!(names(&rows), ["# Images", "a.png", "# Documents", "b.pdf"]);
        assert_eq!(rows[1].file().unwrap().group.as_deref(), Some("Images"));
    }

    #[test]
    fn index_counts_icons_and_short_forms() {
        let files = tree();
        let index = index_of(&files);
        let main = &index["src/main.rs"];
        assert_eq!(main.parent.as_deref(), Some("src"));
        assert_eq!(at(&files, &main.path).unwrap().name, "main.rs");
        let all = count_of(&files, true);
        assert_eq!((all.items, all.changed, all.bytes), (6, 1, 2058.0));
        assert_eq!(count_of(&files, false).items, 4);
        assert_eq!(
            file_icon(&ViewerFile::file("x", "a.PNG"), false),
            IconName::Image01
        );
        assert_eq!(
            file_icon(&ViewerFile::file("x", "a.tsx"), false),
            IconName::FileScript
        );
        assert_eq!(file_icon(&files[1], true), IconName::FolderOpen);
        assert_eq!(format_bytes(512.0), "512 B");
        assert_eq!(format_bytes(1536.0), "1.5 KB");
        assert_eq!(format_bytes(200.0 * 1024.0 * 1024.0), "200 MB");
        let h = 3_600_000.0;
        assert_eq!(format_age(0.0, 30_000.0), "now");
        assert_eq!(format_age(0.0, 5.0 * h), "5h");
        assert_eq!(format_age(0.0, 50.0 * 24.0 * h), "1mo");
        let l = FilesViewerLabels::default();
        assert_eq!((l.items)(1.0), "1 item");
        assert_eq!((l.results_of)(2.0, 14.0), "2 of 14 items");
        assert_eq!((l.status)("M"), "modified");
    }
}

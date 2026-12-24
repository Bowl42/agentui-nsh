//! FolderPicker and FolderPickerPanel: agentui's
//! `src/components/folder-picker.tsx`, written by hand (tools/tsx2rs
//!, "FolderPicker"): a folder to choose from the app's tree,
//! a path steering it with inline completion, the app's places, a new
//! folder made in place, the app's note on the picked one, and Choose; in a
//! dialog, or a page over the window on a touch-first screen.
//!
//! agentui browses the folders with its `FilesViewer` (columns or a list),
//! embedded directly here. The path field and New folder stand above and below
//! it. The app's loads, its folder making and its checks are events answered
//! by the ref (`loaded`, `created`, `createFailed`) and a flag (`choosable`),
//! as nsh's events are one way.
// tsx2rs-override: src/components/folder-picker.tsx#FolderPicker
// source-sha256: 230a6878d92505f12eda3399b75bd6e7c3cb18fd5e45a6dede793bb1fd9f4766
// source-rev: 00d0a93

use std::{cmp::Ordering, collections::HashSet, time::Duration};

use nsh_core::{LineHeight, LiveRegion, keymap::When, prelude::*};

use crate::{
    components::{
        cover_page::{
            cover_page, cover_page_action, cover_page_back, cover_page_body, cover_page_header,
            cover_page_title,
        },
        files_viewer::{FilesCount, FilesOpenOn, FilesViewerEvent, files_viewer},
        viewer::{ViewerPathSegment, viewer_status_button},
    },
    func::Func,
    platform::is_desktop,
    theme::{color, number},
    ui::{
        button::{ButtonVariant, button},
        dialog::{DialogSize, dialog, dialog_description, dialog_header, dialog_title},
        icon::{IconName, IconTone, glyph_stroked},
    },
    viewers::{
        file::FileList,
        files::{FilesView, FilesViewerLabels, LevelFilter},
    },
};

pub use crate::viewers::ViewerFile;

/// Whether a folder can be chosen (Rust's `canChoose`).
pub type CanChoose = Func<dyn Fn(&ViewerFile) -> bool>;
/// A folder's path as the app writes it.
pub type PathOf = Func<dyn Fn(&ViewerFile) -> SharedString>;

/// The browser's views (agentui's `PickerView`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FolderPickerView {
    /// Columns, a folder's entries beside its parent's (default).
    #[default]
    Columns,
    /// A list, folders opening in place.
    List,
}

/// What becomes of files among the folders (agentui's `files`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum FolderPickerFiles {
    /// Left out (default).
    #[default]
    Hidden,
    /// Shown dimmed for context, not choosable.
    Dimmed,
}

/// A starting point of the app's: Home, Recent, a machine's disk (agentui's
/// `FolderPickerPlace`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FolderPickerPlace {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub name: SharedString,
    /// Its icon, before the name (agentui's `icon` node).
    #[prop(skip_none)]
    pub icon: Option<IconName>,
}

/// The level a typed name filters (agentui's FilesViewer `levelFilter`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FolderPickerLevelFilter {
    /// The folder whose entries are filtered; none, the listed folder's.
    pub folder: Option<SharedString>,
    /// What their names start with.
    pub prefix: SharedString,
}

/// What the app's browser shows (agentui's props of its `FilesViewer`),
/// told by `ListingChange` as it changes.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct FolderPickerListing {
    /// A phone's single level, opened by a press (agentui's `useIsMobile`):
    /// a list of `folder`'s entries; else the whole tree from the top, in
    /// `view`.
    pub mobile: bool,
    /// The folder whose entries are listed: the top on a larger screen,
    /// the folder shown on a phone.
    pub folder: SharedString,
    /// The view (a phone: the list).
    pub view: FolderPickerView,
    /// Files left out, or listed dimmed and disabled
    /// ([`folder_entries`]).
    pub files: FolderPickerFiles,
    /// The entry selected in the browser.
    pub selected: Option<SharedString>,
    /// The level the typed name filters, and by what.
    pub level_filter: Option<FolderPickerLevelFilter>,
    /// The level being picked in, which the count is of (a larger screen;
    /// none, the top's).
    pub count_folder: Option<SharedString>,
    /// A phone's folder is loading.
    pub loading: bool,
    /// The folders open in the list.
    pub expanded: Vec<SharedString>,
    /// The folder the panel is at: the picked one, else the top.
    pub target: SharedString,
    /// The folder Choose takes (none while a typed name names none): the
    /// app answers whether it can be chosen with `choosable`.
    pub picked: Option<SharedString>,
}

/// agentui's `FolderPickerLabels`: its words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FolderPickerLabels {
    /// The dialog's title, and the panel's name (`"Choose a folder"`).
    #[prop(default = FolderPickerLabels::default().title)]
    pub title: SharedString,
    /// Choose (`"Choose"`).
    #[prop(default = FolderPickerLabels::default().choose)]
    pub choose: SharedString,
    /// Cancel (`"Cancel"`).
    #[prop(default = FolderPickerLabels::default().cancel)]
    pub cancel: SharedString,
    /// New folder (`"New folder"`).
    #[prop(default = FolderPickerLabels::default().new_folder)]
    pub new_folder: SharedString,
    /// The new folder's name field (`"Folder name"`).
    #[prop(default = FolderPickerLabels::default().folder_name)]
    pub folder_name: SharedString,
    /// The path field's name (`"Path"`).
    #[prop(default = FolderPickerLabels::default().path)]
    pub path: SharedString,
    /// In the path field while it is empty (`"Type a path"`).
    #[prop(default = FolderPickerLabels::default().path_placeholder)]
    pub path_placeholder: SharedString,
    /// The places' name (`"Places"`).
    #[prop(default = FolderPickerLabels::default().places)]
    pub places: SharedString,
    /// While the top folder loads (`"Loading…"`).
    #[prop(default = FolderPickerLabels::default().loading)]
    pub loading: SharedString,
    /// A folder with no folders (`"No folders"`), for the browser.
    #[prop(default = FolderPickerLabels::default().empty)]
    pub empty: SharedString,
    /// A folder not made, where the app gave no reason.
    #[prop(default = FolderPickerLabels::default().create_failed)]
    pub create_failed: SharedString,
    /// Said when the folder to choose changes (`"Picked ~/code"`).
    #[prop(default = FolderPickerLabels::default().picked)]
    pub picked: Func<dyn Fn(SharedString) -> SharedString>,
}

impl Default for FolderPickerLabels {
    fn default() -> Self {
        Self {
            title: "Choose a folder".into(),
            choose: "Choose".into(),
            cancel: "Cancel".into(),
            new_folder: "New folder".into(),
            folder_name: "Folder name".into(),
            path: "Path".into(),
            path_placeholder: "Type a path".into(),
            places: "Places".into(),
            loading: "Loading…".into(),
            empty: "No folders".into(),
            create_failed: "Could not create the folder".into(),
            picked: Func(std::rc::Rc::new(|path: SharedString| {
                format!("Picked {path}").into()
            })),
        }
    }
}

/// The props of [`FolderPickerPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FolderPickerPanelProps {
    /// The folder shown, its tree in `children` (absent while loading).
    pub folder: Prop<ViewerFile>,
    /// The folder picked in it, by id; none: `folder` is.
    pub selected: Prop<Option<SharedString>>,
    /// The folders open in the list (controlled; `defaultExpanded` without it).
    pub expanded: Prop<Option<Vec<SharedString>>>,
    /// The folders open in the list at first.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// Files left out, or shown dimmed for context.
    #[prop(default)]
    pub files: Prop<FolderPickerFiles>,
    /// The view (controlled; `defaultView` without it); a phone has the list.
    pub view: Prop<Option<FolderPickerView>>,
    /// The view at first.
    #[prop(default)]
    pub default_view: Prop<FolderPickerView>,
    /// The app's starting points: beside the browser, or a select on a phone.
    #[prop(default)]
    pub places: Prop<Vec<FolderPickerPlace>>,
    /// The place the folder is of.
    pub place: Prop<Option<SharedString>>,
    /// New folder is offered (agentui's `onCreateFolder` given): it asks by
    /// `CreateFolder`, answered by the ref's `created` or `createFailed`.
    #[prop(default)]
    pub creates_folder: Prop<bool>,
    /// The app's note on the folder to choose, e.g. "Not a git repository".
    pub status: Prop<Option<SharedString>>,
    /// Whether the picked folder (`ListingChange`'s `picked`) can be
    /// chosen; Choose is disabled when not (agentui's `canChoose`, answered).
    #[prop(default = true)]
    pub choosable: Prop<bool>,
    /// Whether a folder can be chosen (agentui's `canChoose`; Rust's, TSX
    /// answers by `choosable`).
    pub can_choose: Prop<Option<CanChoose>>,
    /// A folder's path in the path field (agentui's `pathOf`; Rust's): its
    /// id by default.
    pub path_of: Prop<Option<PathOf>>,
    /// A Cancel button before Choose (agentui's `onCancel` given).
    #[prop(default)]
    pub cancels: Prop<bool>,
    /// The path field focused as it is shown (not on a touch-first screen).
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<FolderPickerLabels>,
}

/// The props of [`FolderPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FolderPickerProps {
    /// Open; the app closes it (`OpenChange`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Its title (default the labels' `title`).
    pub title: Prop<Option<SharedString>>,
    /// A line under the title.
    pub description: Prop<Option<SharedString>>,
    /// The on-screen keyboard's height in points (port-only; unset, nsh's
    /// `keyboard_height()`): a page ends at its top.
    pub keyboard: Prop<Option<f32>>,
    /// The folder shown, its tree in `children` (absent while loading).
    pub folder: Prop<ViewerFile>,
    /// The folder picked in it, by id; none: `folder` is.
    pub selected: Prop<Option<SharedString>>,
    /// The folders open in the list (controlled; `defaultExpanded` without it).
    pub expanded: Prop<Option<Vec<SharedString>>>,
    /// The folders open in the list at first.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// Files left out, or shown dimmed for context.
    #[prop(default)]
    pub files: Prop<FolderPickerFiles>,
    /// The view (controlled; `defaultView` without it); a phone has the list.
    pub view: Prop<Option<FolderPickerView>>,
    /// The view at first.
    #[prop(default)]
    pub default_view: Prop<FolderPickerView>,
    /// The app's starting points: beside the browser, or a select on a phone.
    #[prop(default)]
    pub places: Prop<Vec<FolderPickerPlace>>,
    /// The place the folder is of.
    pub place: Prop<Option<SharedString>>,
    /// New folder is offered (agentui's `onCreateFolder` given).
    #[prop(default)]
    pub creates_folder: Prop<bool>,
    /// The app's note on the folder to choose.
    pub status: Prop<Option<SharedString>>,
    /// Whether the picked folder can be chosen (agentui's `canChoose`, answered).
    #[prop(default = true)]
    pub choosable: Prop<bool>,
    /// Whether a folder can be chosen (agentui's `canChoose`; Rust's).
    pub can_choose: Prop<Option<CanChoose>>,
    /// A folder's path in the path field (agentui's `pathOf`; Rust's).
    pub path_of: Prop<Option<PathOf>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<FolderPickerLabels>,
}

/// The events of a [`FolderPickerPanel`] and a [`FolderPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FolderPickerEvent {
    /// A folder is picked (`onSelect`): the app sets `selected`.
    #[args(folder)]
    Select(ViewerFile),
    /// Choose, or Ctrl or Cmd with Return: the picked folder (`onChoose`).
    #[args(folder)]
    Choose(ViewerFile),
    /// Return in the path field, or the typed folder part changed: the app
    /// goes there (`onNavigate`).
    #[args(path)]
    Navigate(SharedString),
    /// A place was pressed (`onPlaceChange`).
    #[args(id)]
    PlaceChange(SharedString),
    /// New folder's name, to make in `parent` (`onCreateFolder`); answer by
    /// the ref's `created` or `createFailed`.
    CreateFolder {
        /// The folder to make it in.
        parent: ViewerFile,
        /// Its name.
        name: SharedString,
    },
    /// A folder without `children` is shown, or about to be: the app loads
    /// it into the tree (`onLoad`), and may tell the ref `loaded` when done.
    #[args(folder)]
    Load(ViewerFile),
    /// A load asked for is no longer wanted (agentui's aborted signal).
    #[args(id)]
    AbortLoad(SharedString),
    /// The folders open in the list changed (`onExpandedChange`).
    ExpandedChange {
        /// The folders open now.
        expanded: Vec<SharedString>,
        /// The folder opened or closed.
        folder: ViewerFile,
    },
    /// The browser's view changed (`onViewChange`).
    #[args(view)]
    ViewChange(FolderPickerView),
    /// What the browser shows changed (port-only: agentui's props of its
    /// `FilesViewer`).
    #[args(listing)]
    ListingChange(FolderPickerListing),
    /// Cancel (a panel's, `onCancel`).
    Cancel,
    /// The dialog asks to open or close (a picker's, `onOpenChange`).
    #[args(open)]
    OpenChange(bool),
}

/// The props both components share.
#[derive(Clone, Copy)]
struct P {
    folder: Prop<ViewerFile>,
    selected: Prop<Option<SharedString>>,
    expanded: Prop<Option<Vec<SharedString>>>,
    default_expanded: Prop<Vec<SharedString>>,
    files: Prop<FolderPickerFiles>,
    view: Prop<Option<FolderPickerView>>,
    default_view: Prop<FolderPickerView>,
    places: Prop<Vec<FolderPickerPlace>>,
    place: Prop<Option<SharedString>>,
    creates_folder: Prop<bool>,
    status: Prop<Option<SharedString>>,
    choosable: Prop<bool>,
    can_choose: Prop<Option<CanChoose>>,
    path_of: Prop<Option<PathOf>>,
    labels: Prop<FolderPickerLabels>,
}

/// The path field's state (agentui's `pathState`).
#[derive(Debug, Clone, PartialEq, Default)]
struct PathState {
    target: SharedString,
    path: SharedString,
    text: SharedString,
    steering: bool,
    suppressed: bool,
    choice: usize,
}

/// What the path field's text says (agentui's derivations of it).
#[derive(Debug, Clone, PartialEq, Default)]
struct Typed {
    typed: SharedString,
    /// The folder part (`directory(typed)`).
    dir: Option<SharedString>,
    /// After the last slash.
    segment: SharedString,
    /// The folder the folder part names, among the top and the picked
    /// one's way.
    base: Option<SharedString>,
    /// The base's folders whose names start with the segment, by name.
    matches: Vec<(SharedString, SharedString)>,
    /// The match completed (`matches[choice]`): id and name.
    matched: Option<(SharedString, SharedString)>,
    /// The completion after the typed text.
    tail: SharedString,
}

/// The panel's state, shared by its parts and its ref.
#[derive(Clone, Copy)]
struct St {
    p: P,
    cx: Scope<FolderPickerEvent>,
    owner: Owner,
    mobile: Memo<bool>,
    touch: bool,
    /// In the picker's dialog or page: Cancel closes it.
    in_dialog: bool,
    /// The folders on the way to the picked one, it last (ids).
    chain: Memo<Vec<SharedString>>,
    target: Memo<SharedString>,
    target_path: Memo<SharedString>,
    highlight: Signal<(SharedString, Option<SharedString>)>,
    own_expanded: Signal<Vec<SharedString>>,
    own_view: Signal<FolderPickerView>,
    active_view: Memo<FolderPickerView>,
    shown: Memo<Vec<SharedString>>,
    intent: Signal<Option<SharedString>>,
    hover: Stored<Option<Spawned<()>>>,
    loads: Stored<HashSet<SharedString>>,
    path: Signal<PathState>,
    typed: Memo<Typed>,
    announcement: Signal<SharedString>,
    creating: Signal<Option<SharedString>>,
    name: Signal<SharedString>,
    error: Signal<Option<SharedString>>,
    pending: Signal<bool>,
    field: ElementRef,
    field_focused: Signal<bool>,
    /// The folder the path field named as it lost the focus, until the app
    /// picks it (agentui's `onSelect` there is in place before a press
    /// that took the focus chooses).
    left_on: Signal<Option<SharedString>>,
    name_field: ElementRef,
    create_button: ElementRef,
}

/// A folder's entries as a folder picker lists them (agentui's
/// `folderEntries`): folders, and with [`FolderPickerFiles::Dimmed`] files
/// too, disabled; down the loaded tree.
pub fn folder_entries(entries: &[ViewerFile], files: FolderPickerFiles) -> Vec<ViewerFile> {
    entries
        .iter()
        .filter(|e| files == FolderPickerFiles::Dimmed || e.directory)
        .map(|e| ViewerFile {
            disabled: e.disabled || !e.directory,
            children: e.children.as_deref().map(|c| folder_entries(c, files)),
            ..e.without_children()
        })
        .collect()
}

/// agentui's `directory(text)`: the folder part of a typed path.
fn directory(text: &str) -> Option<SharedString> {
    match text.rfind('/') {
        None => None,
        Some(0) => Some("/".into()),
        Some(i) => Some(text[..i].to_owned().into()),
    }
}

/// Folded for matching (agentui's `normalize("NFKC").toLowerCase()`).
fn fold(text: &str) -> String {
    use icu_normalizer::ComposingNormalizerBorrowed;
    ComposingNormalizerBorrowed::new_nfkc()
        .normalize(text)
        .to_lowercase()
}

/// Names in order as `Intl.Collator(undefined, { numeric: true })` puts
/// them: letters by their lower case, digits by their value.
fn collate(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut m = String::new();
                while let Some(c) = x.peek().copied().filter(char::is_ascii_digit) {
                    m.push(c);
                    x.next();
                }
                let mut n = String::new();
                while let Some(d) = y.peek().copied().filter(char::is_ascii_digit) {
                    n.push(d);
                    y.next();
                }
                let (m, n) = (m.trim_start_matches('0'), n.trim_start_matches('0'));
                let o = m.len().cmp(&n.len()).then_with(|| m.cmp(n));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// The length of `text` in UTF-16 units (an input's selection's).
fn utf16(text: &str) -> u32 {
    text.encode_utf16().count() as u32
}

impl St {
    fn new(p: P, cx: Scope<FolderPickerEvent>, in_dialog: bool) -> Self {
        let mobile = computed(|| window().width.0 < 640.0);
        let chain = computed(move || {
            let selected = p.selected.get();
            p.folder.with(|f| {
                let Some(id) = selected else {
                    return Vec::new();
                };
                let Some(path) = f.path_to(&id) else {
                    return Vec::new();
                };
                let mut here = f;
                path.iter()
                    .map(|&i| {
                        here = &here.children.as_ref().expect("a folder on the way")[i];
                        here.id.clone()
                    })
                    .collect()
            })
        });
        let target = computed(move || {
            chain
                .with(|c| c.last().cloned())
                .unwrap_or_else(|| p.folder.with(|f| f.id.clone()))
        });
        let path_of = move |f: &ViewerFile| match p.path_of.get() {
            Some(of) => of(f),
            None => f.id.clone(),
        };
        let target_path = computed(move || {
            let t = target.get();
            p.folder
                .with(|f| f.find_folder(&t).map(path_of))
                .unwrap_or(t)
        });
        let own_expanded = signal(untracked(|| p.default_expanded.get()));
        let own_view = signal(untracked(|| p.default_view.get()));
        let active_view = computed(move || {
            if mobile.get() {
                FolderPickerView::List
            } else {
                p.view.get().unwrap_or_else(|| own_view.get())
            }
        });
        let opened = move || p.expanded.get().unwrap_or_else(|| own_expanded.get());
        // The folders whose entries are shown: the columns on the way to the
        // picked one, or the list's open folders whose folders are open too.
        let shown = computed(move || {
            let mobile = mobile.get();
            let mut shown = Vec::new();
            if mobile || active_view.get() == FolderPickerView::Columns {
                shown = chain.get();
            } else {
                let opened = opened();
                fn walk(
                    entries: &[ViewerFile],
                    opened: &[SharedString],
                    shown: &mut Vec<SharedString>,
                ) {
                    for e in entries {
                        if e.directory && opened.contains(&e.id) {
                            shown.push(e.id.clone());
                            walk(e.children.as_deref().unwrap_or(&[]), opened, shown);
                        }
                    }
                }
                p.folder
                    .with(|f| walk(f.children.as_deref().unwrap_or(&[]), &opened, &mut shown));
            }
            if mobile {
                let t = target.get();
                if !shown.contains(&t) {
                    shown.push(t);
                }
            }
            shown
        });
        let start = untracked(|| target_path.get());
        let path = signal(PathState {
            target: untracked(|| target.get()),
            path: start.clone(),
            text: start,
            ..PathState::default()
        });
        let typed = computed(move || {
            let st = path.get();
            let target_path = target_path.get();
            let typed = if st.steering || (st.target == target.get() && st.path == target_path) {
                st.text.clone()
            } else {
                target_path
            };
            let slash = typed.rfind('/');
            let dir = directory(&typed);
            let segment: SharedString = match slash {
                Some(i) => typed[i + 1..].to_owned().into(),
                None => typed.clone(),
            };
            let chain = chain.get();
            let (base, mut candidates) = p.folder.with(|f| {
                let mut way = vec![f];
                for id in &chain {
                    if let Some(e) = f.find_folder(id) {
                        way.push(e);
                    }
                }
                let base = way.into_iter().rev().find(|e| Some(path_of(e)) == dir);
                let candidates: Vec<(SharedString, SharedString)> = base
                    .and_then(|b| b.children.as_ref())
                    .into_iter()
                    .flatten()
                    .filter(|e| e.directory && !e.disabled)
                    .map(|e| (e.id.clone(), e.name.clone()))
                    .collect();
                (base.map(|b| b.id.clone()), candidates)
            });
            candidates.sort_by(|a, b| collate(&a.1, &b.1));
            let matches: Vec<_> = if segment.is_empty() {
                Vec::new()
            } else {
                let prefix = fold(&segment);
                candidates
                    .into_iter()
                    .filter(|e| fold(&e.1).starts_with(&prefix))
                    .collect()
            };
            let matched = (!matches.is_empty()).then(|| matches[st.choice % matches.len()].clone());
            let tail: SharedString = match &matched {
                Some((_, name)) if st.steering && !st.suppressed => name
                    .chars()
                    .skip(segment.chars().count())
                    .collect::<String>()
                    .into(),
                _ => SharedString::default(),
            };
            Typed {
                typed,
                dir,
                segment,
                base,
                matches,
                matched,
                tail,
            }
        });
        St {
            p,
            cx,
            owner: Owner::current(),
            mobile,
            touch: !is_desktop(),
            in_dialog,
            chain,
            target,
            target_path,
            highlight: signal((untracked(|| target.get()), None)),
            own_expanded,
            own_view,
            active_view,
            shown,
            intent: signal(None),
            hover: stored(None),
            loads: stored(HashSet::new()),
            path,
            typed,
            announcement: signal(SharedString::default()),
            creating: signal(None),
            name: signal(SharedString::default()),
            error: signal(None),
            pending: signal(false),
            field: element_ref(),
            field_focused: signal(false),
            left_on: signal(None),
            name_field: element_ref(),
            create_button: element_ref(),
        }
    }

    /// Its opening's panel is still there (a closed one's state is gone).
    fn alive(self) -> bool {
        self.loads.try_with(|_| ()).is_some()
    }

    fn labels(self) -> FolderPickerLabels {
        self.p.labels.get()
    }

    fn folder_of(self, id: &str) -> Option<ViewerFile> {
        self.p
            .folder
            .with_untracked(|f| f.find_folder(id).map(ViewerFile::without_children))
    }

    fn emit_select(self, id: &str) {
        if let Some(f) = self.folder_of(id) {
            self.cx.emit(FolderPickerEvent::Select(f));
        }
    }

    fn opened(self) -> Vec<SharedString> {
        self.p
            .expanded
            .get()
            .unwrap_or_else(|| self.own_expanded.get())
    }

    /// agentui's `goIn`: a phone's folder opened.
    fn go_in(self, id: &str) {
        let ok = self
            .p
            .folder
            .with_untracked(|f| f.find(id).is_some_and(|e| e.directory && !e.disabled));
        if !ok {
            return;
        }
        self.highlight.set((id.to_owned().into(), None));
        self.emit_select(id);
    }

    /// agentui's `goUp`: a phone's folder above, the one left highlighted.
    fn go_up(self) {
        let target = self.target.get_untracked();
        let root = self.p.folder.with_untracked(|f| f.id.clone());
        if target == root {
            return;
        }
        let chain = self.chain.get_untracked();
        let parent = chain
            .len()
            .checked_sub(2)
            .map_or(root, |i| chain[i].clone());
        self.highlight.set((parent.clone(), Some(target)));
        self.emit_select(&parent);
    }

    /// The browser's `onSelect`.
    fn select(self, id: &str) {
        let (directory, enabled, loaded) = self.p.folder.with_untracked(|f| {
            f.find(id).map_or((false, false, false), |e| {
                (e.directory, !e.disabled, e.children.is_some())
            })
        });
        if !directory || !enabled {
            return;
        }
        if self.mobile.get_untracked() {
            let target = self.target.get_untracked();
            // Gone in or up, the folder is the app's to show: what the
            // browser says of the folder still listed is not the reader's
            // (agentui's move and its highlight are one render).
            if self.highlight.with_untracked(|h| h.0 != target) {
                return;
            }
            self.highlight.set((target, Some(id.to_owned().into())));
            return;
        }
        if self.active_view.get_untracked() == FolderPickerView::List && !loaded {
            let shown = self.shown.get_untracked();
            if !shown.iter().any(|s| s == id) {
                self.intent.set(Some(id.to_owned().into()));
            }
        }
        self.emit_select(id);
    }

    /// A pointer resting on a folder (agentui's pointer enter, 150 ms):
    /// it is loaded ahead of being shown. `None`: the pointer left.
    fn intend(self, id: Option<&str>) {
        if let Some(t) = self.hover.replace(None) {
            t.cancel();
        }
        let Some(id) = id else {
            return;
        };
        let wanted = self.p.folder.with_untracked(|f| {
            f.find(id)
                .is_some_and(|e| e.directory && !e.disabled && e.children.is_none())
        });
        if !wanted {
            return;
        }
        let id: SharedString = id.to_owned().into();
        let intent = self.intent;
        let timer = self
            .owner
            .run(|| set_timeout(Duration::from_millis(150), move || intent.set(Some(id))));
        self.hover.replace(Some(timer));
    }

    fn edit_path(self, text: SharedString, suppressed: bool) {
        let dir = self.typed.get_untracked().dir;
        let next = directory(&text);
        self.left_on.set(None);
        self.path.set(PathState {
            target: self.target.get_untracked(),
            path: self.target_path.get_untracked(),
            text,
            steering: true,
            suppressed,
            choice: 0,
        });
        if let Some(next) = next
            && Some(&next) != dir.as_ref()
        {
            self.cx.emit(FolderPickerEvent::Navigate(next));
        }
    }

    fn restore_path(self) {
        let target_path = self.target_path.get_untracked();
        self.path.set(PathState {
            target: self.target.get_untracked(),
            path: target_path.clone(),
            text: target_path,
            ..PathState::default()
        });
    }

    /// The folder Choose takes: while a name is typed, the one it names
    /// (none where no folder there has that name); else the target.
    fn picked(self) -> Option<SharedString> {
        let st = self.path.get();
        let t = self.typed.get();
        if st.steering && !t.segment.is_empty() {
            t.matched.map(|m| m.0)
        } else {
            Some(self.left_on.get().unwrap_or_else(|| self.target.get()))
        }
    }

    fn enabled(self) -> bool {
        let Some(picked) = self.picked() else {
            return false;
        };
        if !self.p.choosable.get() {
            return false;
        }
        match self.p.can_choose.get() {
            Some(can) => self
                .p
                .folder
                .with(|f| f.find_folder(&picked).is_none_or(|e| (*can)(e))),
            None => true,
        }
    }

    fn choose(self) {
        if !untracked(|| self.enabled()) {
            return;
        }
        if let Some(id) = untracked(|| self.picked())
            && let Some(f) = self.folder_of(&id)
        {
            self.cx.emit(FolderPickerEvent::Choose(f));
        }
    }

    fn after(self, f: impl FnOnce() + 'static) {
        self.owner.run(|| after_answer(f));
    }

    fn close_create(self) {
        self.creating.set(None);
        let button = self.create_button;
        self.after(move || button.focus());
    }

    fn create(self) {
        let name = self.name.get_untracked();
        let name = name.trim();
        let Some(parent) = self.creating.get_untracked() else {
            return;
        };
        if !self.p.creates_folder.get_untracked() || name.is_empty() || self.pending.get_untracked()
        {
            return;
        }
        let Some(parent) = self.folder_of(&parent) else {
            return;
        };
        self.pending.set(true);
        self.cx.emit(FolderPickerEvent::CreateFolder {
            parent,
            name: name.to_owned().into(),
        });
    }

    fn listing(self) -> FolderPickerListing {
        let mobile = self.mobile.get();
        let st = self.path.get();
        let t = self.typed.get();
        let target = self.target.get();
        let root = self.p.folder.with(|f| f.id.clone());
        let steering_base = st.steering.then(|| t.base.clone()).flatten();
        let level_filter = match &steering_base {
            Some(base) if !t.segment.is_empty() => {
                if mobile {
                    (*base == target).then(|| FolderPickerLevelFilter {
                        folder: None,
                        prefix: t.segment.clone(),
                    })
                } else {
                    Some(FolderPickerLevelFilter {
                        folder: (*base != root).then(|| base.clone()),
                        prefix: t.segment.clone(),
                    })
                }
            }
            _ => None,
        };
        let count_folder = if mobile {
            None
        } else {
            match &steering_base {
                Some(base) => (*base != root).then(|| base.clone()),
                None => {
                    let chain = self.chain.get();
                    chain.len().checked_sub(2).map(|i| chain[i].clone())
                }
            }
        };
        let selected = if mobile {
            if st.steering && steering_base.as_ref() == Some(&target) {
                t.matched.as_ref().map(|m| m.0.clone())
            } else {
                let (at, id) = self.highlight.get();
                if at == target { id } else { None }
            }
        } else {
            self.p.selected.get()
        };
        let loading = mobile
            && self
                .p
                .folder
                .with(|f| f.find_folder(&target).is_some_and(|e| e.children.is_none()));
        FolderPickerListing {
            mobile,
            folder: if mobile { target.clone() } else { root },
            view: self.active_view.get(),
            files: self.p.files.get(),
            selected,
            level_filter,
            count_folder,
            loading,
            expanded: self.opened(),
            target,
            picked: self.picked(),
        }
    }
}

/// The methods of a [`FolderPickerPanel`]'s and a [`FolderPicker`]'s ref:
/// what the reader does in the app's browser, and the app's answers.
pub struct FolderPickerMethods {
    current: Stored<Option<St>>,
}

impl FolderPickerMethods {
    fn with(&self, f: impl FnOnce(St)) {
        // The panel of an opening since closed is gone with its state: an
        // answer the app gives later (a load settling) reaches nothing.
        if let Some(st) = self.current.try_with(|c| *c).flatten()
            && st.alive()
        {
            f(st);
        }
    }
}

#[methods]
impl FolderPickerMethods {
    /// An entry selected in the browser (its `onSelect`): a folder is
    /// picked (on a phone, highlighted).
    pub fn select(&self, id: String) {
        self.with(|st| st.select(&id));
    }

    /// An entry opened in the browser (a phone's `onOpen`): its folder is
    /// shown.
    pub fn open(&self, id: String) {
        self.with(|st| st.go_in(&id));
    }

    /// The folder above (a phone's `onUp`).
    pub fn up(&self) {
        self.with(St::go_up);
    }

    /// The pointer rests on an entry (`None`: it left): a folder not
    /// loaded is asked for after 150 ms.
    pub fn intend(&self, id: Option<String>) {
        self.with(|st| st.intend(id.as_deref()));
    }

    /// The folders open in the list changed, `id` opened or closed (the
    /// browser's `onExpandedChange`).
    pub fn set_expanded(&self, expanded: Vec<String>, id: String) {
        self.with(|st| {
            let expanded: Vec<SharedString> =
                expanded.into_iter().map(SharedString::from).collect();
            let folder = st.folder_of(&id);
            st.own_expanded.set(expanded.clone());
            if let Some(folder) = folder {
                st.cx
                    .emit(FolderPickerEvent::ExpandedChange { expanded, folder });
            }
        });
    }

    /// The browser's view changed (its `onViewChange`).
    pub fn set_view(&self, view: FolderPickerView) {
        self.with(|st| {
            st.own_view.set(view);
            st.cx.emit(FolderPickerEvent::ViewChange(view));
        });
    }

    /// The load of `id` is over (agentui's promise settled): asked for
    /// again if it is still wanted without its entries.
    pub fn loaded(&self, id: String) {
        self.with(|st| {
            st.loads.with(|l| l.remove(id.as_str()));
        });
    }

    /// The folder asked for by `CreateFolder` was made.
    pub fn created(&self) {
        self.with(|st| {
            if st.pending.get_untracked() {
                st.pending.set(false);
                st.close_create();
            }
        });
    }

    /// The folder asked for by `CreateFolder` was not made: `message` is
    /// shown with the name (none: the labels' `createFailed`).
    pub fn create_failed(&self, message: Option<String>) {
        self.with(|st| {
            st.pending.set(false);
            st.error.set(Some(
                message
                    .filter(|m| !m.is_empty())
                    .map(SharedString::from)
                    .unwrap_or_else(|| untracked(|| st.labels().create_failed)),
            ));
            let field = st.name_field;
            st.after(move || field.focus());
        });
    }

    /// Focuses the path field.
    pub fn focus_path(&self) {
        self.with(|st| st.field.focus());
    }
}

/// What the panel does on its own: loads, completion, announcements.
fn behave(st: St) {
    let p = st.p;
    let cx = st.cx;
    // The path field follows the target unless a name is being typed.
    effect(move || {
        let target = st.target.get();
        let target_path = st.target_path.get();
        let s = untracked(|| st.path.get());
        if !s.steering && (s.target != target || s.path != target_path) {
            st.path.set(PathState {
                target,
                path: target_path.clone(),
                text: target_path,
                ..s
            });
        }
    });
    // The folder left on is the app's once it is picked, or another is.
    effect(move || {
        st.target.get();
        st.left_on.set(None);
    });
    // The highlight belongs to the folder it was made in.
    effect(move || {
        let target = st.target.get();
        if untracked(|| st.highlight.get().0) != target {
            st.highlight.set((target, None));
        }
    });
    // Said when the target changes.
    let announced = stored(untracked(|| st.target.get()));
    effect(move || {
        let target = st.target.get();
        let path = st.target_path.get();
        if announced.replace(target.clone()) != target {
            st.announcement
                .set((untracked(|| st.labels()).picked)(path));
        }
    });
    // A folder intended but shown, loaded or gone is no longer.
    effect(move || {
        let Some(id) = st.intent.get() else {
            return;
        };
        let loaded = p
            .folder
            .with(|f| f.find_folder(&id).is_none_or(|e| e.children.is_some()));
        if loaded || st.shown.get().contains(&id) {
            st.intent.set(None);
        }
    });
    // The loads: each shown folder without entries, and the one intended.
    effect(move || {
        let shown = st.shown.get();
        let intended = st.intent.get();
        let wanted: Vec<ViewerFile> = p.folder.with(|f| {
            let mut wanted: Vec<ViewerFile> = shown
                .iter()
                .filter_map(|id| f.find_folder(id))
                .map(ViewerFile::without_children)
                .collect();
            if let Some(i) = &intended
                && !shown.contains(i)
                && let Some(e) = f.find_folder(i)
                && e.children.is_none()
            {
                wanted.push(e.without_children());
            }
            wanted
        });
        let unloaded = |id: &SharedString| {
            p.folder
                .with_untracked(|f| f.find_folder(id).is_some_and(|e| e.children.is_none()))
        };
        for entry in &wanted {
            let ask = !entry.disabled
                && unloaded(&entry.id)
                && st.loads.with(|l| l.insert(entry.id.clone()));
            if ask {
                cx.emit(FolderPickerEvent::Load(entry.clone()));
            }
        }
        // Done once its entries came; aborted once neither shown nor intended.
        let under_way: Vec<SharedString> = st.loads.with(|l| l.iter().cloned().collect());
        for id in under_way {
            let still = wanted.iter().any(|w| w.id == id);
            if still && unloaded(&id) {
                continue;
            }
            st.loads.with(|l| l.remove(&id));
            if !still {
                cx.emit(FolderPickerEvent::AbortLoad(id));
            }
        }
    });
    cleanup(move || {
        if let Some(Some(t)) = st.hover.try_with(Option::take) {
            t.cancel();
        }
        let under_way: Vec<SharedString> = st
            .loads
            .try_with(|l| l.drain().collect())
            .unwrap_or_default();
        for id in under_way {
            cx.emit(FolderPickerEvent::AbortLoad(id));
        }
    });
    // While steering, the folder typed (or its folder) is picked.
    effect(move || {
        let s = st.path.get();
        if !s.steering {
            return;
        }
        let t = st.typed.get();
        let next = if st.mobile.get() {
            t.base
        } else {
            t.matched.map(|m| m.0).or(t.base)
        };
        if let Some(next) = next
            && Some(&next) != p.selected.get().as_ref()
        {
            st.emit_select(&next);
        }
    });
    // What the browser shows.
    let listing = computed(move || st.listing());
    effect(move || {
        let l = listing.get();
        // A phone gone in or up waits for the app to show the folder:
        // agentui's move and its highlight are one render, so the browser
        // never sees the old folder without its highlight.
        if l.mobile && st.highlight.with(|h| h.0 != l.target) {
            return;
        }
        cx.emit(FolderPickerEvent::ListingChange(l));
    });
    // The path field's keys.
    effect(move || {
        if !st.field_focused.get() {
            return;
        }
        let t = st.typed.get();
        let s = st.path.get();
        let keys = KeyOptions {
            when: When::Always,
            over_focused: nsh_core::keymap::OverFocused::Always,
            repeat: true,
            ..Default::default()
        };
        if let Some((_, name)) = t.matched.clone() {
            let slash = t.typed.rfind('/').map_or(0, |i| i + 1);
            let completed: SharedString = format!("{}{name}/", &t.typed[..slash]).into();
            let complete = move |_: &str| st.edit_path(completed.clone(), false);
            let tab = complete.clone();
            on_key_with("tab", keys, tab);
            if !t.tail.is_empty() {
                on_key_with("end", keys, complete.clone());
                on_key_with("right", keys, complete);
            }
        }
        if !t.matches.is_empty() {
            let n = t.matches.len();
            for (key, step) in [("down", 1usize), ("up", n - 1)] {
                on_key_with(key, keys, move |_| {
                    st.path.update(|s| {
                        s.steering = true;
                        s.suppressed = false;
                        s.choice = (s.choice + step) % n;
                    });
                });
            }
        }
        if !t.tail.is_empty() {
            // Keep the completed name while the native key moves the caret.
            let value: SharedString = format!("{}{}", t.typed, t.tail).into();
            for key in ["left", "home"] {
                let value = value.clone();
                on_key_with(
                    key,
                    KeyOptions {
                        pass_through: true,
                        ..keys
                    },
                    move |_| {
                        st.path.update(|s| {
                            s.text = value.clone();
                            s.choice = 0;
                        })
                    },
                );
            }
        }
        if !t.tail.is_empty() {
            // The completion is selected after what was typed: Backspace
            // deletes it and the prefix stays without completing again
            // (agentui's native deletion, `inputType` "delete…"); bound, as
            // not every platform's field keeps a selection set from the app.
            let typed = t.typed.clone();
            on_key_with("backspace", keys, move |_| {
                st.edit_path(typed.clone(), true)
            });
        }
        if !t.tail.is_empty() {
            on_key_with("escape", keys, move |_| {
                st.path.update(|s| s.suppressed = true);
            });
        } else if t.typed != st.target_path.get() || s.steering && t.typed != s.path {
            on_key_with("escape", keys, move |_| st.restore_path());
        }
    });
}

/// The path field (agentui's `pathField`): in a row above the browser on a
/// larger screen, as in its toolbar; the panel's first row on a phone.
fn path_field(st: St, auto_focus: impl Fn() -> bool + 'static) -> impl IntoElement {
    // The field's own text for a turn, where it differs from what it shows
    // with the same value bound (below).
    let echo = signal(None::<String>);
    let shown = move || {
        let t = st.typed.get();
        format!("{}{}", t.typed, t.tail)
    };
    let composing = signal(false);
    let field_text = stored(String::new());
    let edit_count = stored(0_u64);
    let value = move || {
        if let Some(raw) = echo.get() {
            return raw;
        }
        if composing.get() {
            return field_text.with(|text| text.clone());
        }
        let text = shown();
        let path = st.typed.get();
        if field_text.replace(text.clone()) != text
            && !path.tail.is_empty()
            && st.field_focused.get_untracked()
        {
            let start = utf16(&path.typed);
            st.field.set_selection(start, start + utf16(&path.tail));
        }
        text
    };
    // The field's last text and what it meant, where they differ: keys typed
    // before the field shows what was meant go on from it.
    let own: Stored<Option<(String, SharedString)>> = stored(None);
    nsh_core::element::input()
        .test_id("folder-path")
        .element_ref(&st.field)
        .value(value)
        .on_composition_change(move |event: &nsh_core::element::Composition| {
            composing.set(event.composing);
        })
        .on_change(move |v: &str| {
            let count = edit_count.with(|current| {
                *current += 1;
                *current
            });
            field_text.replace(v.to_owned());
            echo.set(Some(v.to_owned()));
            let t = st.typed.get_untracked();
            let now = untracked(shown);
            // Deleting the selected tail leaves the typed prefix without
            // completing again (agentui's `inputType` "delete…"): no longer
            // than what was typed before the completion.
            let deleted = v.chars().count() <= t.typed.chars().count();
            // The completion is selected while it shows (agentui's
            // invariant), so what comes in at the shown value's end
            // replaces it: a field that kept no selection set from the app
            // appends it there.
            let meant: SharedString = match own.with(|o| {
                o.as_ref().and_then(|(raw, meant)| {
                    Some(format!("{meant}{}", v.strip_prefix(raw.as_str())?))
                })
            }) {
                Some(m) => m.into(),
                None => match v.strip_prefix(now.as_str()) {
                    Some(added) if !t.tail.is_empty() && !added.is_empty() => {
                        format!("{}{added}", t.typed).into()
                    }
                    _ => v.to_owned().into(),
                },
            };
            own.replace((meant.as_str() != v).then(|| (v.to_owned(), meant.clone())));
            st.edit_path(meant, deleted);
            // The value bound to it did not change, so it would not be
            // sent again: the field's own text for a turn, then it.
            if untracked(shown) != v {
                st.after(move || {
                    if edit_count.with(|current| *current == count) {
                        echo.set(None);
                    }
                });
            } else {
                echo.set(None);
            }
        })
        .on_submit(move |_: &str| {
            own.replace(None);
            let v = untracked(shown);
            let v = v.trim();
            let path = if v.len() > 1 {
                v.strip_suffix('/').unwrap_or(v)
            } else {
                v
            };
            let path: SharedString = path.to_owned().into();
            st.path.set(PathState {
                target: st.target.get_untracked(),
                path: st.target_path.get_untracked(),
                text: path.clone(),
                ..PathState::default()
            });
            st.cx.emit(FolderPickerEvent::Navigate(path));
        })
        .on_focus(move || {
            own.replace(None);
            st.field_focused.set(true);
        })
        // Left with a name typed, the folder it names: what the field said is what is chosen.
        .on_blur(move || {
            st.field_focused.set(false);
            let s = st.path.get_untracked();
            let t = st.typed.get_untracked();
            if s.steering
                && !t.segment.is_empty()
                && let Some((id, _)) = t.matched
                && Some(&id) != st.p.selected.get_untracked().as_ref()
            {
                st.left_on.set(Some(id.clone()));
                st.emit_select(&id);
            }
            own.replace(None);
            st.restore_path();
        })
        .auto_focus(auto_focus() && !st.touch)
        .optional_label(move || Some(st.labels().path))
        .placeholder(move || st.labels().path_placeholder.to_string())
        .auto_correct(false)
        .auto_capitalize(nsh_core::AutoCapitalize::None)
        .style_with(move |s| {
            let mobile = st.mobile.get();
            let s = s
                .h_8()
                .w_full()
                .min_w_0()
                .rounded(px(number::radius_lg()))
                .border_1()
                .border_color(color::field())
                .bg(AdaptiveColor::TRANSPARENT)
                .px_3()
                .py_1()
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .outline_none();
            if mobile {
                s.text_size(px(number::text_base()))
                    .line_height(LineHeight::Points(px(number::leading_base())))
            } else {
                // In the browser's toolbar on a larger screen, as its filter is.
                s.mr_1().h_7().flex_1()
            }
        })
        .focus_visible(|s| {
            s.ring(px(3.0)).style_with(move |s| {
                s.border_color(color::ring())
                    .ring_color(color::ring().opacity(0.5))
            })
        })
}

/// The desktop's places, beside the browser (agentui's `nav`, as
/// ModelPicker's rail of groups has its rows).
fn places_rail(st: St) -> impl IntoElement {
    let p = st.p;
    view()
        .role(AccessibilityRole::Navigation)
        .optional_label(move || Some(st.labels().places))
        .w_40()
        .flex_shrink_0()
        .child(view().flex_col().gap(px(1.0)).child(each(
            move || p.places.get(),
            |place: &FolderPickerPlace| place.id.clone(),
            move |place: ReadSignal<FolderPickerPlace>, _| {
                let current = move || p.place.get() == Some(place.with(|p| p.id.clone()));
                nsh_base::button()
                    .selected(current)
                    .relative()
                    .flex_row()
                    .min_h_8()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .text_left()
                    .outline_none()
                    .hover(|s| s.style_with(|s| s.bg(color::muted())))
                    .focus_visible(|s| s.style_with(|s| s.bg(color::muted())))
                    .on_press(move || {
                        st.cx
                            .emit(FolderPickerEvent::PlaceChange(place.with(|p| p.id.clone())))
                    })
                    .accessibility_label(move || place.with(|p| p.name.clone()))
                    .style_with(move |s| {
                        // agentui's `composerSelectRow`, then `aria-current:`.
                        let s = s
                            .rounded(px(number::radius_md()))
                            .text_size(px(number::text_2sm()))
                            .line_height(LineHeight::Points(px(number::leading_2sm())));
                        if current() {
                            s.bg(color::muted())
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(color::foreground())
                        } else {
                            s.text_color(color::muted_foreground())
                        }
                    })
                    .child(when(
                        move || place.with(|p| p.icon.is_some()),
                        move || {
                            glyph_stroked(
                                move || place.with(|p| p.icon.unwrap_or_default()),
                                Some(IconTone::Muted),
                                "2",
                            )
                            .size_4()
                        },
                    ))
                    .child(
                        text(move || place.with(|p| p.name.clone()))
                            .min_w_0()
                            .flex_1()
                            .number_of_lines(1),
                    )
            },
        )))
}

/// agentui's SelectContent's classes (the crate's Select's).
const SELECT_POPUP_CLASS: &str = "min-w-36 flex-col overflow-hidden rounded-(--radius-lg) bg-popover text-popover-foreground shadow-md";

/// agentui's SelectItem's classes on a phone (the crate's Select's).
const SELECT_ITEM_CLASS: &str = "items-center gap-2 min-h-8 rounded-(--radius-md) py-1 pr-8 pl-2 text-(length:--text-sm) leading-(--leading-sm) focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none disabled:opacity-50 min-h-11";

/// A phone's places, a small select (agentui's `Select` with
/// `SelectTrigger size="sm"`, in its browser's toolbar). The place chosen
/// again goes back to its root, as its crumb would (agentui's item
/// `onClick`): nsh-base's select tells a choice of the chosen item by why
/// it closed, which the crate's Select does not pass on, so this is
/// nsh-base's select with the crate's Select's look.
fn places_select(st: St) -> impl IntoElement {
    let p = st.p;
    let items = move || {
        p.places.with(|ps| {
            ps.iter()
                .map(|pl| nsh_base::SelectItem::new(pl.id.clone(), pl.name.clone()))
                .collect::<Vec<_>>()
        })
    };
    let title = move || {
        let place = p.place.get()?;
        p.places.with(|ps| {
            ps.iter()
                .find(|pl| pl.id == place)
                .map(|pl| pl.name.clone())
        })
    };
    let changed = stored(false);
    nsh_base::select()
        .items(items)
        .value(move || nsh_base::SelectValue::Controlled(p.place.get()))
        .accessibility_label(move || Some(st.labels().places))
        .cover(Some(false))
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(SELECT_POPUP_CLASS)))
        .list_class(Some(SharedString::from("p-1")))
        .item_class(Some(SharedString::from(SELECT_ITEM_CLASS)))
        .trigger(
            view()
                .flex_row()
                .self_start()
                .items_center()
                .justify_between()
                .gap_2()
                .h_7()
                .border_1()
                .py_2()
                .pr_2()
                .pl_3()
                .whitespace_nowrap()
                .outline_none()
                .style_with(move |s| {
                    s.text_color(color::foreground())
                        .rounded(px(number::radius_md()))
                        .border_color(color::field())
                        .bg(AdaptiveColor::TRANSPARENT)
                        .text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                })
                .focus_visible(|s| {
                    s.ring(px(3.0)).style_with(move |s| {
                        s.border_color(color::ring())
                            .ring_color(color::ring().opacity(0.5))
                    })
                })
                .child(
                    text(move || title().unwrap_or_default())
                        .flex_1()
                        .min_w_0()
                        .number_of_lines(1),
                )
                .child(
                    glyph_stroked(|| IconName::UnfoldMore, Some(IconTone::Muted), "2")
                        .pointer_events(PointerEvents::None)
                        .size_4(),
                ),
        )
        .on_change(move |id: &Option<SharedString>| {
            changed.replace(true);
            if let Some(id) = id {
                st.cx.emit(FolderPickerEvent::PlaceChange(id.clone()));
            }
        })
        .on_open_change(move |e: &nsh_base::SelectEvent| match e {
            nsh_base::SelectEvent::OpenChange(true, _) => {
                changed.replace(false);
            }
            nsh_base::SelectEvent::OpenChange(false, nsh_base::OpenChangeReason::Select)
                if !changed.replace(false) =>
            {
                let root = p.folder.with_untracked(|f| f.id.clone());
                st.emit_select(&root);
            }
            _ => {}
        })
}

/// New folder's name (agentui's `Field` of it).
fn create_field(st: St) -> impl IntoElement {
    let invalid = move || st.error.with(Option::is_some);
    view()
        .flex_col()
        .gap_2()
        .accessibility_state(move || AccessibilityState {
            busy: st.pending.get(),
            ..AccessibilityState::default()
        })
        .child(
            text(move || st.labels().folder_name)
                .font_weight(FontWeight::MEDIUM)
                .style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                }),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    nsh_core::element::input()
                        .test_id("folder-create-name")
                        .element_ref(&st.name_field)
                        .auto_focus(true)
                        .value(move || st.name.get().to_string())
                        .readonly(move || st.pending.get())
                        .optional_label(move || Some(st.labels().folder_name))
                        .on_change(move |v: &str| {
                            st.name.set(v.to_owned().into());
                            st.error.set(None);
                        })
                        .on_submit(move |_: &str| st.create())
                        .on_focus(move || {
                            // A text field keeps Escape: taken over it while it is focused.
                            on_key_with(
                                "escape",
                                KeyOptions {
                                    when: When::Always,
                                    over_focused: nsh_core::keymap::OverFocused::Always,
                                    ..Default::default()
                                },
                                move |_| st.close_create(),
                            );
                        })
                        .style_with(move |s| {
                            let s = s
                                .h_8()
                                .flex_1()
                                .min_w_0()
                                .rounded(px(number::radius_lg()))
                                .border_1()
                                .border_color(color::field())
                                .bg(AdaptiveColor::TRANSPARENT)
                                .px_3()
                                .py_1()
                                .text_size(px(number::text_sm()))
                                .line_height(LineHeight::Points(px(number::leading_sm())))
                                .outline_none();
                            if invalid() {
                                s.border_color(color::destructive())
                                    .ring(px(3.0))
                                    .ring_color(color::destructive().opacity(0.2))
                            } else {
                                s
                            }
                        })
                        .focus_visible(|s| {
                            s.ring(px(3.0)).style_with(move |s| {
                                s.border_color(color::ring())
                                    .ring_color(color::ring().opacity(0.5))
                            })
                        }),
                )
                .child(when(move || st.pending.get(), move || spin(Some(st)))),
        )
        .child(when(invalid, move || {
            text(move || st.error.get().unwrap_or_default())
                .role(AccessibilityRole::Alert)
                .style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                        .text_color(color::destructive())
                })
        }))
}

/// agentui's `Spinner`: named by `st`'s loading label, or hidden from
/// screen readers (`aria-hidden`).
fn spin(st: Option<St>) -> impl IntoElement {
    let e = view().size_4().flex_shrink_0().animate_spin().child(
        glyph_stroked(|| IconName::Loading03, None, "2")
            .w_full()
            .h_full(),
    );
    match st {
        Some(st) => e
            .role(AccessibilityRole::Progressbar)
            .optional_label(move || Some(st.labels().loading)),
        None => e.accessible(false),
    }
}

/// Where the buttons go (agentui's `footer`).
#[derive(Clone, Copy, PartialEq)]
enum Foot {
    /// A row at the end (the panel's own).
    Row,
    /// The dialog's footer.
    Dialog,
    /// None: a page's header holds Choose.
    Elsewhere,
}

fn choose_button(st: St) -> impl IntoElement {
    button()
        .disabled(move || !st.enabled())
        .on_press(move || st.choose())
        .child(text(move || st.labels().choose))
}

fn actions(st: St, cancels: impl Fn() -> bool + Copy + 'static) -> Vec<AnyElement> {
    vec![
        when(cancels, move || {
            button()
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    st.cx.emit(if st.in_dialog {
                        FolderPickerEvent::OpenChange(false)
                    } else {
                        FolderPickerEvent::Cancel
                    })
                })
                .child(text(move || st.labels().cancel))
        })
        .into_element(),
        choose_button(st).into_element(),
    ]
}

/// The panel (agentui's `FolderPickerPanel` body).
fn panel(st: St, foot: Foot, cancels: impl Fn() -> bool + Copy + 'static) -> AnyElement {
    let p = st.p;
    let mobile = st.mobile;
    let has_places = move || p.places.with(|ps| !ps.is_empty());
    let loading_top = move || !mobile.get() && p.folder.with(|f| f.children.is_none());
    let root = element_ref();
    let within = signal(false);
    root.on_focus_in(move || within.set(true));
    root.on_focus_out(move || within.set(false));
    // Ctrl or Cmd with Return chooses, from anywhere in it.
    effect(move || {
        if !within.get() {
            return;
        }
        for key in ["mod+enter", "ctrl+enter"] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| st.choose(),
            );
        }
    });
    let listing = computed(move || st.listing());
    let crumbs = computed(move || -> Vec<(SharedString, SharedString)> {
        if !mobile.get() {
            return Vec::new();
        }
        let target = st.target.get();
        let chain = st.chain.get();
        let has_places = p.places.with(|ps| !ps.is_empty());
        p.folder.with(|root| {
            let mut out = Vec::new();
            if root.id != target && !has_places {
                out.push((root.id.clone(), root.name.clone()));
            }
            let parent_len = chain.len().saturating_sub(1);
            for id in chain.iter().take(parent_len) {
                if *id != target
                    && let Some(entry) = root.find_folder(id)
                {
                    out.push((entry.id.clone(), entry.name.clone()));
                }
            }
            out
        })
    });
    let embedded_viewer = files_viewer()
        .name(move || {
            let folder_id = listing.with(|l| l.folder.clone());
            p.folder.with(|f| {
                f.find_folder(&folder_id)
                    .map_or_else(|| f.name.clone(), |e| e.name.clone())
            })
        })
        .path(move || {
            crumbs.with(|cs| {
                cs.iter()
                    .map(|(_, label)| ViewerPathSegment {
                        label: label.clone(),
                        selectable: true,
                    })
                    .collect::<Vec<_>>()
            })
        })
        .views(move || {
            if mobile.get() {
                vec![FilesView::List]
            } else {
                vec![FilesView::List, FilesView::Columns]
            }
        })
        .view(move || {
            Some(match listing.with(|l| l.view) {
                FolderPickerView::List => FilesView::List,
                FolderPickerView::Columns => FilesView::Columns,
            })
        })
        .tree(move || !mobile.get())
        .open_on(move || {
            if mobile.get() {
                FilesOpenOn::Click
            } else {
                FilesOpenOn::DoubleClick
            }
        })
        .loading(move || listing.with(|l| l.loading))
        .filter(false)
        .header(move || !mobile.get())
        .count(move || {
            if mobile.get() {
                FilesCount::Level
            } else {
                FilesCount::Folder
            }
        })
        .count_folder(move || listing.with(|l| l.count_folder.clone()))
        .level_filter(move || {
            listing.with(|l| {
                l.level_filter.as_ref().map(|lf| LevelFilter {
                    folder: lf.folder.clone(),
                    prefix: lf.prefix.clone(),
                })
            })
        })
        .files(move || {
            let (folder_id, mode) = listing.with(|l| (l.folder.clone(), l.files));
            let entries = p.folder.with(|f| {
                f.find_folder(&folder_id)
                    .and_then(|e| e.children.as_deref())
                    .map(|c| folder_entries(c, mode))
                    .unwrap_or_default()
            });
            Some(FileList::from(entries))
        })
        .selected(move || listing.with(|l| l.selected.clone()))
        .expanded(move || Some(listing.with(|l| l.expanded.clone())))
        .labels(move || FilesViewerLabels {
            empty: st.labels().empty,
            ..FilesViewerLabels::default()
        })
        .class(Some(SharedString::from("flex-1 min-h-0")))
        .on_select(move |file: &ViewerFile| st.select(&file.id))
        .on_open(move |file: &ViewerFile| {
            if st.mobile.get_untracked() {
                st.go_in(&file.id);
            }
        })
        .on_up(move || {
            if st.mobile.get_untracked() {
                st.go_up();
            }
        })
        .on_view_change(move |view: &FilesView| {
            let next = match view {
                FilesView::List => Some(FolderPickerView::List),
                FilesView::Columns => Some(FolderPickerView::Columns),
                _ => None,
            };
            if let Some(next) = next {
                st.own_view.set(next);
                st.cx.emit(FolderPickerEvent::ViewChange(next));
            }
        })
        .on_expanded_change(move |e: &FilesViewerEvent| {
            if let FilesViewerEvent::ExpandedChange { expanded, file } = e {
                st.own_expanded.set(expanded.clone());
                if let Some(folder) = st.folder_of(&file.id) {
                    st.cx.emit(FolderPickerEvent::ExpandedChange {
                        expanded: expanded.clone(),
                        folder,
                    });
                }
            }
        })
        .on_select_segment(move |index: &f64| {
            let idx = (*index as isize).max(0) as usize;
            if let Some((id, _)) = crumbs.with_untracked(|c| c.get(idx).cloned()) {
                st.highlight.set((id.clone(), None));
                st.emit_select(&id);
            }
        })
        .on_intent(move |file: &Option<ViewerFile>| {
            st.intend(file.as_ref().map(|f| f.id.as_str()));
        });
    let browser = view()
        .test_id("folder-viewer")
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(when(loading_top, move || {
            view()
                .accessibility_live_region(|| LiveRegion::Polite)
                .flex_row()
                .flex_1()
                .min_h_0()
                .items_center()
                .justify_center()
                .gap_2()
                .child(spin(None))
                .child(text(move || st.labels().loading).style_with(|s| {
                    s.text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                        .text_color(color::muted_foreground())
                }))
        }))
        .child(
            view()
                .flex_col()
                .flex_1()
                .min_h_0()
                .style_with(move |s| if loading_top() { s.hidden() } else { s })
                .child(view().flex_col().flex_1().min_h_0().child(embedded_viewer))
                // New folder, at the end of the browser's foot (agentui's status bar's controls).
                .child(when(
                    move || p.creates_folder.get(),
                    move || {
                        view().flex_row().justify_end().pt_1().child(
                            viewer_status_button()
                                .element_ref(&st.create_button)
                                .on_press(move || {
                                    st.creating.set(Some(st.target.get_untracked()));
                                    st.name.set(SharedString::default());
                                    st.error.set(None);
                                })
                                .child(glyph_stroked(|| IconName::FolderAdd, None, "2").size_4())
                                .child(text(move || st.labels().new_folder)),
                        )
                    },
                )),
        );
    let foot_el = match foot {
        Foot::Row => view()
            .flex_row()
            .justify_end()
            .gap_2()
            .children(actions(st, cancels))
            .into_element(),
        // agentui's DialogFooter in a wide dialog: a row at the end, its
        // buttons 8 points apart, 8 points under the panel.
        Foot::Dialog => view()
            .flex_row()
            .justify_end()
            .gap_2()
            .pt_2()
            .children(actions(st, cancels))
            .into_element(),
        Foot::Elsewhere => view().hidden().into_element(),
    };
    view()
        .element_ref(&root)
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(st.labels().title))
        .flex_col()
        .min_h_0()
        .flex_1()
        .gap_3()
        .child(when(move || mobile.get(), move || path_field(st, || false)))
        .child(
            view()
                .flex_row()
                .flex_1()
                .min_h_0()
                .gap_3()
                .child(when(
                    move || !mobile.get() && has_places(),
                    move || places_rail(st),
                ))
                .child(
                    view()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .gap_3()
                        .child(when(
                            move || !mobile.get(),
                            move || {
                                view()
                                    .flex_row()
                                    .flex_shrink_0()
                                    .items_center()
                                    .child(path_field(st, move || untracked(auto_focus_of)))
                            },
                        ))
                        .child(when(
                            move || mobile.get() && has_places(),
                            move || view().flex_row().items_center().child(places_select(st)),
                        ))
                        .child(browser),
                ),
        )
        .child(when(
            move || st.creating.with(Option::is_some),
            move || create_field(st),
        ))
        .child(when(
            move || p.status.with(|s| s.as_ref().is_some_and(|s| !s.is_empty())),
            move || {
                text(move || p.status.get().unwrap_or_default())
                    .test_id("folder-status")
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .style_with(|s| {
                        s.text_size(px(number::text_sm()))
                            .line_height(LineHeight::Points(px(number::leading_sm())))
                            .text_color(color::muted_foreground())
                    })
            },
        ))
        .child(
            text(move || st.announcement.get())
                .accessibility_live_region(|| LiveRegion::Polite)
                .absolute()
                .w(px(1.0))
                .h(px(1.0))
                .overflow_hidden()
                .opacity(0.0),
        )
        .child(foot_el)
        .into_element()
}

/// Whether the panel's path field takes the focus as it is shown.
#[derive(Clone, Copy)]
struct AutoFocus(bool);

fn auto_focus_of() -> bool {
    use_context::<AutoFocus>().is_some_and(|a| a.0)
}

/// agentui's `FolderPickerPanel`: a folder to choose, in a page: the app's
/// browser of its folders, a path steering it with inline completion, the
/// app's places, a new folder made in place, the app's note on the picked
/// one, and Choose. Return in the browser goes into a folder; Ctrl or Cmd
/// with Return chooses.
#[component(methods = FolderPickerMethods)]
pub fn FolderPickerPanel(
    props: FolderPickerPanelProps,
    cx: Scope<FolderPickerEvent>,
) -> impl IntoElement {
    let p = P {
        folder: props.folder,
        selected: props.selected,
        expanded: props.expanded,
        default_expanded: props.default_expanded,
        files: props.files,
        view: props.view,
        default_view: props.default_view,
        places: props.places,
        place: props.place,
        creates_folder: props.creates_folder,
        status: props.status,
        choosable: props.choosable,
        can_choose: props.can_choose,
        path_of: props.path_of,
        labels: props.labels,
    };
    let st = St::new(p, cx, false);
    cx.methods(FolderPickerMethods {
        current: stored(Some(st)),
    });
    behave(st);
    provide_context(AutoFocus(untracked(|| props.auto_focus.get())));
    panel(st, Foot::Row, move || props.cancels.get())
}

/// agentui's `FolderPicker`: [`FolderPickerPanel`] in a dialog, the whole
/// screen on a phone; on a touch-first screen a page over its pane (the
/// crate's CoverPage), Back at its header's start, Choose at its end. The
/// panel is made each time it opens (agentui's dialog content is), so its
/// loads end as it closes.
#[component(methods = FolderPickerMethods)]
pub fn FolderPicker(props: FolderPickerProps, cx: Scope<FolderPickerEvent>) -> impl IntoElement {
    let p = P {
        folder: props.folder,
        selected: props.selected,
        expanded: props.expanded,
        default_expanded: props.default_expanded,
        files: props.files,
        view: props.view,
        default_view: props.default_view,
        places: props.places,
        place: props.place,
        creates_folder: props.creates_folder,
        status: props.status,
        choosable: props.choosable,
        can_choose: props.can_choose,
        path_of: props.path_of,
        labels: props.labels,
    };
    crate::popup::KeyboardInset::provide(move || {
        props.keyboard.get().unwrap_or_else(|| keyboard_height().0)
    });
    let current: Stored<Option<St>> = stored(None);
    let made = signal(0u32);
    cx.methods(FolderPickerMethods { current });
    let touch = !is_desktop();
    // A new panel each time it opens; the last stays while it closes.
    let opening = signal(0u32);
    let was_open = stored(false);
    effect(move || {
        let open = props.open.get();
        if open && !was_open.replace(true) {
            opening.update(|n| *n += 1);
        } else if !open {
            was_open.replace(false);
        }
    });
    let content = move |foot: Foot| {
        dynamic(move || {
            if opening.get() == 0 {
                return view().hidden().into_element();
            }
            untracked(|| {
                let st = St::new(p, cx, true);
                current.replace(Some(st));
                made.update(|n| *n += 1);
                behave(st);
                panel(st, foot, || true)
            })
        })
    };
    let heading = move || {
        props
            .title
            .get()
            .unwrap_or_else(|| props.labels.get().title)
    };
    let description = move || props.description.get().filter(|d| !d.is_empty());
    if touch {
        return cover_page()
            .test_id(Some("folder-picker-page".into()))
            .open(move || Some(props.open.get()))
            .on_open_change(move |open: &bool| cx.emit(FolderPickerEvent::OpenChange(*open)))
            .child(
                cover_page_header()
                    .child(cover_page_back().label(move || props.labels.get().cancel))
                    .child(cover_page_title().text(heading))
                    .child(cover_page_action().child(dynamic(move || {
                        opening.get();
                        // Once this opening's panel is made.
                        made.get();
                        match untracked(|| current.get()).filter(|st| st.alive()) {
                            Some(st) => choose_button(st).into_element(),
                            None => view().hidden().into_element(),
                        }
                    }))),
            )
            .child(
                cover_page_body().child(
                    view()
                        .flex_col()
                        .flex_1()
                        .gap_3()
                        .p_4()
                        .child(when(
                            move || description().is_some(),
                            move || {
                                text(move || description().unwrap_or_default()).style_with(|s| {
                                    s.text_size(px(number::text_sm()))
                                        .line_height(LineHeight::Points(px(number::leading_sm())))
                                        .text_color(color::muted_foreground())
                                })
                            },
                        ))
                        .child(content(Foot::Elsewhere)),
                ),
            )
            .into_element();
    }
    dialog()
        .open(move || Some(props.open.get()))
        .show_close_button(false)
        .size(DialogSize::Wide)
        .on_open_change(move |open: &bool| cx.emit(FolderPickerEvent::OpenChange(*open)))
        // The path field first, though the places come before it.
        .on_open(move || {
            if let Some(st) = current.get().filter(|st| st.alive()) {
                st.field.focus();
            }
        })
        .child(
            dialog_header()
                .child(dialog_title().text(move || Some(heading())))
                .child(when(
                    move || description().is_some(),
                    move || dialog_description().text(description),
                )),
        )
        .child(content(Foot::Dialog))
        .into_element()
}

//! agentui's `ViewerFile` (`src/components/files-viewer.tsx`): a file or a
//! folder of the app's, its folder's tree in `children`. The folder
//! picker and the files viewer take it.

use nsh_core::prelude::*;

/// A file or a folder of the app's (agentui's `ViewerFile`): a folder's
/// entries in `children`, which are absent while it is not loaded. Its
/// nodes (`icon`, `thumbnail`, `badge`, `caption`) are
/// [`crate::node::Content`]: text, or a Rust app's node; a TSX app's JSX
/// there comes through the files viewer's `render_part`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ViewerFile {
    /// Its id, unique in the tree (a folder picker's path, by default).
    pub id: SharedString,
    /// Its name, as listed.
    pub name: SharedString,
    /// A folder.
    #[prop(default)]
    pub directory: bool,
    /// A folder's entries; absent while it is not loaded.
    #[prop(skip_none)]
    pub children: Option<Vec<ViewerFile>>,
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
    /// Shown, not pickable: a file where only folders can be chosen.
    #[prop(default)]
    pub disabled: bool,
    /// Its small icon; by default a file's or a folder's.
    #[prop(skip_none)]
    pub icon: Option<crate::node::Content>,
    /// Its picture in the grid and the gallery; by default its icon.
    #[prop(skip_none)]
    pub thumbnail: Option<crate::node::Content>,
    /// On its thumbnail: a video's length.
    #[prop(skip_none)]
    pub badge: Option<crate::node::Content>,
    /// Under its name in the grid and the gallery: "1600 × 1067".
    #[prop(skip_none)]
    pub caption: Option<crate::node::Content>,
    /// The lines a change adds, after its status ("+4 −2").
    #[prop(skip_none)]
    pub added: Option<f64>,
    /// The lines a change removes.
    #[prop(skip_none)]
    pub removed: Option<f64>,
    /// Dimmed: ignored by version control.
    #[prop(default)]
    pub dimmed: bool,
}

impl ViewerFile {
    /// A folder named `name` with id `id`, its entries `children` (`None`:
    /// not loaded).
    pub fn folder(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        children: Option<Vec<ViewerFile>>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            directory: true,
            children,
            ..Self::default()
        }
    }

    /// A file named `name` with id `id`.
    pub fn file(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            ..Self::default()
        }
    }

    /// It without its entries: what an event says of a folder whose
    /// tree is not the point (`children` absent).
    pub fn without_children(&self) -> Self {
        Self {
            id: self.id.clone(),
            name: self.name.clone(),
            directory: self.directory,
            children: None,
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

    /// The indices of the folders from its top to the folder `id` (it
    /// last), through folders only; `None` when `id` is not below it
    /// (agentui's folder picker's `pathTo`).
    pub fn path_to(&self, id: &str) -> Option<Vec<usize>> {
        for (i, child) in self.children.iter().flatten().enumerate() {
            if !child.directory {
                continue;
            }
            if child.id == id {
                return Some(vec![i]);
            }
            if let Some(mut rest) = child.path_to(id) {
                rest.insert(0, i);
                return Some(rest);
            }
        }
        None
    }

    /// The entry at `path` (indices from [`Self::path_to`]).
    pub fn at(&self, path: &[usize]) -> Option<&ViewerFile> {
        let mut here = self;
        for &i in path {
            here = here.children.as_ref()?.get(i)?;
        }
        Some(here)
    }

    /// The folder `id`: it, or one below it through folders (agentui's
    /// `findFolder`).
    pub fn find_folder(&self, id: &str) -> Option<&ViewerFile> {
        if self.id == id && self.directory {
            return Some(self);
        }
        self.at(&self.path_to(id)?)
    }

    /// The entry `id` anywhere below it, or it (agentui's
    /// `findViewerFile`).
    pub fn find(&self, id: &str) -> Option<&ViewerFile> {
        if self.id == id {
            return Some(self);
        }
        self.children.iter().flatten().find_map(|c| c.find(id))
    }
}

/// A viewer's files as one shared list (FilesViewer's `files`): the app's
/// array held once, so neither handing it to the viewer nor the viewer's
/// own memo copies its items (agentui reads the array it is given).
/// Compared by pointer, then by items.
#[derive(Clone, Default)]
pub struct FileList(pub std::rc::Rc<Vec<ViewerFile>>);

impl FileList {
    /// The list's items.
    pub fn files(&self) -> &[ViewerFile] {
        &self.0
    }
}

impl From<Vec<ViewerFile>> for FileList {
    fn from(files: Vec<ViewerFile>) -> Self {
        Self(std::rc::Rc::new(files))
    }
}

impl FromIterator<ViewerFile> for FileList {
    fn from_iter<I: IntoIterator<Item = ViewerFile>>(iter: I) -> Self {
        Self::from(iter.into_iter().collect::<Vec<_>>())
    }
}

impl PartialEq for FileList {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

impl std::fmt::Debug for FileList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FileList({} files)", self.0.len())
    }
}

impl JsValue for FileList {
    fn ts_type(types: &mut nsh_core::element::TsTypes) -> String {
        <Vec<ViewerFile> as JsValue>::ts_type(types)
    }

    fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        <Vec<ViewerFile> as JsValue>::from_js(value).map(Self::from)
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        self.0.to_js(host)
    }
}

// Native JS listeners get file access from the host on delivery. A Composer
// listener receives a component event instead, so grant at that same boundary.
use super::{ComposerAddFiles, ComposerDrop, ComposerFile, ComposerPaste, RichEditorPastedFiles};
use nsh_core::{
    element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes},
    prelude::*,
};

impl ComposerDrop {
    pub(super) fn from_native_drop(event: &FileDropEvent) -> Self {
        Self {
            native_uris: event.uris.clone(),
            uris: event.uris.iter().cloned().map(Into::into).collect(),
            mime_types: event.mime_types.iter().cloned().map(Into::into).collect(),
            files: event
                .files
                .iter()
                .map(|file| ComposerFile {
                    name: file.name.clone().into(),
                    mime: file.mime.clone().into(),
                    data: file.data.bytes().to_vec(),
                })
                .collect(),
            inline: false,
        }
    }
}

impl PartialEq for ComposerDrop {
    fn eq(&self, other: &Self) -> bool {
        self.uris == other.uris
            && self.mime_types == other.mime_types
            && self.files == other.files
            && self.inline == other.inline
    }
}

impl JsValue for ComposerDrop {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ComposerDrop", |types| {
            let strings = Vec::<SharedString>::ts_type(types);
            let files = Vec::<ComposerFile>::ts_type(types);
            format!(
                "export interface ComposerDrop {{\n  uris: {strings};\n  mimeTypes: {strings};\n  files: {files};\n  inline: boolean;\n}}"
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Object {
            return Err(value.expected("an object"));
        }
        Ok(Self {
            uris: Vec::from_js(value.field("uris")?.get())?,
            mime_types: Vec::from_js(value.field("mimeTypes")?.get())?,
            files: Vec::from_js(value.field("files")?.get())?,
            inline: bool::from_js(value.field("inline")?.get())?,
            native_uris: Vec::new(),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let object = owned.get().raw();
        host.set_field(object, "uris", self.uris.to_js(host)?.into_raw())?;
        host.set_field(object, "mimeTypes", self.mime_types.to_js(host)?.into_raw())?;
        host.set_field(object, "files", self.files.to_js(host)?.into_raw())?;
        host.set_field(object, "inline", self.inline.to_js(host)?.into_raw())?;

        grant_original(host, &self.uris, &self.native_uris);
        Ok(owned)
    }
}

// Grant only the original paths and only after every field converted.
fn grant_original(host: &dyn JsHost, uris: &[impl AsRef<str>], original: &[String]) {
    if !original.is_empty()
        && uris
            .iter()
            .map(AsRef::as_ref)
            .eq(original.iter().map(String::as_str))
    {
        nsh_core::runtime::grant_user_files(&host.system().locals, original);
    }
}

impl ComposerAddFiles {
    pub(super) fn from_native_paste(paste: &RichEditorPastedFiles) -> Self {
        let files = paste
            .files
            .iter()
            .map(|f| ComposerFile {
                name: f.name.clone().into(),
                mime: f.mime.clone().into(),
                data: f.data.clone(),
            })
            .chain(paste.too_large.iter().map(|f| ComposerFile {
                name: f.name.clone().into(),
                mime: f.mime.clone().into(),
                data: Vec::new(),
            }))
            .collect();
        Self {
            files,
            uris: paste.uris.clone(),
            native_uris: paste.uris.clone(),
        }
    }

    pub(super) fn into_report(self, paste: &RichEditorPastedFiles) -> ComposerPaste {
        ComposerPaste {
            text: paste.text.clone().into(),
            html: paste.html.clone().into(),
            files: self.files,
            uris: self.uris,
            native_uris: self.native_uris,
            code: false,
        }
    }
}

impl PartialEq for ComposerAddFiles {
    fn eq(&self, other: &Self) -> bool {
        self.files == other.files && self.uris == other.uris
    }
}

impl PartialEq for ComposerPaste {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
            && self.html == other.html
            && self.files == other.files
            && self.code == other.code
            && self.uris == other.uris
    }
}

impl JsValue for ComposerAddFiles {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ComposerAddFiles", |types| {
            let files = Vec::<ComposerFile>::ts_type(types);
            format!(
                "export interface ComposerAddFiles {{\n  files: {files};\n  uris: string[];\n}}"
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Object {
            return Err(value.expected("an object"));
        }
        Ok(Self {
            files: Vec::from_js(value.field("files")?.get())?,
            uris: Option::from_js(value.field("uris")?.get())?.unwrap_or_default(),
            native_uris: Vec::new(),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let object = owned.get().raw();
        host.set_field(object, "files", self.files.to_js(host)?.into_raw())?;
        host.set_field(object, "uris", self.uris.to_js(host)?.into_raw())?;
        grant_original(host, &self.uris, &self.native_uris);
        Ok(owned)
    }
}

impl JsValue for ComposerPaste {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ComposerPaste", |types| {
            let files = Vec::<ComposerFile>::ts_type(types);
            format!("export interface ComposerPaste {{\n  text: string;\n  html: string;\n  files: {files};\n  code: boolean;\n  uris: string[];\n}}")
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Object {
            return Err(value.expected("an object"));
        }
        Ok(Self {
            text: SharedString::from_js(value.field("text")?.get())?,
            html: SharedString::from_js(value.field("html")?.get())?,
            files: Vec::from_js(value.field("files")?.get())?,
            code: Option::from_js(value.field("code")?.get())?.unwrap_or_default(),
            uris: Option::from_js(value.field("uris")?.get())?.unwrap_or_default(),
            native_uris: Vec::new(),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let object = owned.get().raw();
        host.set_field(object, "text", self.text.to_js(host)?.into_raw())?;
        host.set_field(object, "html", self.html.to_js(host)?.into_raw())?;
        host.set_field(object, "files", self.files.to_js(host)?.into_raw())?;
        host.set_field(object, "code", self.code.to_js(host)?.into_raw())?;
        host.set_field(object, "uris", self.uris.to_js(host)?.into_raw())?;
        grant_original(host, &self.uris, &self.native_uris);
        Ok(owned)
    }
}

#[cfg(all(test, unix))]
mod tests;

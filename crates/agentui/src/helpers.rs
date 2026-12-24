//! Native-module exports of agentui's pure helper functions, design tokens,
//! label maps, and browser state transitions (`agentui/native`).
//!
//! Every exported function delegates directly to the Rust implementation in
//! `crate::components::*`, `crate::conversation::*`, `crate::theme::*`, and
//! `crate::ui::*`.

use nsh_core::{
    JsonValue,
    element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes},
    prelude::*,
};

use crate::{
    components::{
        browser::model::{
            self as browser_model, BrowserPage, BrowserPaneState, BrowserState, BrowserTab,
        },
        clamp, composer,
        conversation_find::{self, ConversationFindItem, ConversationMatch},
        conversation_status::ConversationStatusMarkStatus,
        message_reader, search_highlight,
        table_preview::{self, TableAlign},
        table_viewer,
    },
    conversation::unified_diff::{self, DiffFile},
    theme,
};

/// File metadata passed to [`NativeHelpers::composer_accepts`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct JsComposerFile {
    /// File name (used for `.ext` rules).
    pub name: SharedString,
    /// MIME type (used for `type/*` and exact MIME rules).
    #[prop(rename = "type")]
    pub kind: SharedString,
}

/// Non-string chip element in a JS `ComposerValue` array.
#[derive(Debug, Clone, PartialEq)]
pub struct JsComposerChip(pub JsonValue);

impl JsComposerChip {
    fn default_text(&self) -> String {
        let Some(obj) = self.0.as_object() else {
            return String::new();
        };
        let str_field = |key: &str| obj.get(key).and_then(|v| v.as_str()).unwrap_or("");
        match str_field("type") {
            "mention" => format!("{}{}", str_field("trigger"), str_field("label")),
            "link" => str_field("url").to_string(),
            "quote" => {
                let text = str_field("text");
                let mut out = text
                    .split('\n')
                    .map(|line| format!("> {line}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                out.push_str("\n\n");
                out
            }
            _ => str_field("name").to_string(),
        }
    }
}

impl JsValue for JsComposerChip {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        JsonValue::from_js(value).map(Self)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)
    }

    fn ts_type(types: &mut TsTypes) -> String {
        types
            .declare("JsComposerChip", |_| {
                concat!(
                    "export type JsComposerChip =\n",
                    "  | { type: \"attachment\"; id: string; name: string; [key: string]: unknown }\n",
                    "  | { type: \"mention\"; id: string; label: string; trigger: string; [key: string]: unknown }\n",
                    "  | { type: \"link\"; url: string; title?: string; [key: string]: unknown }\n",
                    "  | { type: \"quote\"; text: string; source?: string; [key: string]: unknown };"
                )
                .into()
            })
    }
}

/// Entry in a JS `ComposerValue` array: either plain text or a chip object.
#[derive(Debug, Clone, PartialEq)]
pub enum JsComposerItem {
    /// Plain text run.
    Text(String),
    /// Non-string chip object.
    Chip(JsComposerChip),
}

impl JsValue for JsComposerItem {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::String => String::from_js(value).map(Self::Text),
            _ => JsComposerChip::from_js(value).map(Self::Chip),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Text(s) => s.to_js(host),
            Self::Chip(c) => c.to_js(host),
        }
    }

    fn ts_type(types: &mut TsTypes) -> String {
        format!("string | {}", JsComposerChip::ts_type(types))
    }
}

/// Web page content returned by [`NativeHelpers::resolve_web_address`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct JsResolvedWebContent {
    /// Always `"web"`.
    #[prop(rename = "type")]
    pub kind: SharedString,
    /// Normalized `http:` or `https:` URL.
    pub url: SharedString,
}

/// Browser page returned by [`NativeHelpers::resolve_web_address`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct JsResolvedWebPage {
    /// Page identifier (normalized URL).
    pub id: SharedString,
    /// Display title (host, with non-default port).
    pub title: SharedString,
    /// Normalized URL.
    pub location: SharedString,
    /// Web content payload.
    pub content: JsResolvedWebContent,
}

/// UTF-16 character range returned by [`NativeHelpers::text_matches`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, JsObject)]
pub struct JsTextMatch {
    /// Inclusive UTF-16 start offset.
    pub start: u32,
    /// Exclusive UTF-16 end offset.
    pub end: u32,
}

/// Result returned by [`NativeHelpers::find_conversation_matches`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct JsConversationFindResult {
    /// Matches up to the requested limit.
    pub matches: Vec<ConversationMatch>,
    /// `true` when additional matches exist past the limit.
    pub more: bool,
}

/// Section returned by [`NativeHelpers::message_sections`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct JsMessageSection {
    /// Section identifier (`"section-0"`, ...).
    pub id: SharedString,
    /// Heading title (empty for a leading untitled section).
    pub title: SharedString,
    /// `true` for subheadings (level > 2).
    pub sub: bool,
    /// Raw section text.
    pub text: SharedString,
}

/// Optional value returned to JS as `T | undefined` (instead of `T | null`) to
/// match JS helper signatures like `resolveWebAddress`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsUndefined<T>(pub Option<T>);

impl<T: JsValue> JsValue for JsUndefined<T> {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined | JsKind::Null => Ok(Self(None)),
            _ => T::from_js(value).map(|v| Self(Some(v))),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.0 {
            Some(v) => v.to_js(host),
            None => Ok(JsOwned::new(host, host.undefined())),
        }
    }

    fn ts_type(types: &mut TsTypes) -> String {
        format!("{} | undefined", T::ts_type(types))
    }
}

/// [`DiffFile`] wrapper whose JS representation and `.d.ts` declaration match
/// agentui's `DiffFile` (`oldPath: string | null`, `newPath: string | null`,
/// optional fields omitted when `None`).
#[derive(Debug, Clone, PartialEq)]
pub struct JsDiffFile(pub DiffFile);

impl JsValue for JsDiffFile {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        DiffFile::from_js(value).map(Self)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let f = &self.0;
        let hunks = f
            .hunks
            .iter()
            .map(|h| {
                let lines = h
                    .lines
                    .iter()
                    .map(|l| {
                        let kind = match l.kind {
                            unified_diff::DiffLineType::Context => "context",
                            unified_diff::DiffLineType::Added => "added",
                            unified_diff::DiffLineType::Removed => "removed",
                        };
                        let mut m: Vec<(String, JsonValue)> = vec![
                            ("type".into(), JsonValue::String(kind.into())),
                            ("text".into(), JsonValue::String(l.text.to_string())),
                        ];
                        if let Some(n) = l.old_line {
                            m.push(("oldLine".into(), JsonValue::from(n)));
                        }
                        if let Some(n) = l.new_line {
                            m.push(("newLine".into(), JsonValue::from(n)));
                        }
                        if l.no_newline {
                            m.push(("noNewline".into(), JsonValue::Bool(true)));
                        }
                        JsonValue::Object(m.into_iter().collect())
                    })
                    .collect();
                let mut m: Vec<(String, JsonValue)> = vec![
                    ("header".into(), JsonValue::String(h.header.to_string())),
                    ("oldStart".into(), JsonValue::from(h.old_start)),
                    ("oldLines".into(), JsonValue::from(h.old_lines)),
                    ("newStart".into(), JsonValue::from(h.new_start)),
                    ("newLines".into(), JsonValue::from(h.new_lines)),
                ];
                if let Some(s) = &h.section {
                    m.push(("section".into(), JsonValue::String(s.to_string())));
                }
                m.push(("lines".into(), JsonValue::Array(lines)));
                JsonValue::Object(m.into_iter().collect())
            })
            .collect();
        let mut m: Vec<(String, JsonValue)> = vec![
            (
                "oldPath".into(),
                f.old_path
                    .as_ref()
                    .map_or(JsonValue::Null, |p| JsonValue::String(p.to_string())),
            ),
            (
                "newPath".into(),
                f.new_path
                    .as_ref()
                    .map_or(JsonValue::Null, |p| JsonValue::String(p.to_string())),
            ),
            ("name".into(), JsonValue::String(f.name.to_string())),
            (
                "status".into(),
                JsonValue::String(f.status.js_name().into()),
            ),
            ("binary".into(), JsonValue::Bool(f.binary)),
        ];
        if let Some(mode) = &f.old_mode {
            m.push(("oldMode".into(), JsonValue::String(mode.to_string())));
        }
        if let Some(mode) = &f.new_mode {
            m.push(("newMode".into(), JsonValue::String(mode.to_string())));
        }
        if let Some(sim) = f.similarity {
            m.push(("similarity".into(), JsonValue::from(sim)));
        }
        m.push(("hunks".into(), JsonValue::Array(hunks)));
        m.push(("added".into(), JsonValue::from(f.added)));
        m.push(("removed".into(), JsonValue::from(f.removed)));
        JsonValue::Object(m.into_iter().collect()).to_js(host)
    }

    fn ts_type(types: &mut TsTypes) -> String {
        let line = types.declare("JsDiffLine", |_| {
            concat!(
                "export interface JsDiffLine {\n",
                "  type: \"context\" | \"added\" | \"removed\";\n",
                "  text: string;\n",
                "  oldLine?: number;\n",
                "  newLine?: number;\n",
                "  noNewline?: boolean;\n",
                "}"
            )
            .into()
        });
        let hunk = types.declare("JsDiffHunk", move |_| {
            format!(
                concat!(
                    "export interface JsDiffHunk {{\n",
                    "  header: string;\n",
                    "  oldStart: number;\n",
                    "  oldLines: number;\n",
                    "  newStart: number;\n",
                    "  newLines: number;\n",
                    "  section?: string;\n",
                    "  lines: {line}[];\n",
                    "}}"
                ),
                line = line
            )
        });
        types
            .declare("JsDiffFile", move |_| {
                format!(
                    concat!(
                        "export interface JsDiffFile {{\n",
                        "  oldPath: string | null;\n",
                        "  newPath: string | null;\n",
                        "  name: string;\n",
                        "  status: \"added\" | \"deleted\" | \"modified\" | \"renamed\" | \"copied\";\n",
                        "  binary: boolean;\n",
                        "  oldMode?: string;\n",
                        "  newMode?: string;\n",
                        "  similarity?: number;\n",
                        "  hunks: {hunk}[];\n",
                        "  added: number;\n",
                        "  removed: number;\n",
                        "}}"
                    ),
                    hunk = hunk
                )
            })
    }
}

/// Diff input accepted by [`NativeHelpers::diff_files`]: unified diff text or
/// already-parsed [`DiffFile`]s.
#[derive(Debug, Clone, PartialEq)]
pub enum JsDiffInput {
    /// Unified diff text.
    Text(String),
    /// Already-parsed files.
    Files(Vec<JsDiffFile>),
}

impl JsValue for JsDiffInput {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::String => String::from_js(value).map(Self::Text),
            JsKind::Array => Vec::<JsDiffFile>::from_js(value).map(Self::Files),
            _ => Err(PropError(
                "diffFiles expects a unified diff string or an array of DiffFile".into(),
            )),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Text(s) => s.to_js(host),
            Self::Files(files) => files.to_js(host),
        }
    }

    fn ts_type(types: &mut TsTypes) -> String {
        format!("string | readonly {}[]", JsDiffFile::ts_type(types))
    }
}

/// Lightweight page reference passed to Rust `browser/model` state transitions:
/// `id` is the page identity `browser/model` compares by, while `key` is an
/// opaque caller slot key preserved verbatim on each history entry so repeated
/// visits with the same `id` retain distinct JS payloads.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct JsBrowserPageRef {
    /// Page identifier (`browser/model` identity).
    pub id: SharedString,
    /// Opaque slot key preserved per history entry.
    pub key: SharedString,
}

/// Lightweight tab shape passed to Rust `browser/model` state transitions so
/// TSX callers can keep arbitrary opaque JSX/callback page payloads in JS while
/// Rust owns all tab/history/pane algebra.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct JsBrowserTabStub {
    /// Tab identifier.
    pub id: SharedString,
    /// Ordered history of page references.
    pub pages: Vec<JsBrowserPageRef>,
    /// Active history index in `pages`.
    pub index: usize,
    /// Pane identifier when split.
    #[prop(skip_none)]
    pub pane: Option<SharedString>,
    /// Whether the tab is pinned.
    #[prop(default)]
    pub pinned: bool,
}

/// Lightweight browser state passed to Rust `browser/model` transitions.
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct JsBrowserStateStub {
    /// Tabs across all panes.
    #[prop(default)]
    pub tabs: Vec<JsBrowserTabStub>,
    /// Active tab identifier.
    #[prop(skip_none)]
    pub active: Option<SharedString>,
    /// Panes when split.
    #[prop(skip_none)]
    pub panes: Option<Vec<BrowserPaneState>>,
}

fn stub_page(page: JsBrowserPageRef) -> BrowserPage {
    BrowserPage {
        id: page.id,
        title: page.key,
        ..Default::default()
    }
}

fn to_model_state(stub: JsBrowserStateStub) -> BrowserState {
    BrowserState {
        tabs: stub
            .tabs
            .into_iter()
            .map(|t| BrowserTab {
                id: t.id,
                pages: t.pages.into_iter().map(stub_page).collect(),
                index: t.index,
                pane: t.pane,
                pinned: t.pinned,
            })
            .collect(),
        active: stub.active,
        panes: stub.panes,
    }
}

fn from_model_state(state: BrowserState) -> JsBrowserStateStub {
    JsBrowserStateStub {
        tabs: state
            .tabs
            .into_iter()
            .map(|t| JsBrowserTabStub {
                id: t.id,
                pages: t
                    .pages
                    .into_iter()
                    .map(|p| JsBrowserPageRef {
                        id: p.id,
                        key: p.title,
                    })
                    .collect(),
                index: t.index,
                pane: t.pane,
                pinned: t.pinned,
            })
            .collect(),
        active: state.active,
        panes: state.panes,
    }
}

/// Four-element cubic Bézier curve `[x1, y1, x2, y2]` exposed as a TypeScript
/// 4-tuple for `LayoutAnimation`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JsCubicBezier(pub [f32; 4]);

impl JsValue for JsCubicBezier {
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let v = Vec::<f32>::from_js(value)?;
        let arr: [f32; 4] = v
            .try_into()
            .map_err(|_| PropError("expected a 4-number cubic-bezier tuple".into()))?;
        Ok(Self(arr))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_vec().to_js(host)
    }

    fn ts_type(_types: &mut TsTypes) -> String {
        "readonly [number, number, number, number]".into()
    }
}

/// Type-scale class map corresponding to `ui::text::TextSize`.
///
/// Implements [`JsValue`] manually because `nsh-macros 0.8.1`'s `#[derive(JsObject)]`
/// emits `#[prop(rename = "2xs")]` unquoted in `.d.ts` (`2xs: string`), which is
/// invalid TypeScript syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsTextSizeTokens {
    /// `2xs` (11/16).
    pub xs2: SharedString,
    /// `xs` (12/16).
    pub xs: SharedString,
    /// `2sm` (13/20).
    pub sm2: SharedString,
    /// `sm` (14/20).
    pub sm: SharedString,
    /// `md` (15/24).
    pub md: SharedString,
    /// `base` (16/24).
    pub base: SharedString,
    /// `lg` (18/28).
    pub lg: SharedString,
    /// `display` (22/28).
    pub display: SharedString,
    /// `readout` (32/40).
    pub readout: SharedString,
}

impl JsValue for JsTextSizeTokens {
    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Err(PropError("JsTextSizeTokens is read-only".into()))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let map: std::collections::BTreeMap<&str, &str> = [
            ("2xs", self.xs2.as_str()),
            ("xs", self.xs.as_str()),
            ("2sm", self.sm2.as_str()),
            ("sm", self.sm.as_str()),
            ("md", self.md.as_str()),
            ("base", self.base.as_str()),
            ("lg", self.lg.as_str()),
            ("display", self.display.as_str()),
            ("readout", self.readout.as_str()),
        ]
        .into_iter()
        .collect();
        let obj = JsonValue::Object(
            map.into_iter()
                .map(|(k, v)| (k.to_string(), JsonValue::String(v.to_string())))
                .collect(),
        );
        obj.to_js(host)
    }

    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("JsTextSizeTokens", |_| {
            concat!(
                "export interface JsTextSizeTokens {\n",
                "  readonly \"2xs\": string;\n",
                "  readonly xs: string;\n",
                "  readonly \"2sm\": string;\n",
                "  readonly sm: string;\n",
                "  readonly md: string;\n",
                "  readonly base: string;\n",
                "  readonly lg: string;\n",
                "  readonly display: string;\n",
                "  readonly readout: string;\n",
                "}"
            )
            .into()
        })
    }
}

/// Conversation statuses ordered from most pressing to least pressing
/// (agentui `conversation-status.tsx`).
pub const PRESSING_STATUSES: [ConversationStatusMarkStatus; 4] = [
    ConversationStatusMarkStatus::Waiting,
    ConversationStatusMarkStatus::Error,
    ConversationStatusMarkStatus::Running,
    ConversationStatusMarkStatus::Unread,
];

/// Flat native helper functions exported directly on `agentui/native`.
#[module]
pub struct NativeHelpers;

#[module(flat)]
impl NativeHelpers {
    /// Counts words of spaced scripts plus each Han/Hiragana/Katakana character
    /// (`clamp::words_in`).
    pub fn words_in(text: String) -> u32 {
        clamp::words_in(&text) as u32
    }

    /// Whether an HTML `accept` filter matches `file` (`composer::composer_accepts`).
    pub fn composer_accepts(file: JsComposerFile, accept: Option<String>) -> bool {
        composer::composer_accepts(accept.as_deref(), &file.name, &file.kind)
    }

    /// File extensions implied by an HTML `accept` filter
    /// (`composer::composer_file_extensions`).
    pub fn composer_file_extensions(accept: Option<String>) -> Vec<String> {
        composer::composer_file_extensions(accept.as_deref())
    }

    /// Serializes a `ComposerValue` array into plain text, optionally delegating
    /// non-string chips to `render`.
    pub fn composer_text(
        value: Vec<JsComposerItem>,
        #[args(part)] render: Option<Callback<JsComposerChip, String>>,
    ) -> Result<String, String> {
        let mut out = String::new();
        for item in value {
            match item {
                JsComposerItem::Text(s) => out.push_str(&s),
                JsComposerItem::Chip(chip) => {
                    if let Some(cb) = &render {
                        out.push_str(&cb.call(chip)?);
                    } else {
                        out.push_str(&chip.default_text());
                    }
                }
            }
        }
        Ok(out)
    }

    /// Resolves a user-typed address into a web [`JsResolvedWebPage`]
    /// (`browser::model::resolve_web_address`).
    pub fn resolve_web_address(address: String) -> JsUndefined<JsResolvedWebPage> {
        let Some(page) = browser_model::resolve_web_address(&address) else {
            return JsUndefined(None);
        };
        let url = page.location.unwrap_or_else(|| page.id.clone());
        JsUndefined(Some(JsResolvedWebPage {
            id: page.id,
            title: page.title,
            location: url.clone(),
            content: JsResolvedWebContent {
                kind: SharedString::from("web"),
                url,
            },
        }))
    }

    /// Parses RFC 4180 CSV text into rows of cells (`table_viewer::parse_csv`).
    pub fn parse_csv(source: String, delimiter: Option<String>) -> Vec<Vec<String>> {
        let sep = delimiter
            .as_deref()
            .and_then(|s| s.chars().next())
            .unwrap_or(',');
        table_viewer::parse_csv(&source, sep)
    }

    /// Serializes a table to TSV (`table_preview::table_to_tsv`).
    pub fn table_to_tsv(columns: Vec<SharedString>, rows: Vec<Vec<SharedString>>) -> String {
        table_preview::table_to_tsv(&columns, &rows)
    }

    /// Serializes a table to RFC 4180 CSV (`table_preview::table_to_csv`).
    pub fn table_to_csv(columns: Vec<SharedString>, rows: Vec<Vec<SharedString>>) -> String {
        table_preview::table_to_csv(&columns, &rows)
    }

    /// Serializes a table to Markdown (`table_preview::table_to_markdown_aligned`).
    pub fn table_to_markdown(
        columns: Vec<SharedString>,
        rows: Vec<Vec<SharedString>>,
        align: Option<Vec<Option<TableAlign>>>,
    ) -> String {
        table_preview::table_to_markdown_aligned(&columns, &rows, align.as_deref())
    }

    /// Serializes a table to escaped HTML (`table_preview::table_to_html`).
    pub fn table_to_html(columns: Vec<SharedString>, rows: Vec<Vec<SharedString>>) -> String {
        table_preview::table_to_html(&columns, &rows)
    }

    /// Finds merged NFKC/case-folded matches of `terms` in `text`, in UTF-16
    /// offsets (`search_highlight::search_matches_utf16`).
    pub fn text_matches(text: String, terms: Vec<SharedString>) -> Vec<JsTextMatch> {
        search_highlight::search_matches_utf16(&text, &terms)
            .into_iter()
            .map(|m| JsTextMatch {
                start: m.start as u32,
                end: m.end as u32,
            })
            .collect()
    }

    /// Finds conversation matches across `items` up to `limit` (default `1000`)
    /// (`conversation_find::find_conversation_matches_limited`).
    pub fn find_conversation_matches(
        items: Vec<ConversationFindItem>,
        query: String,
        limit: Option<u32>,
    ) -> JsConversationFindResult {
        let cap = limit.map_or(1000, |n| n as usize);
        let (matches, more) =
            conversation_find::find_conversation_matches_limited(&items, &query, cap);
        JsConversationFindResult { matches, more }
    }

    /// Splits a Markdown message into ATX heading sections outside fenced code
    /// (`message_reader::message_sections`).
    pub fn message_sections(source: String) -> Vec<JsMessageSection> {
        message_reader::message_sections(&source)
            .into_iter()
            .map(|s| JsMessageSection {
                id: s.id,
                title: s.title,
                sub: s.level > 2,
                text: s.source,
            })
            .collect()
    }

    /// Parses a unified diff into files, hunks, and lines
    /// (`conversation::unified_diff::parse_unified_diff`).
    pub fn parse_unified_diff(text: String) -> Vec<JsDiffFile> {
        unified_diff::parse_unified_diff(&text)
            .into_iter()
            .map(JsDiffFile)
            .collect()
    }

    /// Returns parsed [`JsDiffFile`]s from either unified diff text or an
    /// existing file list.
    pub fn diff_files(diff: JsDiffInput) -> Vec<JsDiffFile> {
        match diff {
            JsDiffInput::Text(text) => unified_diff::parse_unified_diff(&text)
                .into_iter()
                .map(JsDiffFile)
                .collect(),
            JsDiffInput::Files(files) => files,
        }
    }

    /// Opens `page` in a new tab after the active tab or selects an existing
    /// tab showing `page.id` (`browser::model::open_page`).
    pub fn browser_open_page(
        state: JsBrowserStateStub,
        page: JsBrowserPageRef,
    ) -> JsBrowserStateStub {
        let model = to_model_state(state);
        from_model_state(browser_model::open_page(&model, stub_page(page)))
    }

    /// Navigates `tab_id` (or the active tab) to `page`, activating that tab
    /// (`browser::model::navigate_page` + `select_tab`).
    pub fn browser_navigate_page(
        state: JsBrowserStateStub,
        page: JsBrowserPageRef,
        tab_id: Option<String>,
    ) -> JsBrowserStateStub {
        let model = to_model_state(state);
        let next = browser_model::navigate_page(&model, stub_page(page), tab_id.as_deref());
        let next = match tab_id.as_deref() {
            Some(id) if next.tabs.iter().any(|t| t.id.as_ref() == id) => {
                browser_model::select_tab(&next, id)
            }
            _ => next,
        };
        from_model_state(next)
    }

    /// Updates every history entry matching `page.id` across all tabs
    /// (`browser::model::update_page`).
    pub fn browser_update_page(
        state: JsBrowserStateStub,
        page: JsBrowserPageRef,
    ) -> JsBrowserStateStub {
        let model = to_model_state(state);
        from_model_state(browser_model::update_page(&model, stub_page(page)))
    }

    /// Selects `tab_id` in its pane and focuses that pane
    /// (`browser::model::select_tab`).
    pub fn browser_select_tab(state: JsBrowserStateStub, tab_id: String) -> JsBrowserStateStub {
        let model = to_model_state(state);
        from_model_state(browser_model::select_tab(&model, &tab_id))
    }

    /// Steps backward one page in `tab_id` (or the active tab)
    /// (`browser::model::step_back`).
    pub fn browser_step_back(
        state: JsBrowserStateStub,
        tab_id: Option<String>,
    ) -> JsBrowserStateStub {
        let model = to_model_state(state);
        from_model_state(browser_model::step_back(&model, tab_id.as_deref()))
    }

    /// Steps forward one page in `tab_id` (or the active tab)
    /// (`browser::model::step_forward`).
    pub fn browser_step_forward(
        state: JsBrowserStateStub,
        tab_id: Option<String>,
    ) -> JsBrowserStateStub {
        let model = to_model_state(state);
        from_model_state(browser_model::step_forward(&model, tab_id.as_deref()))
    }

    /// Closes `tab_id`, activating an adjacent tab and collapsing empty panes
    /// (`browser::model::close_tab`).
    pub fn browser_close_tab(state: JsBrowserStateStub, tab_id: String) -> JsBrowserStateStub {
        let model = to_model_state(state);
        from_model_state(browser_model::close_tab(&model, &tab_id))
    }

    /// Moves `tab_id` by `delta` positions within the tab list.
    pub fn browser_move_tab(
        mut state: JsBrowserStateStub,
        tab_id: String,
        delta: i32,
    ) -> JsBrowserStateStub {
        let Some(from) = state.tabs.iter().position(|t| t.id.as_ref() == tab_id) else {
            return state;
        };
        let to = from as isize + delta as isize;
        if to < 0 || to as usize >= state.tabs.len() {
            return state;
        }
        let tab = state.tabs.remove(from);
        state.tabs.insert(to as usize, tab);
        state
    }

    /// Type-scale utility class map generated from Rust (`ui::text::TextSize`).
    pub fn text_size_tokens() -> JsTextSizeTokens {
        JsTextSizeTokens {
            xs2: SharedString::from("text-(length:--text-2xs) leading-(--leading-2xs)"),
            xs: SharedString::from("text-(length:--text-xs) leading-(--leading-xs)"),
            sm2: SharedString::from("text-(length:--text-2sm) leading-(--leading-2sm)"),
            sm: SharedString::from("text-(length:--text-sm) leading-(--leading-sm)"),
            md: SharedString::from("text-(length:--text-md) leading-(--leading-md)"),
            base: SharedString::from("text-(length:--text-base) leading-(--leading-base)"),
            lg: SharedString::from("text-(length:--text-lg) leading-(--leading-lg)"),
            display: SharedString::from("text-(length:--text-display) leading-(--leading-display)"),
            readout: SharedString::from("text-(length:--text-readout) leading-(--leading-readout)"),
        }
    }

    /// Most-pressing conversation statuses in priority order
    /// (`PRESSING_STATUSES`).
    pub fn pressing_statuses() -> Vec<ConversationStatusMarkStatus> {
        PRESSING_STATUSES.to_vec()
    }
}

/// agentui's motion durations in milliseconds (`theme::motion`).
#[module]
pub struct MotionTokens;

#[allow(non_upper_case_globals)]
#[module(name = "motion")]
impl MotionTokens {
    /// `motion-hover` (100ms).
    pub const hover: f32 = theme::motion::HOVER;
    /// `motion-fade` (150ms).
    pub const fade: f32 = theme::motion::FADE;
    /// `motion-size` (200ms).
    pub const size: f32 = theme::motion::SIZE;
    /// `motion-slide` (400ms).
    pub const slide: f32 = theme::motion::SLIDE;
    /// `motion-mark` (1200ms).
    pub const mark: f32 = theme::motion::MARK;
    /// `motion-wait` (300ms).
    pub const wait: f32 = theme::motion::WAIT;
    /// `motion-pulse` (2000ms).
    pub const pulse: f32 = theme::motion::PULSE;
}

/// agentui's cubic Bézier easing curves (`theme::ease`).
#[module]
pub struct EaseTokens;

#[module(name = "ease")]
impl EaseTokens {
    /// `ease-ui`.
    #[getter]
    pub fn ui() -> JsCubicBezier {
        JsCubicBezier(theme::ease::UI)
    }

    /// `ease-enter`.
    #[getter]
    pub fn enter() -> JsCubicBezier {
        JsCubicBezier(theme::ease::ENTER)
    }

    /// `ease-exit`.
    #[getter]
    pub fn exit() -> JsCubicBezier {
        JsCubicBezier(theme::ease::EXIT)
    }

    /// `ease-slide`.
    #[getter]
    pub fn slide() -> JsCubicBezier {
        JsCubicBezier(theme::ease::SLIDE)
    }

    /// `ease-loop`.
    #[getter]
    pub fn r#loop() -> JsCubicBezier {
        JsCubicBezier(theme::ease::LOOP)
    }
}

/// Default English labels for `ConversationStatus` (`conversation-status.tsx`).
#[module]
pub struct StatusLabelTokens;

#[allow(non_upper_case_globals)]
#[module(name = "statusLabels")]
impl StatusLabelTokens {
    /// Label for `"running"`.
    pub const running: &'static str = "Running";
    /// Label for `"waiting"`.
    pub const waiting: &'static str = "Needs you";
    /// Label for `"error"`.
    pub const error: &'static str = "Failed";
    /// Label for `"unread"`.
    pub const unread: &'static str = "Unread";
}

/// Text tone utility class map (`ui::text::TextTone`).
#[module]
pub struct TextToneTokens;

#[module(name = "textTone")]
impl TextToneTokens {
    /// `default`.
    #[getter]
    // The JS getter is `default` (agentui's key); nsh names it from the function.
    #[allow(clippy::should_implement_trait)]
    pub fn r#default() -> SharedString {
        SharedString::from("text-foreground")
    }

    /// `muted`.
    #[getter]
    pub fn muted() -> SharedString {
        SharedString::from("text-muted-foreground")
    }

    /// `subtle`.
    #[getter]
    pub fn subtle() -> SharedString {
        SharedString::from("text-subtle-foreground")
    }

    /// `destructive`.
    #[getter]
    pub fn destructive() -> SharedString {
        SharedString::from("text-destructive")
    }

    /// `success`.
    #[getter]
    pub fn success() -> SharedString {
        SharedString::from("text-success")
    }

    /// `warning`.
    #[getter]
    pub fn warning() -> SharedString {
        SharedString::from("text-warning")
    }

    /// `info`.
    #[getter]
    pub fn info() -> SharedString {
        SharedString::from("text-info")
    }

    /// `inherit`.
    #[getter]
    pub fn inherit() -> SharedString {
        SharedString::from("")
    }
}

//! TablePreview: agentui's `src/components/table-preview.tsx`, written by
//! hand: a table of the
//! app's framed as a code block, its size, buttons to copy it as text,
//! download it as CSV or Markdown and see it full screen. agentui's table
//! sits in a div that scrolls both ways, its header sticky; nsh's scroll
//! views scroll one way, so full screen the table scrolls sideways and its
//! body down, under a header that stays (the same reading: the header stays
//! while the rows scroll). agentui's `download` (a link the browser saves)
//! is the `Download` event when the app listens (`has_download`), else a
//! file in the user's Downloads folder.
// tsx2rs-override: src/components/table-preview.tsx#TablePreview
// source-sha256: db405ddbb4de93d26419111ad6fba818faf8a64c17e31534f7fcf869ddd9c224
// source-rev: 00d0a93

use nsh_core::{LineHeight, prelude::*};

use super::copy_button::{CopyBridge, CopyButtonLabels, copy_button};
use crate::scroll::scroll;
use crate::{
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        code_block::{code_block, code_block_actions, code_block_header, code_block_title},
        dialog::{DialogSize, dialog, dialog_description, dialog_header, dialog_title},
        dropdown_menu::{DropdownMenuAlign, dropdown_menu, dropdown_menu_item},
        icon::{IconName, glyph_stroked},
        table::{table_body, table_cell, table_head, table_header, table_row},
        tooltip::tooltip,
    },
};

/// agentui's `TablePreviewLabels`: each agentui's default unless given.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct TablePreviewLabels {
    /// Its `size`: how large it is ("12 rows · 3 columns").
    #[prop(default = TablePreviewLabels::default().size)]
    pub size: crate::func::Func<dyn Fn(f64, f64) -> SharedString>,
    /// Its `copy` ("Copy as text").
    #[prop(default = TablePreviewLabels::default().copy)]
    pub copy: SharedString,
    /// Its `copied` ("Copied").
    #[prop(default = TablePreviewLabels::default().copied)]
    pub copied: SharedString,
    /// Its `copyFailed` ("Could not copy").
    #[prop(default = TablePreviewLabels::default().copy_failed)]
    pub copy_failed: SharedString,
    /// Its `download` ("Download").
    #[prop(default = TablePreviewLabels::default().download)]
    pub download: SharedString,
    /// Its `csv` ("CSV").
    #[prop(default = TablePreviewLabels::default().csv)]
    pub csv: SharedString,
    /// Its `markdown` ("Markdown").
    #[prop(default = TablePreviewLabels::default().markdown)]
    pub markdown: SharedString,
    /// Its `fullScreen` ("Full screen").
    #[prop(default = TablePreviewLabels::default().full_screen)]
    pub full_screen: SharedString,
    /// Its `close`: full screen's close button ("Close").
    #[prop(default = TablePreviewLabels::default().close)]
    pub close: SharedString,
    /// Its `empty` ("No data").
    #[prop(default = TablePreviewLabels::default().empty)]
    pub empty: SharedString,
}

impl Default for TablePreviewLabels {
    fn default() -> Self {
        let plural =
            |n: f64, one: &str, many: &str| format!("{n} {}", if n == 1.0 { one } else { many });
        Self {
            size: crate::func::Func(std::rc::Rc::new(move |rows: f64, columns: f64| {
                SharedString::from(format!(
                    "{} · {}",
                    plural(rows, "row", "rows"),
                    plural(columns, "column", "columns")
                ))
            })
                as std::rc::Rc<dyn Fn(f64, f64) -> SharedString>),
            copy: "Copy as text".into(),
            copied: "Copied".into(),
            copy_failed: "Could not copy".into(),
            download: "Download".into(),
            csv: "CSV".into(),
            markdown: "Markdown".into(),
            full_screen: "Full screen".into(),
            close: "Close".into(),
            empty: "No data".into(),
        }
    }
}

/// What a [`TablePreview`] asks its cell renderer for (agentui's
/// `renderCell(value, { row, column })`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TablePreviewCell {
    /// The cell's text.
    pub value: SharedString,
    /// Its row.
    pub row: f64,
    /// Its column.
    pub column: f64,
}

/// A download's file (agentui's `onDownload`'s first argument).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TablePreviewFile {
    /// Its name, with its extension.
    pub name: SharedString,
    /// Its text.
    pub text: SharedString,
    /// Its media type.
    #[prop(rename = "type")]
    pub r#type: SharedString,
}

/// The props of [`TablePreview`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TablePreviewProps {
    /// agentui's `columns`: the heading of each column.
    #[prop(default = vec![])]
    pub columns: Prop<Vec<SharedString>>,
    /// agentui's `rows`: the rows' cells, as text, in the columns' order.
    #[prop(default = vec![])]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// agentui's `title`: its name, the full-screen view's title.
    pub title: Prop<Option<SharedString>>,
    /// agentui's `fileName`: the downloads' name without its extension.
    #[prop(default = "table".into())]
    pub file_name: Prop<SharedString>,
    /// agentui's `renderCell`: a cell's content; by default its text.
    pub render_cell: Prop<Option<Renderer<TablePreviewCell>>>,
    /// Whether the app listens to `Download` (agentui's `onDownload` given;
    /// a TSX face sets it): otherwise a download is saved as a file.
    #[prop(default)]
    pub has_download: Prop<bool>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<TablePreviewLabels>,
    /// Its size as text, over `labels.size` (port-only: a TSX caller cannot
    /// give a function label, its face says the size).
    pub size_label: Prop<Option<SharedString>>,
    /// Port-only (TSX face): route `CopyButton` writes through `Copy` events
    /// answered via [`TablePreviewMethods::copy_result`].
    #[prop(default)]
    pub answers_by_methods: Prop<bool>,
    /// agentui's `className`, on its root.
    pub class: Prop<Option<SharedString>>,
    /// Its test id; its rows' are `<id>:row-<n>` (the TSX library's,
    /// port-only).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`TablePreview`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TablePreviewEvent {
    /// A download was chosen (`onDownload(file, format)`; `format` is
    /// `"csv"` or `"markdown"`).
    #[args(file, format)]
    Download(TablePreviewFile, SharedString),
    /// Port-only (TSX face): the user pressed Copy; answer via `copy_result`.
    #[args(id, text, html)]
    Copy(f64, SharedString, Option<SharedString>),
}

/// Methods of [`TablePreview`] (port-only: answering delegated copy writes).
pub struct TablePreviewMethods {
    copies: Stored<Vec<(f64, crate::answer::Reply<()>)>>,
}

#[methods]
impl TablePreviewMethods {
    /// Answers a [`TablePreviewEvent::Copy`] request `id` (`ok`: written).
    pub fn copy_result(&self, id: f64, ok: bool) {
        let mut pending = self.copies.replace(Vec::new());
        let mut found = None;
        pending.retain(|(k, r)| {
            if *k == id && found.is_none() {
                found = Some(r.clone());
                false
            } else {
                true
            }
        });
        self.copies.replace(pending);
        if let Some(reply) = found {
            if ok {
                reply.ok(());
            } else {
                reply.fail("");
            }
        }
    }
}

/// A cell as text, quoted if it holds the separator, a quote or a line.
fn quote(cell: &str, separator: char) -> String {
    if cell.contains(separator) || cell.contains(['"', '\r', '\n']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_owned()
    }
}

/// No value: empty, or a dash.
fn blank(cell: Option<&SharedString>) -> bool {
    cell.is_none_or(|c| matches!(c.trim(), "" | "—" | "-"))
}

/// "1,204", "9", "-3.5", "12%" are numbers; "v2", "—" are not (agentui's
/// `/^[-+]?(\d+\.?\d*|\.\d+)(e[-+]?\d+)?%?$/i` on the trimmed text without
/// commas).
fn is_number(cell: &str) -> bool {
    let s = cell.trim().replace(',', "");
    let mut b = s.as_bytes();
    if let [b'+' | b'-', rest @ ..] = b {
        b = rest;
    }
    let digits = |b: &[u8]| b.iter().take_while(|c| c.is_ascii_digit()).count();
    let whole = digits(b);
    b = &b[whole..];
    if whole > 0 {
        if let [b'.', rest @ ..] = b {
            b = &rest[digits(rest)..];
        }
    } else {
        match b {
            [b'.', rest @ ..] if digits(rest) > 0 => b = &rest[digits(rest)..],
            _ => return false,
        }
    }
    if let [b'e' | b'E', rest @ ..] = b {
        let rest = match rest {
            [b'+' | b'-', r @ ..] => r,
            r => r,
        };
        let n = digits(rest);
        if n == 0 {
            return false;
        }
        b = &rest[n..];
    }
    matches!(b, [] | [b'%'])
}

fn lines<'a>(
    columns: &'a [SharedString],
    rows: &'a [Vec<SharedString>],
) -> impl Iterator<Item = &'a [SharedString]> {
    std::iter::once(columns).chain(rows.iter().map(Vec::as_slice))
}

/// agentui's `tableToTsv`: tab-separated text for a spreadsheet.
pub fn table_to_tsv(columns: &[SharedString], rows: &[Vec<SharedString>]) -> String {
    lines(columns, rows)
        .map(|r| {
            r.iter()
                .map(|c| quote(c, '\t'))
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// agentui's `tableToCsv`: CSV (RFC 4180), lines ending in CRLF.
pub fn table_to_csv(columns: &[SharedString], rows: &[Vec<SharedString>]) -> String {
    lines(columns, rows)
        .map(|r| {
            r.iter()
                .map(|c| quote(c, ','))
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// Column alignment for Markdown table serialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum TableAlign {
    /// Left-aligned (`:---`).
    Left,
    /// Right-aligned (`---:`).
    Right,
    /// Center-aligned (`:---:`).
    Center,
}

/// agentui's `tableToMarkdown`: pipes escaped, lines as `<br>`.
pub fn table_to_markdown(columns: &[SharedString], rows: &[Vec<SharedString>]) -> String {
    table_to_markdown_aligned(columns, rows, None)
}

/// agentui's `tableToMarkdown` with optional per-column alignment markers.
pub fn table_to_markdown_aligned(
    columns: &[SharedString],
    rows: &[Vec<SharedString>],
    align: Option<&[Option<TableAlign>]>,
) -> String {
    let cell = |t: &str| {
        t.replace('|', "\\|")
            .replace("\r\n", "<br>")
            .replace('\n', "<br>")
    };
    let line = |row: &[SharedString]| {
        let cells: Vec<String> = (0..columns.len())
            .map(|i| cell(row.get(i).map_or("", |c| c.as_str())))
            .collect();
        format!("| {} |", cells.join(" | "))
    };
    let sep: Vec<&str> = (0..columns.len())
        .map(|i| match align.and_then(|a| a.get(i).copied().flatten()) {
            Some(TableAlign::Left) => ":---",
            Some(TableAlign::Right) => "---:",
            Some(TableAlign::Center) => ":---:",
            None => "---",
        })
        .collect();
    let rule = format!("| {} |", sep.join(" | "));
    std::iter::once(line(columns))
        .chain(std::iter::once(rule))
        .chain(rows.iter().map(|r| line(r)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// agentui's `tableToHtml`: HTML `<table>` with escaped cell text.
pub fn table_to_html(columns: &[SharedString], rows: &[Vec<SharedString>]) -> String {
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let row = |cells: &[SharedString], tag: &str| {
        let mut out = String::from("<tr>");
        for i in 0..columns.len() {
            let text = cells.get(i).map_or("", |c| c.as_str());
            out.push('<');
            out.push_str(tag);
            out.push('>');
            out.push_str(&escape(text));
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
        out.push_str("</tr>");
        out
    };
    let mut out = String::from("<table><thead>");
    out.push_str(&row(columns, "th"));
    out.push_str("</thead><tbody>");
    for r in rows {
        out.push_str(&row(r, "td"));
    }
    out.push_str("</tbody></table>");
    out
}

/// Saves text as a file in the user's Downloads folder (agentui's link the
/// browser downloads), under a free name.
fn save(text: &str, name: &str) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let dir = std::path::Path::new(&home).join("Downloads");
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut path = dir.join(name);
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    let _ = std::fs::write(path, text);
}

/// agentui's `TablePreview`: a table to look at, copy and download, seen
/// full screen on a press; it scrolls sideways where it is wider, its long
/// cells wrapped.
#[component(methods = TablePreviewMethods)]
pub fn TablePreview(props: TablePreviewProps, cx: Scope<TablePreviewEvent>) -> impl IntoElement {
    let copies = stored(Vec::<(f64, crate::answer::Reply<()>)>::new());
    let next_copy = stored(0.0f64);
    cx.methods(TablePreviewMethods { copies });
    if props.answers_by_methods.get_untracked() {
        provide_context(CopyBridge(std::rc::Rc::new(move |value, html, _image| {
            let (reply, replied) = crate::answer::reply::<()>();
            let id = next_copy.get() + 1.0;
            next_copy.replace(id);
            let mut pending = copies.replace(Vec::new());
            if pending.len() >= 16 {
                let (_, stale) = pending.remove(0);
                stale.fail("");
            }
            pending.push((id, reply));
            copies.replace(pending);
            cx.emit(TablePreviewEvent::Copy(id, value, html));
            replied
        })));
    }
    let labels = move || props.labels.get();
    let full = signal(false);
    let scroller = element_ref();
    // Full screen's button: the focus goes back to it when full screen
    // closes (base-ui's dialog returns it to where it was).
    let opener = element_ref();
    let size = move || {
        if let Some(said) = props.size_label.get() {
            return said;
        }
        let size = labels().size;
        size(
            props.rows.with(Vec::len) as f64,
            props.columns.with(Vec::len) as f64,
        )
    };
    let name = move || props.title.get().unwrap_or_else(size);
    // A column of numbers ("1,204", "9%", "—" for none) is aligned to the
    // end, its digits as wide as each other.
    let numeric = computed(move || {
        props.rows.with(|rows| {
            (0..props.columns.with(Vec::len))
                .map(|c| {
                    rows.iter().any(|r| !blank(r.get(c)))
                        && rows
                            .iter()
                            .all(|r| blank(r.get(c)) || r.get(c).is_some_and(|v| is_number(v)))
                })
                .collect::<Vec<bool>>()
        })
    });
    let tsv = move || {
        props
            .columns
            .with(|c| props.rows.with(|r| SharedString::from(table_to_tsv(c, r))))
    };
    let download = move |markdown: bool| {
        let (extension, kind, format) = if markdown {
            (".md", "text/markdown", "markdown")
        } else {
            (".csv", "text/csv", "csv")
        };
        let text = props.columns.with_untracked(|c| {
            props.rows.with_untracked(|r| {
                if markdown {
                    table_to_markdown(c, r)
                } else {
                    table_to_csv(c, r)
                }
            })
        });
        let file = TablePreviewFile {
            name: format!("{}{extension}", props.file_name.get_untracked()).into(),
            text: text.into(),
            r#type: kind.into(),
        };
        if props.has_download.get_untracked() {
            cx.emit(TablePreviewEvent::Download(file, format.into()));
        } else {
            save(&file.text, &file.name);
        }
    };
    // The buttons, in the header and in full screen's.
    let actions = move |in_full: bool| {
        [
            copy_button()
                .value(tsv)
                .labels(move || {
                    let l = labels();
                    CopyButtonLabels {
                        copy: l.copy,
                        copied: l.copied,
                        failed: l.copy_failed,
                    }
                })
                .into_element(),
            dropdown_menu()
                .align(DropdownMenuAlign::End)
                .trigger(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .accessibility_label(move || Some(labels().download))
                        .when(in_full, |b| b.test_id("table-full-download"))
                        .child(glyph_stroked(|| IconName::Download01, None, "2").size(px(16.0)))
                        .tooltip(tooltip().child(text(move || labels().download))),
                )
                .child(
                    dropdown_menu_item()
                        .on_press(move || download(false))
                        .child(text(move || labels().csv)),
                )
                .child(
                    dropdown_menu_item()
                        .on_press(move || download(true))
                        .child(text(move || labels().markdown)),
                )
                .into_element(),
        ]
    };
    // The table: as wide as its cells, at least its place's.
    let head = move |full: bool| {
        table_header().child(
            table_row()
                .when(full, |r| r.test_id("table-full-heading"))
                .style_with(move |s| if full { s.bg(color::popover()) } else { s })
                .child(each(
                    move || (0..props.columns.with(Vec::len)).collect::<Vec<usize>>(),
                    |c: &usize| *c,
                    move |c, _| {
                        let c = c.get_untracked();
                        table_head()
                            .style_with(move |s| {
                                if numeric.with(|n| n.get(c).copied().unwrap_or(false)) {
                                    s.text_right()
                                } else {
                                    s
                                }
                            })
                            .child(text(move || {
                                props
                                    .columns
                                    .with(|cs| cs.get(c).cloned().unwrap_or_default())
                            }))
                    },
                )),
        )
    };
    let body = move |full: bool| {
        table_body().child(
            when(
                move || props.rows.with(Vec::is_empty),
                move || {
                    table_row().child(
                        table_cell()
                            .flex_1()
                            .style_with(|s| s.text_color(color::muted_foreground()))
                            .child(text(move || labels().empty).text_center()),
                    )
                },
            )
            .otherwise(move || {
                each(
                    move || (0..props.rows.with(Vec::len)).collect::<Vec<usize>>(),
                    |r: &usize| *r,
                    move |at, _| {
                        let at = at.get_untracked();
                        let id = if full {
                            Some(format!("table-full-row-{at}"))
                        } else {
                            props
                                .test_id
                                .get_untracked()
                                .map(|t| format!("{t}:row-{at}"))
                        };
                        table_row()
                            .when_some(id, |r, id| r.test_id(&id))
                            .child(each(
                                move || (0..props.columns.with(Vec::len)).collect::<Vec<usize>>(),
                                |c: &usize| *c,
                                move |c, _| {
                                    let c = c.get_untracked();
                                    let value = move || {
                                        props.rows.with(|rs| {
                                            rs.get(at)
                                                .and_then(|r| r.get(c))
                                                .cloned()
                                                .unwrap_or_default()
                                        })
                                    };
                                    let number = move || {
                                        numeric.with(|n| n.get(c).copied().unwrap_or(false))
                                    };
                                    table_cell().justify_start().child(
                                        // Long text wraps, not one line as wide as it is.
                                        view()
                                            .max_w(px(320.0))
                                            .min_w(px(48.0))
                                            .whitespace_normal()
                                            .style_with(move |s| {
                                                if number() {
                                                    s.items_end().tabular_nums()
                                                } else {
                                                    s
                                                }
                                            })
                                            .child(dynamic(move || {
                                                match props.render_cell.get() {
                                                    Some(r) => r
                                                        .render(
                                                            format!("{at}:{c}"),
                                                            TablePreviewCell {
                                                                value: untracked(value),
                                                                row: at as f64,
                                                                column: c as f64,
                                                            },
                                                        )
                                                        .into_element(),
                                                    None => text(value)
                                                        .style_with(move |s| {
                                                            if number() {
                                                                s.text_right()
                                                            } else {
                                                                s
                                                            }
                                                        })
                                                        .into_element(),
                                                }
                                            })),
                                    )
                                },
                            ))
                    },
                )
            }),
        )
    };
    let table = move || {
        nsh_base::table()
            .accessibility_label(move || Some(name()))
            .min_w(relative(1.0))
            .style_with(move |s| {
                s.text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())))
            })
    };
    let empty = move || props.columns.with(Vec::is_empty) && props.rows.with(Vec::is_empty);
    let nothing = move || {
        text(move || labels().empty)
            .p_4()
            .text_center()
            .style_with(|s| {
                s.text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())))
                    .text_color(color::muted_foreground())
            })
    };
    view()
        .when_some(props.test_id.get_untracked(), |v, id| v.test_id(&id))
        .min_w_0()
        .app_class(props.class)
        .child(
            // Framed as a code block, its header the same: one family.
            code_block()
                .style_with(move |s| s.border_color(color::border()))
                .child(
                    code_block_header()
                        .child(code_block_title().child(text(name)))
                        .child(when(
                            move || props.title.with(Option::is_some),
                            move || text(size).min_w_0().flex_1().truncate(),
                        ))
                        .child(
                            code_block_actions().child(actions(false)).child(
                                button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .accessibility_label(move || Some(labels().full_screen))
                                    .element_ref(&opener)
                                    .on_press(move || {
                                        opener.focus();
                                        full.set(true);
                                    })
                                    .tooltip(tooltip().child(text(move || labels().full_screen)))
                                    .child(
                                        glyph_stroked(|| IconName::ArrowExpand01, None, "2")
                                            .size(px(16.0)),
                                    ),
                            ),
                        ),
                )
                .child(
                    // It scrolls, not the table: a region the keyboard reaches.
                    scroll()
                        .horizontal()
                        .role(AccessibilityRole::Region)
                        .optional_label(move || Some(name()))
                        .focusable(true)
                        .px_1()
                        .pb_1()
                        .outline_none()
                        .child(
                            when(empty, nothing)
                                .otherwise(move || table().child(head(false)).child(body(false))),
                        ),
                ),
        )
        .child(
            dialog()
                .open(move || Some(full.get()))
                .on_open_change(move |v: &bool| {
                    full.set(*v);
                    if !*v {
                        opener.focus();
                    }
                })
                .on_open(move || scroller.focus())
                .close_label(move || labels().close)
                .size(DialogSize::Full)
                .class(|| Some(SharedString::from("gap-3 sm:max-h-240 sm:max-w-6xl")))
                .child(
                    dialog_header()
                        .child(dialog_title().text(move || {
                            Some(props.title.get().unwrap_or_else(|| labels().full_screen))
                        }))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_0p5()
                                .child(
                                    dialog_description()
                                        .min_w_0()
                                        .flex_1()
                                        .text(move || Some(size())),
                                )
                                .child(actions(true)),
                        ),
                )
                .child(
                    // Sideways the whole table; down its body, under its header.
                    scroll().horizontal().mx(px(-8.0)).min_h_0().flex_1().child(
                        when(empty, nothing).otherwise(move || {
                            table().h_full().child(head(true)).child(
                                scroll()
                                    .role(AccessibilityRole::Region)
                                    .optional_label(move || Some(size()))
                                    .element_ref(&scroller)
                                    .focusable(true)
                                    .min_h_0()
                                    .flex_1()
                                    .outline_none()
                                    .style_with(move |s| s.rounded(px(number::radius_md())))
                                    .focus_visible(|s| {
                                        s.ring(px(3.0)).style_with(move |s| {
                                            s.ring_color(color::ring().opacity(0.5))
                                        })
                                    })
                                    .child(body(true)),
                            )
                        }),
                    ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<SharedString> {
        v.iter()
            .map(|x| SharedString::from(x.to_string()))
            .collect()
    }

    #[test]
    fn numbers_as_agentui_reads_them() {
        for n in ["1,204", "9", "-3.5", "12%", ".5", "1e3", "+2.", "4E-2%"] {
            assert!(is_number(n), "{n}");
        }
        for n in ["v2", "—", "", ".", "1e", "1.2.3", "12 %", "%"] {
            assert!(!is_number(n), "{n}");
        }
        assert!(blank(None));
        assert!(blank(Some(&" — ".into())));
        assert!(!blank(Some(&"0".into())));
    }

    #[test]
    fn text_forms_are_agentuis() {
        let columns = s(&["Region", "Note"]);
        let rows = vec![
            s(&["acme", "Slow, then \"fixed\""]),
            s(&["a|b", "two\nlines"]),
        ];
        assert_eq!(
            table_to_tsv(&columns, &rows),
            "Region\tNote\nacme\t\"Slow, then \"\"fixed\"\"\"\na|b\t\"two\nlines\""
        );
        assert_eq!(
            table_to_csv(&columns, &rows),
            "Region,Note\r\nacme,\"Slow, then \"\"fixed\"\"\"\r\na|b,\"two\nlines\""
        );
        assert_eq!(
            table_to_markdown(&columns, &rows),
            "| Region | Note |\n| --- | --- |\n| acme | Slow, then \"fixed\" |\n| a\\|b | two<br>lines |"
        );
    }
}

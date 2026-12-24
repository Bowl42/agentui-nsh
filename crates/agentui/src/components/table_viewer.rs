//! TableViewer: agentui's `src/components/table-viewer.tsx`, written by hand
//! on nsh-base's
//! `DataTable`: agentui draws a `<table>` of the rows near the view in a
//! div that scrolls both ways, under a sticky header; nsh's table makes
//! only the cells in view, scrolls both ways and keeps its header, and its
//! cell selection is agentui's picked cell (a press, the arrow keys, Home,
//! End, Page Up and Down). agentui's row numbers are a fixed first column
//! of the original row's number (`row + 1`, as filtered and sorted), not
//! the table's own row header (its place in what is shown).
// tsx2rs-override: src/components/table-viewer.tsx#TableViewer
// source-sha256: 9397f3389856029edf7305c3e61104d959c1477c7b56dd8dfb30cfe770b886eb
// source-rev: 00d0a93

use nsh_base::{
    DataTableAlign, DataTableClasses, DataTableColumn, DataTableHeaderCell, DataTableRows,
    DataTableSelection, data_table,
};
use nsh_core::{LineHeight, prelude::*};

use super::viewer::{
    ViewerLabels, ViewerPathSegment, viewer_add_to_chat, viewer_filter, viewer_frame,
    viewer_status_separator, viewer_status_text, viewer_tool,
};
use crate::{
    func::Func,
    node::{Node, Nodes},
    theme::{color, number},
    ui::icon::{IconName, glyph_stroked},
};

/// agentui's `parseCsv`: CSV text as rows of cells (RFC 4180): quoted cells
/// may hold the separator, quotes (`""`) and lines; lines end in LF or CRLF.
pub fn parse_csv(text: &str, separator: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
        } else if c == '"' && cell.is_empty() {
            quoted = true;
        } else if c == separator {
            row.push(std::mem::take(&mut cell));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
        } else {
            cell.push(c);
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// agentui's `sort` label: by a column, which way next.
pub type SaySort = dyn Fn(&str, bool) -> SharedString;

/// agentui's `cell` label: the picked cell's row and column.
pub type SayCell = dyn Fn(u32, &str) -> SharedString;

/// How a column's cells are read (agentui's `TableColumnType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TableColumnType {
    /// Text.
    #[default]
    Text,
    /// Numbers: to the end, summed.
    Number,
}

/// A column (agentui's `TableViewerColumn`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TableViewerColumn {
    /// Its name.
    pub name: SharedString,
    /// How its cells are read; by default numbers if all of them are.
    pub r#type: Option<TableColumnType>,
}

/// A cell by its place in `rows` (agentui's `TableCellPosition`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, JsObject)]
pub struct TableCellPosition {
    /// Its row in `rows`, from 0.
    pub row: u32,
    /// Its column, from 0.
    pub column: u32,
}

/// The picked cell given to the app by "@" (agentui's `onAddToChat`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TableCellPicked {
    /// Its row in `rows`.
    pub row: u32,
    /// Its column.
    pub column: u32,
    /// Its text.
    pub value: SharedString,
    /// Its column's name.
    pub name: SharedString,
}

/// agentui's `types`: the column types' words under their names.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct TableColumnTypes {
    /// Its `text` ("text").
    #[prop(default = TableColumnTypes::default().text)]
    pub text: SharedString,
    /// Its `number` ("num").
    #[prop(default = TableColumnTypes::default().number)]
    pub number: SharedString,
}

impl Default for TableColumnTypes {
    fn default() -> Self {
        Self {
            text: "text".into(),
            number: "num".into(),
        }
    }
}

/// agentui's `TableViewerLabels` (the frame's words are [`ViewerLabels`]).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct TableViewerLabels {
    /// Its `filter`.
    #[prop(default = TableViewerLabels::default().filter)]
    pub filter: SharedString,
    /// Its `sort`: "Sort by seats, ascending".
    #[prop(default = TableViewerLabels::default().sort)]
    pub sort: Func<SaySort>,
    /// Its `types`.
    #[prop(default)]
    pub types: TableColumnTypes,
    /// Its `cell`: "Row 4 · seats".
    #[prop(default = TableViewerLabels::default().cell)]
    pub cell: Func<SayCell>,
    /// Its `sum`: "Sum 8,822".
    #[prop(default = TableViewerLabels::default().sum)]
    pub sum: Func<dyn Fn(&str) -> SharedString>,
    /// Its `rows`: "1,284 rows".
    #[prop(default = TableViewerLabels::default().rows)]
    pub rows: Func<dyn Fn(f64) -> SharedString>,
    /// Its `columns`: "4 columns".
    #[prop(default = TableViewerLabels::default().columns)]
    pub columns: Func<dyn Fn(f64) -> SharedString>,
    /// Its `empty`.
    #[prop(default = TableViewerLabels::default().empty)]
    pub empty: SharedString,
}

impl Default for TableViewerLabels {
    fn default() -> Self {
        use std::rc::Rc;
        Self {
            filter: "Filter rows".into(),
            sort: Func(Rc::new(|c: &str, d: bool| {
                format!(
                    "Sort by {c}, {}",
                    if d { "descending" } else { "ascending" }
                )
                .into()
            })),
            types: TableColumnTypes::default(),
            cell: Func(Rc::new(|r: u32, c: &str| format!("Row {r} · {c}").into())),
            sum: Func(Rc::new(|s: &str| format!("Sum {s}").into())),
            rows: Func(Rc::new(|n: f64| {
                format!(
                    "{} {}",
                    crate::js::locale_number(n),
                    if n == 1.0 { "row" } else { "rows" }
                )
                .into()
            })),
            columns: Func(Rc::new(|n: f64| {
                format!("{n} {}", if n == 1.0 { "column" } else { "columns" }).into()
            })),
            empty: "No rows".into(),
        }
    }
}

/// agentui's `numberOf`: a cell's number, if it is one ("1,204" and "9"
/// are, "—" and "" not).
pub fn number_of(cell: &str) -> Option<f64> {
    let text = cell.trim().replace(',', "");
    let body = text.strip_suffix('%').unwrap_or(&text);
    let body = body.strip_prefix(['-', '+']).unwrap_or(body);
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], Some(&body[at + 1..])),
        None => (body, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mantissa_ok = match mantissa.split_once('.') {
        Some((a, b)) => (digits(a) && (b.is_empty() || digits(b))) || (a.is_empty() && digits(b)),
        None => digits(mantissa),
    };
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['-', '+']).unwrap_or(e)));
    if !mantissa_ok || !exponent_ok {
        return None;
    }
    let numeric = text.strip_suffix('%').unwrap_or(&text);
    numeric.parse::<f64>().ok()
}

/// agentui's `empty`: no text, or a dash.
pub fn is_empty(cell: Option<&str>) -> bool {
    cell.is_none_or(|c| matches!(c.trim(), "" | "—" | "-"))
}

/// Each column's type: the given, else numbers if some cell is not empty
/// and all that are not are numbers.
pub fn column_types(
    columns: &[TableViewerColumn],
    rows: &[Vec<SharedString>],
) -> Vec<TableColumnType> {
    columns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            c.r#type.unwrap_or_else(|| {
                fn cell(r: &[SharedString], i: usize) -> Option<&str> {
                    r.get(i).map(|s| s.as_str())
                }
                if rows.iter().any(|r| !is_empty(cell(r, i)))
                    && rows.iter().all(|r| {
                        is_empty(cell(r, i)) || number_of(cell(r, i).unwrap_or("")).is_some()
                    })
                {
                    TableColumnType::Number
                } else {
                    TableColumnType::Text
                }
            })
        })
        .collect()
}

/// The rows shown, by their place in `rows`: filtered by `query`, sorted by
/// `sort` (a column, descending), empty cells last either way.
pub fn row_order(
    rows: &[Vec<SharedString>],
    types: &[TableColumnType],
    query: &str,
    sort: Option<(usize, bool)>,
) -> Vec<u32> {
    let term = query.trim().to_lowercase();
    let mut shown: Vec<u32> = (0..rows.len() as u32)
        .filter(|&i| {
            term.is_empty()
                || rows[i as usize]
                    .iter()
                    .any(|c| c.to_lowercase().contains(&term))
        })
        .collect();
    if let Some((column, descending)) = sort {
        let numeric = types.get(column) == Some(&TableColumnType::Number);
        let cell = |i: u32| rows[i as usize].get(column).map(|s| s.as_str());
        shown.sort_by(|&a, &b| {
            let (x, y) = (cell(a), cell(b));
            if is_empty(x) != is_empty(y) {
                return if is_empty(x) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Less
                };
            }
            let by = if numeric {
                let (p, q) = (
                    x.and_then(number_of).unwrap_or(0.0),
                    y.and_then(number_of).unwrap_or(0.0),
                );
                p.partial_cmp(&q).unwrap_or(std::cmp::Ordering::Equal)
            } else {
                natural(x.unwrap_or(""), y.unwrap_or(""))
            };
            if descending { by.reverse() } else { by }
        });
    }
    shown
}

/// `Intl.Collator(undefined, { numeric: true })`, roughly: case-folded,
/// runs of digits compared as numbers.
fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(p), Some(q)) if p.is_ascii_digit() && q.is_ascii_digit() => {
                let run = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut s = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        s.push(c);
                        it.next();
                    }
                    s.trim_start_matches('0').to_string()
                };
                let (m, n) = (run(&mut x), run(&mut y));
                let by = m.len().cmp(&n.len()).then(m.cmp(&n));
                if by.is_ne() {
                    return by;
                }
            }
            (Some(p), Some(q)) => {
                if p != q {
                    return p.cmp(&q);
                }
                x.next();
                y.next();
            }
        }
    }
}

/// The props of [`TableViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TableViewerProps {
    /// agentui's `columns`.
    #[prop(default)]
    pub columns: Prop<Vec<TableViewerColumn>>,
    /// agentui's `rows`: the cells as text, in the columns' order.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// agentui's `totalRows`: how many it has, where the app gave only some.
    pub total_rows: Prop<Option<f64>>,
    /// agentui's `selected`: the app's picked cell while `has_selected`.
    pub selected: Prop<Option<TableCellPosition>>,
    /// Whether the app keeps the picked cell (`selected` given, `null` too).
    #[prop(default)]
    pub has_selected: Prop<bool>,
    /// Whether the app listens to `onAddToChat`.
    #[prop(default)]
    pub has_add_to_chat: Prop<bool>,
    /// The app's facts after the viewer's (`details`).
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// agentui's `labels`: the table's words.
    #[prop(default)]
    pub labels: Prop<TableViewerLabels>,
    /// agentui's `labels`: the frame's words.
    #[prop(default)]
    pub frame_labels: Prop<ViewerLabels>,
    /// The frame's `name`.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The frame's `path`.
    #[prop(default)]
    pub path: Prop<Vec<ViewerPathSegment>>,
    /// The frame's `download`.
    pub download: Prop<Option<SharedString>>,
    /// Whether the app listens to `onBack`.
    #[prop(default)]
    pub has_back: Prop<bool>,
    /// Whether the app listens to `onForward`.
    #[prop(default)]
    pub has_forward: Prop<bool>,
    /// Whether the app listens to `onDownload`.
    #[prop(default)]
    pub has_download: Prop<bool>,
    /// The frame's `menu`.
    pub menu: Prop<Option<Slot>>,
    /// The frame's `actions`.
    pub actions: Prop<Option<Slot>>,
    /// The frame's `start`.
    pub start: Prop<Option<Slot>>,
    /// The frame's `icon`; by default a CSV file's.
    pub icon: Prop<Option<Slot>>,
}

/// The events of a [`TableViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableViewerEvent {
    /// Another cell was picked, or none (`onSelectedChange`).
    #[args(cell)]
    SelectedChange(Option<TableCellPosition>),
    /// "@": the picked cell, or none (`onAddToChat`).
    #[args(cell)]
    AddToChat(Option<TableCellPicked>),
    /// The frame's `onBack`.
    Back,
    /// The frame's `onForward`.
    Forward,
    /// The frame's `onSelectSegment`.
    #[args(index)]
    SelectSegment(f64),
    /// The frame's `onDownload`.
    Download,
}

/// The number column's key.
const NUMBER: &str = "#";

/// agentui's `TableViewer`.
#[component]
pub fn TableViewer(props: TableViewerProps, cx: Scope<TableViewerEvent>) -> impl IntoElement {
    let labels = move || props.labels.get();
    let types = computed(move || {
        props
            .columns
            .with(|c| props.rows.with(|r| column_types(c, r)))
    });
    let own = signal(None::<TableCellPosition>);
    let selected = move || {
        if props.has_selected.get() {
            props.selected.get()
        } else {
            own.get()
        }
    };
    let select = move |cell: Option<TableCellPosition>| {
        own.set(cell);
        cx.emit(TableViewerEvent::SelectedChange(cell));
    };
    let filtering = signal(false);
    let query = signal(SharedString::default());
    let sort = signal(None::<(usize, bool)>);
    let order = computed(move || {
        let q = query.get();
        let s = sort.get();
        props.rows.with(|r| types.with(|t| row_order(r, t, &q, s)))
    });
    let column = move || {
        selected().and_then(|s| {
            props
                .columns
                .with(|c| c.get(s.column as usize).cloned())
                .map(|c| (s, c, types.with(|t| t[s.column as usize])))
        })
    };
    let sum = move || {
        column().and_then(|(s, _, t)| {
            (t == TableColumnType::Number).then(|| {
                props.rows.with(|r| {
                    order.with(|o| {
                        o.iter()
                            .map(|&i| {
                                r[i as usize]
                                    .get(s.column as usize)
                                    .and_then(|c| number_of(c))
                                    .unwrap_or(0.0)
                            })
                            .sum::<f64>()
                    })
                })
            })
        })
    };

    // The table's columns: the number column, then the app's.
    let table_columns = computed(move || {
        let mut all = vec![{
            let mut c = DataTableColumn::default();
            c.key = NUMBER.into();
            c.title = Some(SharedString::default());
            c.width = Some(px(40.0));
            c.align = DataTableAlign::End;
            c.fixed = nsh_base::data_table::ColumnFixed::Left;
            c.selectable = Some(false);
            c.cell_class = Some("px-2 text-(length:--text-2xs) leading-(--leading-2xs) text-muted-foreground tabular-nums".into());
            c.header_class = Some("px-2".into());
            c
        }];
        let l = labels();
        props.columns.with(|cols| {
            types.with(|t| {
                for (i, col) in cols.iter().enumerate() {
                    let numeric = t[i] == TableColumnType::Number;
                    let mut c = DataTableColumn::default();
                    c.key = format!("{i}").into();
                    // Its name and type, as agentui's header reads.
                    c.title = Some(
                        format!(
                            "{} {}",
                            col.name,
                            if numeric {
                                &l.types.number
                            } else {
                                &l.types.text
                            }
                        )
                        .into(),
                    );
                    c.align = if numeric {
                        DataTableAlign::End
                    } else {
                        DataTableAlign::Start
                    };
                    c.grow = Some(1.0);
                    c.max_width = Some(px(320.0));
                    c.cell_class = Some(if numeric { "px-3 tabular-nums" } else { "px-3" }.into());
                    c.header_class = Some("px-3".into());
                    all.push(c);
                }
            })
        });
        all
    });
    // The rows shown, their cells' text; an empty number cell a dash.
    let data = computed(move || {
        order.with(|o| {
            props.rows.with(|r| {
                types.with(|t| {
                    let mut rows = DataTableRows::new(o.len())
                        .texts(NUMBER, o.iter().map(|i| (i + 1).to_string()));
                    for (c, ty) in t.iter().enumerate() {
                        rows = rows.texts(
                            &c.to_string(),
                            o.iter().map(|&i| {
                                let v = r[i as usize].get(c).map(|s| s.as_str()).unwrap_or("");
                                if *ty == TableColumnType::Number && is_empty(Some(v)) {
                                    "—".to_string()
                                } else {
                                    v.to_string()
                                }
                            }),
                        );
                    }
                    rows
                })
            })
        })
    });
    // Empty cells muted.
    let muted = computed(move || {
        order.with(|o| {
            props.rows.with(|r| {
                let mut out = Vec::new();
                for (at, &i) in o.iter().enumerate() {
                    for (c, v) in r[i as usize].iter().enumerate() {
                        if is_empty(Some(v)) {
                            let mut k = nsh_base::DataTableCellClass::default();
                            k.row = at as u32;
                            k.column = c as u32 + 1;
                            k.class = "text-muted-foreground".into();
                            out.push(k);
                        }
                    }
                }
                out
            })
        })
    });
    let table_selection = move || {
        selected().and_then(|s| {
            order
                .with(|o| o.iter().position(|&r| r == s.row))
                .map(|at| {
                    let mut sel = DataTableSelection::default();
                    sel.row = Some(at as u32);
                    sel.column = Some(s.column + 1);
                    sel
                })
        })
    };
    let classes = {
        let mut c = DataTableClasses::default();
        c.header_cell =
            Some("bg-muted border-e border-b text-xs font-medium text-muted-foreground".into());
        c.cell = Some("border-e border-b text-(length:--text-2sm) leading-(--leading-2sm)".into());
        c.row_selected = Some("bg-muted".into());
        // agentui's ring-(length:--line-mark), its width read from the
        // theme here so an app without the token still draws it.
        c.cell_selected = Some(
            format!(
                "bg-background ring-[{}px] ring-foreground ring-inset",
                number::line_mark()
            )
            .into(),
        );
        c.empty = Some("p-6".into());
        c
    };

    // The filter takes the focus as it opens (agentui's autoFocus), and
    // Escape in it clears and closes it, going no further (agentui's
    // onKeyDown with stopPropagation): bound only while it has the focus.
    let filter_ref = component_ref::<super::viewer::ViewerFilter>();
    let focus_filter = stored(false);
    let filter_focused = signal(false);
    effect(move || {
        if filtering.get() {
            focus_filter.replace(true);
        } else {
            filter_focused.set(false);
        }
    });
    effect(move || {
        if !filter_focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                when: nsh_core::keymap::When::Always,
                ..KeyOptions::default()
            };
            on_key_with("escape", keys, move |_| {
                query.set(SharedString::default());
                filtering.set(false);
            });
        });
    });

    // agentui's Home and End: to the row's first or last column; with
    // Shift, the table's first or last cell. Bound while a cell is picked
    // (the table has the focus from its press), revealed by the table.
    let table = component_ref::<nsh_base::DataTable>();
    let go = move |position: usize, column: usize| {
        let n = order.with(Vec::len);
        let cols = props.columns.with(Vec::len);
        if n == 0 || cols == 0 {
            return;
        }
        let at = position.min(n - 1);
        let row = order.with(|o| o[at]);
        select(Some(TableCellPosition {
            row,
            column: column.min(cols - 1) as u32,
        }));
        if let Some(api) = table.api::<nsh_base::DataTableApi>() {
            api.scroll_to_row(at as u32, Some(false));
        }
    };
    effect(move || {
        if selected().is_none() || filtering.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                when: nsh_core::keymap::When::NotEditing,
                ..KeyOptions::default()
            };
            let here = move || {
                selected()
                    .and_then(|s| order.with(|o| o.iter().position(|&r| r == s.row)))
                    .unwrap_or(0)
            };
            let last_column = move || props.columns.with(Vec::len).saturating_sub(1);
            on_key_with("home", keys, move |_| go(here(), 0));
            on_key_with("end", keys, move |_| go(here(), last_column()));
            on_key_with("shift+home", keys, move |_| go(0, 0));
            on_key_with("shift+end", keys, move |_| {
                go(order.with(Vec::len).saturating_sub(1), last_column())
            });
        });
    });

    let tools = Node::new(move || {
        [
            viewer_tool()
                .label(move || labels().filter)
                .pressed(move || Some(filtering.get()))
                .on_press(move || {
                    if filtering.get_untracked() {
                        query.set(SharedString::default());
                    }
                    filtering.update(|f| *f = !*f);
                })
                .child(glyph_stroked(|| IconName::Filter, None, "2").size(px(16.0)))
                .into_element(),
            viewer_tool()
                .label(move || {
                    let by = selected().map_or(0, |s| s.column as usize);
                    let name = props
                        .columns
                        .with(|c| c.get(by).map(|c| c.name.clone()).unwrap_or_default());
                    let descending = sort.get().is_some_and(|(c, d)| c == by && !d);
                    (labels().sort)(&name, descending)
                })
                .disabled(move || props.columns.with(Vec::is_empty))
                .pressed(move || Some(sort.get().is_some()))
                .on_press(move || {
                    let by = selected().map_or(0, |s| s.column as usize);
                    sort.set(match sort.get_untracked() {
                        Some((c, false)) if c == by => Some((by, true)),
                        Some((c, true)) if c == by => None,
                        _ => Some((by, false)),
                    });
                })
                .child(dynamic(move || {
                    let name = if sort.get().is_some_and(|(_, d)| d) {
                        IconName::SortByDown02
                    } else {
                        IconName::SortByUp02
                    };
                    glyph_stroked(move || name, None, "2")
                        .size(px(16.0))
                        .into_element()
                }))
                .into_element(),
            when(
                move || props.has_add_to_chat.get(),
                move || {
                    viewer_add_to_chat()
                        .label(move || props.frame_labels.get().add_to_chat)
                        .on_press(move || {
                            let picked = selected().map(|s| TableCellPicked {
                                row: s.row,
                                column: s.column,
                                value: props.rows.with(|r| {
                                    r.get(s.row as usize)
                                        .and_then(|r| r.get(s.column as usize).cloned())
                                        .unwrap_or_default()
                                }),
                                name: props.columns.with(|c| {
                                    c.get(s.column as usize)
                                        .map(|c| c.name.clone())
                                        .unwrap_or_default()
                                }),
                            });
                            cx.emit(TableViewerEvent::AddToChat(picked));
                        })
                },
            )
            .into_element(),
        ]
    });
    let controls = Node::new(move || {
        [
            viewer_status_text()
                .child(text(move || {
                    column()
                        .map(|(s, c, _)| (labels().cell)(s.row + 1, &c.name))
                        .unwrap_or_default()
                }))
                .into_element(),
            when(
                move || sum().is_some(),
                move || {
                    [
                        viewer_status_separator().into_element(),
                        viewer_status_text()
                            .child(text(move || {
                                (labels().sum)(&crate::js::locale_number(sum().unwrap_or(0.0)))
                            }))
                            .into_element(),
                    ]
                },
            )
            .into_element(),
        ]
    });
    let icon = Node::new(|| glyph_stroked(|| IconName::Csv01, None, "2").size(px(16.0)));

    viewer_frame()
        .flex_shrink(1.0)
        .name(props.name)
        .path(props.path)
        .download(props.download)
        .has_back(props.has_back)
        .has_forward(props.has_forward)
        .has_download(props.has_download)
        .menu(props.menu.place(|e| e))
        .actions(props.actions.place(|e| e))
        .start(props.start.place(|e| e))
        .icon(props.icon.place(|e| e))
        .labels(props.frame_labels)
        .on_back(move || cx.emit(TableViewerEvent::Back))
        .on_forward(move || cx.emit(TableViewerEvent::Forward))
        .on_select_segment(move |i: &f64| cx.emit(TableViewerEvent::SelectSegment(*i)))
        .on_download(move || cx.emit(TableViewerEvent::Download))
        .facts(move || {
            let l = labels();
            let mut f = vec![
                (l.rows)(
                    props
                        .total_rows
                        .get()
                        .unwrap_or_else(|| props.rows.with(Vec::len) as f64),
                ),
                (l.columns)(props.columns.with(Vec::len) as f64),
            ];
            f.extend(props.details.get());
            f
        })
        .slot_nodes(move || {
            Nodes::of([
                ("icon", Some(icon.clone())),
                ("tools", Some(tools.clone())),
                ("controls", column().is_some().then(|| controls.clone())),
            ])
        })
        .child(
            view()
                .flex_col()
                .min_h_0()
                .flex_1()
                .child(when(
                    move || filtering.get(),
                    move || {
                        view()
                            .border_b(px(1.0))
                            .px_3()
                            .py_2()
                            .style_with(|s| s.border_color(color::border()))
                            .child(
                                viewer_filter()
                                    .component_ref(&filter_ref)
                                    .test_id("table-filter")
                                    .on_focus(move || filter_focused.set(true))
                                    .on_blur(move || filter_focused.set(false))
                                    .on_layout(move |_: &Bounds<Points>| {
                                        if focus_filter.replace(false)
                                            && let Some(api) = filter_ref
                                                .api::<crate::text_input::TextInputMethods>(
                                            )
                                        {
                                            api.focus();
                                        }
                                    })
                                    .label(move || labels().filter)
                                    .clear_label(move || props.frame_labels.get().clear_filter)
                                    .value(move || query.get())
                                    .on_value_change(move |v: &SharedString| query.set(v.clone()))
                                    .slot_nodes(Nodes::of([(
                                        "icon",
                                        Some(Node::new(|| {
                                            glyph_stroked(|| IconName::Filter, None, "2")
                                                .size(px(16.0))
                                        })),
                                    )])),
                            )
                    },
                ))
                .child(
                    data_table()
                        .component_ref(&table)
                        .test_id("table-viewer")
                        .flex_1()
                        .min_h_0()
                        .accessibility_label(move || Some(props.name.get()))
                        .columns(move || table_columns.get())
                        .data(move || data.get())
                        .cell_classes(move || muted.get())
                        .row_height(px(32.0))
                        .header_height(Some(px(32.0)))
                        .font_size(px(number::text_2sm()))
                        .cell_selectable(true)
                        .row_selectable(false)
                        .column_selectable(false)
                        .row_header(Some(false))
                        .loop_selection(false)
                        .resizable_columns(false)
                        .movable_columns(false)
                        .selection(table_selection)
                        .classes(classes)
                        .render_header_cell(move |h: &DataTableHeaderCell| {
                            let i = h.column as usize;
                            let (name, kind) = if i == 0 {
                                (SharedString::default(), SharedString::default())
                            } else {
                                let l = labels();
                                let numeric =
                                    types.with(|t| t.get(i - 1) == Some(&TableColumnType::Number));
                                (
                                    props.columns.with(|c| {
                                        c.get(i - 1).map(|c| c.name.clone()).unwrap_or_default()
                                    }),
                                    if numeric {
                                        l.types.number
                                    } else {
                                        l.types.text
                                    },
                                )
                            };
                            view()
                                .flex_row()
                                .flex_1()
                                .items_center()
                                .gap_1()
                                .accessible(false)
                                .child(text(name).truncate())
                                .child(text(kind).font_weight(FontWeight::NORMAL).style_with(|s| {
                                    s.text_size(px(number::text_2xs()))
                                        .line_height(LineHeight::Points(px(number::leading_2xs())))
                                        .text_color(color::muted_foreground())
                                }))
                        })
                        .empty(text(move || labels().empty).style_with(|s| {
                            s.text_size(px(number::text_sm()))
                                .text_color(color::muted_foreground())
                        }))
                        .on_selection_change(move |s: &Option<DataTableSelection>| {
                            let cell = s.and_then(|s| {
                                let (row, column) = (s.row?, s.column?);
                                if column == 0 {
                                    return None;
                                }
                                order.with(|o| o.get(row as usize).copied()).map(|row| {
                                    TableCellPosition {
                                        row,
                                        column: column - 1,
                                    }
                                })
                            });
                            select(cell);
                        }),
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
    fn csv_numbers_types_and_order_as_agentuis() {
        let rows = parse_csv("a,b\r\n\"x, \"\"y\"\"\",\"1,204\"\nz,9\n", ',');
        assert_eq!(
            rows,
            vec![vec!["a", "b"], vec!["x, \"y\"", "1,204"], vec!["z", "9"]]
        );
        assert_eq!(number_of("1,204"), Some(1204.0));
        assert_eq!(number_of("12%"), Some(12.0));
        assert_eq!(number_of("1e3"), Some(1000.0));
        assert_eq!(number_of(".5"), Some(0.5));
        assert_eq!(number_of("—"), None);
        assert_eq!(number_of("1.2.3"), None);
        assert!(is_empty(Some(" — ")) && is_empty(None) && !is_empty(Some("0")));
        let columns = vec![
            TableViewerColumn {
                name: "plan".into(),
                r#type: None,
            },
            TableViewerColumn {
                name: "seats".into(),
                r#type: None,
            },
        ];
        let rows = vec![
            s(&["Team", "612"]),
            s(&["Starter", "1,204"]),
            s(&["Enterprise", ""]),
            s(&["item 10", "9"]),
            s(&["item 9", "3,881"]),
        ];
        let types = column_types(&columns, &rows);
        assert_eq!(types, vec![TableColumnType::Text, TableColumnType::Number]);
        // Ascending numbers, the empty last; descending, the empty still last.
        assert_eq!(
            row_order(&rows, &types, "", Some((1, false))),
            vec![3, 0, 1, 4, 2]
        );
        assert_eq!(
            row_order(&rows, &types, "", Some((1, true))),
            vec![4, 1, 0, 3, 2]
        );
        // Text as a numeric collator: "item 9" before "item 10".
        assert_eq!(
            row_order(&rows, &types, "item", Some((0, false))),
            vec![4, 3]
        );
        assert_eq!(row_order(&rows, &types, "  TEAM ", None), vec![0]);
        let l = TableViewerLabels::default();
        assert_eq!((l.rows)(1284.0), "1,284 rows");
        assert_eq!((l.columns)(1.0), "1 column");
        assert_eq!((l.sort)("seats", true), "Sort by seats, descending");
    }
}

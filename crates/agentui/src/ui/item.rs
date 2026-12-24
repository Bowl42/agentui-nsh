//! Item and its parts (TSX `src/ui/item.tsx`): agentui's item sizes, media
//! slots, single-line titles and fact columns that line up across a group.
//! A row is a view, `nsh_base`'s Button when pressable, or its Link with an
//! `href`.
//!
//! Columns: each `ItemMeta` of a group with `columns` reports its text's
//! width; a column is as wide as its widest. The TSX library copied the
//! whole map of widths on every report and every meta recomputed its
//! column from all of them (O(n²) per layout pass). Here each column keeps
//! its own entries and its maximum in a signal of its own: a report touches
//! one entry and updates the maximum incrementally, and only the metas of
//! that column hear a change, and only when the maximum moves.
//!
//! Generated modules call it (tools/tsx2rs hand.ts reads its props): the
//! headers below pin the declarations they call to agentui's source.
// tsx2rs-override: src/components/ui/item.tsx#Item
// source-sha256: 25bb4ff6fbf3cb0d8750d2fb393ff2c5b80752c4f1ec6109da97742033cfee10
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/item.tsx#ItemMedia
// source-sha256: 300986aab30b6af2a58c8f2291ed36509d778c260cdd430abfed923fb6353f3f
// source-rev: 00d0a93
// tsx2rs-override: src/components/ui/item.tsx#ItemContent
// source-sha256: b04009099447e066ae0983493de1dd6a104e7839d4b21ea15e35950ac867c927
// source-rev: 00d0a93

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use nsh_base::LinkOpenWith;
use nsh_core::{
    element::{Idiom, StyleRefinement},
    prelude::*,
};

use super::text::{TextSize, TextTone, TextWeight, text};
use crate::{
    style::{PartTestId, focus_ring, focus_ring_only, radius_lg, radius_md, radius_xs},
    theme::color,
};

/// An item's size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ItemSize {
    /// 12pt padding.
    #[default]
    Default,
    /// 8pt vertical padding.
    Sm,
    /// 8pt padding, extra small media and text.
    Xs,
    /// A 32pt row with no gaps.
    Compact,
}

/// An item's surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ItemVariant {
    /// No surface.
    #[default]
    Default,
    /// A border.
    Outline,
    /// A muted fill.
    Muted,
}

/// The size of the item a part is in (TSX `ItemState`).
#[derive(Clone)]
struct ItemContext {
    size: Prop<ItemSize>,
    /// The next `ItemMeta`'s column.
    metas: Rc<Cell<usize>>,
    /// Its descriptions shown (agentui's `group-has-[[data-slot=
    /// item-description]]/item:`): those shown everywhere, and all of them
    /// (a phone shows the `phoneOnly` ones too).
    descriptions: Signal<(u32, u32)>,
}

impl ItemContext {
    fn size() -> ItemSize {
        use_context::<ItemContext>().map_or(ItemSize::Default, |cx| cx.size.get())
    }

    /// Whether the item has a description where it is drawn: one shown
    /// everywhere, or on a phone any.
    fn described() -> impl Fn() -> bool + Copy {
        let d = use_context::<ItemContext>().map(|cx| cx.descriptions);
        let phone = matches!(idiom(), Idiom::Phone);
        move || {
            d.is_some_and(|d| {
                let (shown, all) = d.get();
                shown > 0 || (phone && all > 0)
            })
        }
    }
}

/// One column's widths: each meta's, and the widest.
struct Column {
    widths: HashMap<u64, f32>,
    widest: Signal<f32>,
}

/// The columns of a group with `columns` (TSX `ColumnGroup`).
struct Columns {
    /// A root of the group's own: a column's signal lives as long as the
    /// group and every row of it, not as the meta that first reported to
    /// it. The rows are not the group's scope's: an `each` makes each row
    /// a root of its own (nsh-core 0.8.1 src/element/flow.rs:489), which a
    /// cleanup of the owner its region is bound under disposes
    /// (flow.rs:418-425), and a region binds under the owner current where
    /// it is placed (flow.rs:87-89); so a row's cleanup
    /// ([`Columns::remove`]) may run after the group's own. The root goes
    /// when both the group and its last row have ([`Columns::leave`]).
    owner: Owner,
    /// The group's width, for `hideBelow`.
    width: Signal<f32>,
    columns: RefCell<Vec<Column>>,
    /// The rows' actions, a column of its own after the facts (agentui's
    /// subgrid gives ItemActions a column): as wide as the widest.
    actions: RefCell<Option<Column>>,
    /// The group labels made so far (the first has no top padding).
    labels: Cell<usize>,
    next_id: Cell<u64>,
    /// The rows' parts (items, metas) that joined ([`Columns::id`]) and
    /// have not left ([`Columns::remove`]).
    joined: Cell<usize>,
    /// The group went (its cleanup ran).
    gone: Cell<bool>,
}

impl Columns {
    /// A part of a row joins: its id. It leaves by [`Columns::remove`].
    fn id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.joined.set(self.joined.get() + 1);
        id
    }

    /// The group or a part of a row went: the columns go with the last.
    fn leave(&self) {
        if self.gone.get() && self.joined.get() == 0 {
            self.owner.dispose();
        }
    }

    /// Runs `f` on `column`, made on first use. `f` must not set signals:
    /// what they wake may read the columns.
    fn column<R>(&self, column: usize, f: impl FnOnce(&mut Column) -> R) -> R {
        if column == ACTIONS {
            let mut actions = self.actions.borrow_mut();
            let c = actions.get_or_insert_with(|| Column {
                widths: HashMap::new(),
                widest: self.owner.run(|| signal(0.0)),
            });
            return f(c);
        }
        let mut columns = self.columns.borrow_mut();
        while columns.len() <= column {
            let widest = self.owner.run(|| signal(0.0));
            columns.push(Column {
                widths: HashMap::new(),
                widest,
            });
        }
        f(&mut columns[column])
    }

    /// Meta `id` of `column` measured `width`: O(1), but when the widest
    /// shrinks (O(rows of the column)).
    fn measure(&self, id: u64, column: usize, width: f32) {
        let next = self.column(column, |c| {
            let old = c.widths.insert(id, width);
            if old == Some(width) {
                return None;
            }
            let widest = c.widest.get_untracked();
            if width >= widest {
                Some((c.widest, width))
            } else if old == Some(widest) {
                Some((c.widest, c.widths.values().copied().fold(0.0, f32::max)))
            } else {
                None
            }
        });
        if let Some((widest, width)) = next {
            widest.set(width);
        }
    }

    /// Part `id` of `column` went (it leaves): with the group gone, its
    /// column is not narrowed (no row is left to line up).
    fn remove(&self, id: u64, column: usize) {
        self.joined.set(self.joined.get().saturating_sub(1));
        if !self.gone.get() {
            let next = self.column(column, |c| {
                (c.widths.remove(&id) == Some(c.widest.get_untracked()))
                    .then(|| (c.widest, c.widths.values().copied().fold(0.0, f32::max)))
            });
            if let Some((widest, width)) = next {
                widest.set(width);
            }
        }
        self.leave();
    }

    /// The widest of `column` (reading it subscribes to that column only).
    fn width_of(&self, column: usize) -> f32 {
        let widest = self.column(column, |c| c.widest);
        widest.get()
    }
}

#[derive(Clone)]
struct GroupContext(Option<Rc<Columns>>);

/// The actions' column ([`Columns::column`]).
const ACTIONS: usize = usize::MAX;

fn columns() -> Option<Rc<Columns>> {
    use_context::<GroupContext>().and_then(|g| g.0)
}

/// The props of [`Item`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemProps {
    /// Its size (default `"default"`).
    #[prop(default)]
    pub size: Prop<ItemSize>,
    /// Its surface (default `"default"`).
    #[prop(default)]
    pub variant: Prop<ItemVariant>,
    /// The current row: a muted fill, and screen readers say so.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// No presses; it dims.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// It takes presses (TSX: an `onPress` is given; the TSX face sets it).
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Where it goes: the row is a link.
    pub href: Prop<Option<SharedString>>,
    /// Who opens `href`.
    #[prop(default)]
    pub open_with: Prop<LinkOpenWith>,
    /// Interactive trailing controls, beside the row target.
    pub actions: Prop<Option<Slot>>,
    /// What screen readers say.
    pub label: Prop<Option<SharedString>>,
    /// The row target's test id (TSX gives it the target, not the row).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Layout classes of the row target (TSX `class`).
    pub class: Prop<Option<SharedString>>,
    /// The row's parts.
    pub children: Prop<Children>,
}

/// The events of an [`Item`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemEvent {
    /// It was pressed (pressable or a link).
    Press,
    /// A link opens `href`.
    #[args(href)]
    Open(SharedString),
}

/// A row: media, content, facts and actions.
#[component]
pub fn Item(props: ItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    let group = columns();
    let in_group = group.is_some();
    provide_context(ItemContext {
        size: props.size,
        metas: Rc::new(Cell::new(0)),
        descriptions: signal((0, 0)),
    });
    let size = move || props.size.get();
    let surface = move |s: StyleRefinement| {
        // `flex-wrap`, unless in a group with columns (`flex-nowrap`).
        let s = if in_group { s } else { s.flex_wrap() };
        let s = s.flex_row().items_center().border_1().flex_1().min_w_0();
        s.style_with(move |s| {
            let compact = size() == ItemSize::Compact;
            let s = if compact {
                s.rounded(radius_md()())
                    .border_color(AdaptiveColor::TRANSPARENT)
            } else if props.variant.get() == ItemVariant::Outline {
                s.rounded(radius_lg()()).border_color(color::border())
            } else {
                s.rounded(radius_lg()())
                    .border_color(AdaptiveColor::TRANSPARENT)
            };
            let s = if props.selected.get() {
                s.bg(color::muted())
            } else if props.variant.get() == ItemVariant::Muted && !compact {
                s.bg(color::muted().opacity(0.5))
            } else {
                s
            };
            let s = match size() {
                ItemSize::Default => s.gap_2().px_3().py_3(),
                ItemSize::Sm => s.gap_2().px_3().py_2(),
                ItemSize::Xs => s.gap_2().px_2().py_2(),
                ItemSize::Compact => s.min_h_8().gap_2().px_2(),
            };
            if in_group { s.gap_4() } else { s }
        })
    };
    let hit_slop = EdgeInsets::all(px(if is_desktop() { 0.0 } else { 6.0 }));
    view()
        .flex_row()
        .items_center()
        .w_full()
        .child(
            when(
                move || props.href.get().is_some(),
                move || {
                    nsh_base::link()
                        .href(move || props.href.get())
                        .open_with(props.open_with)
                        .disabled(props.disabled)
                        .accessibility_label(props.label)
                        .style_with(surface)
                        .app_class(props.class)
                        .part_test_id(props.test_id)
                        .hover(|s| s.bg(color::muted))
                        .active(|s| s.bg(color::muted))
                        .disabled_style(|s| s.opacity(0.5))
                        .focus_visible(focus_ring)
                        .on_open(move |href: &SharedString| cx.emit(ItemEvent::Open(href.clone())))
                        .on_press(move || cx.emit(ItemEvent::Press))
                        .child(props.children)
                },
            )
            .otherwise(move || {
                when(props.pressable, move || {
                    nsh_base::button()
                        .accessibility_label(props.label)
                        .disabled(props.disabled)
                        .selected(props.selected)
                        .hit_slop(hit_slop)
                        .style_with(surface)
                        .app_class(props.class)
                        .part_test_id(props.test_id)
                        .hover(|s| s.bg(color::muted))
                        .active(|s| s.bg(color::muted))
                        .disabled_style(|s| s.opacity(0.5))
                        .focus_visible(focus_ring)
                        .on_press(move || cx.emit(ItemEvent::Press))
                        .child(props.children)
                })
                .otherwise(move || {
                    view()
                        .role(AccessibilityRole::Group)
                        .optional_label(props.label)
                        .accessibility_state(move || AccessibilityState {
                            selected: props.selected.get(),
                            disabled: props.disabled.get(),
                            ..AccessibilityState::default()
                        })
                        .style_with(surface)
                        .app_class(props.class)
                        .part_test_id(props.test_id)
                        .child(props.children)
                })
            }),
        )
        .child(match group {
            // In a group with columns the actions are a column: as wide as
            // the widest row's, each row's at its end, so the facts before
            // them line up whatever a row's actions are.
            Some(group) => {
                let id = group.id();
                {
                    let group = group.clone();
                    cleanup(move || group.remove(id, ACTIONS));
                }
                let width = group.clone();
                when(
                    move || props.actions.with(Option::is_some),
                    move || {
                        let width = width.clone();
                        let measure = group.clone();
                        view()
                            .flex_row()
                            .flex_shrink_0()
                            .justify_end()
                            .style_with(move |s| match width.width_of(ACTIONS) {
                                w if w > 0.0 => s.w(px(w)),
                                _ => s,
                            })
                            .child(
                                view()
                                    .flex_row()
                                    .flex_shrink_0()
                                    .on_layout(move |b: &Bounds<Points>| {
                                        measure.measure(id, ACTIONS, b.size.width.0)
                                    })
                                    .child(props.actions.place(|actions| actions)),
                            )
                    },
                )
                .into_element()
            }
            None => props.actions.place(|actions| actions),
        })
}

/// The props of [`ItemGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemGroupProps {
    /// The items' size, for the gap between them (default `"default"`).
    #[prop(default)]
    pub size: Prop<ItemSize>,
    /// What screen readers call the list.
    pub label: Prop<Option<SharedString>>,
    /// Line the items' `ItemMeta` up in columns as wide as their widest.
    pub columns: Prop<Option<f64>>,
    /// The items.
    pub children: Prop<Children>,
}

/// A list of items; with `columns`, their facts line up.
#[component]
pub fn ItemGroup(props: ItemGroupProps) -> impl IntoElement {
    let width = signal(0.0_f32);
    let group = untracked(|| props.columns.get())
        .filter(|c| *c != 0.0)
        .map(|_| {
            let (owner, ()) = nsh_core::element::create_root(|| ());
            let columns = Rc::new(Columns {
                owner,
                width,
                columns: RefCell::new(Vec::new()),
                actions: RefCell::new(None),
                labels: Cell::new(0),
                next_id: Cell::new(0),
                joined: Cell::new(0),
                gone: Cell::new(false),
            });
            let group = columns.clone();
            cleanup(move || {
                group.gone.set(true);
                group.leave();
            });
            columns
        });
    provide_context(GroupContext(group));
    view()
        .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
        .optional_label(props.label)
        .role(AccessibilityRole::List)
        .style_with(move |s| match props.size.get() {
            ItemSize::Compact => s.gap_0(),
            ItemSize::Sm | ItemSize::Xs => s.gap_2(),
            ItemSize::Default => s.gap_4(),
        })
        .child(props.children)
}

/// The props of [`ItemGroupLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemGroupLabelProps {
    /// The label.
    pub children: Prop<Children>,
}

/// A group's heading: small, muted, medium.
#[component]
pub fn ItemGroupLabel(props: ItemGroupLabelProps) -> impl IntoElement {
    let group = columns();
    let index = group.as_ref().map(|g| {
        let i = g.labels.get();
        g.labels.set(i + 1);
        i
    });
    let label = text()
        .size(TextSize::Xs)
        .tone(TextTone::Muted)
        .weight(TextWeight::Medium)
        .px_3();
    match index {
        Some(0) => label,
        Some(_) => label.pt_4(),
        None => label.pt_2(),
    }
    .child(props.children)
}

/// The props of the plain parts: content only.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemPartProps {
    /// The content.
    pub children: Prop<Children>,
}

/// The title and description column: it takes the room left.
#[component]
pub fn ItemContent(props: ItemPartProps) -> impl IntoElement {
    let size = ItemContext::size();
    let content = view().flex_1().min_w_0();
    let content = if size == ItemSize::Xs {
        content.gap_0()
    } else {
        content.gap_1()
    };
    // agentui: in a compact item, with a line under its title, `py-1`
    // (a phone's `py-2`).
    let described = ItemContext::described();
    let phone = matches!(idiom(), Idiom::Phone);
    content
        .style_with(move |s| {
            if size == ItemSize::Compact && described() {
                if phone { s.py_2() } else { s.py_1() }
            } else {
                s
            }
        })
        .child(props.children)
}

/// The props of [`ItemTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemTitleProps {
    /// A plain title (TSX: string children; the TSX face passes them here).
    pub text: Prop<Option<SharedString>>,
    /// Its test id, on the text or the row it is.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Layout classes, on the text or the row it is.
    pub class: Prop<Option<SharedString>>,
    /// Composed content (an `ItemLink`, texts side by side), in a row.
    pub children: Prop<Children>,
}

/// The title: one line, medium. A plain title is that text; composed
/// content sits in a row.
#[component]
pub fn ItemTitle(props: ItemTitleProps) -> impl IntoElement {
    when(
        move || props.text.with(Option::is_some),
        move || {
            title_text()
                .app_class(props.class)
                .part_test_id(props.test_id)
                .child(nsh_core::prelude::text(move || {
                    props.text.get().unwrap_or_default()
                }))
        },
    )
    .otherwise(move || {
        view()
            .flex_row()
            .min_w_0()
            .max_w(relative(1.0))
            .app_class(props.class)
            .part_test_id(props.test_id)
            .child(props.children)
    })
}

/// A title's text: medium, one line, shrinking.
fn title_text() -> super::text::TextElement {
    text()
        .weight(TextWeight::Medium)
        .min_w_0()
        .flex_shrink(1.0)
        .number_of_lines(1)
}

/// The props of [`ItemDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemDescriptionProps {
    /// Only on phones.
    #[prop(default)]
    pub phone_only: Prop<bool>,
    /// The description.
    pub children: Prop<Children>,
}

/// The description: muted, two lines at most.
#[component]
pub fn ItemDescription(props: ItemDescriptionProps) -> impl IntoElement {
    let size = ItemContext::size();
    if let Some(d) = use_context::<ItemContext>().map(|cx| cx.descriptions) {
        let everywhere = !untracked(|| props.phone_only.get());
        let count = move |by: i32| {
            if let Some((shown, all)) = d.try_get() {
                let shown = if everywhere {
                    shown.saturating_add_signed(by)
                } else {
                    shown
                };
                let _ = d.try_set((shown, all.saturating_add_signed(by)));
            }
        };
        count(1);
        cleanup(move || count(-1));
    }
    text()
        .size(if size == ItemSize::Xs {
            TextSize::Xs
        } else {
            TextSize::Sm
        })
        .tone(TextTone::Muted)
        .number_of_lines(2)
        .style_with(move |s| {
            if props.phone_only.get() && idiom() != Idiom::Phone {
                s.hidden()
            } else {
                s
            }
        })
        .child(props.children)
}

/// What an [`ItemMedia`] holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ItemMediaVariant {
    /// Its content as it is.
    #[default]
    Default,
    /// An icon.
    Icon,
    /// An image, clipped to the item's media size.
    Image,
    /// A number in a muted circle.
    Number,
}

/// The props of [`ItemMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemMediaProps {
    /// What it holds (default `"default"`).
    #[prop(default)]
    pub variant: Prop<ItemMediaVariant>,
    /// The media.
    pub children: Prop<Children>,
}

/// The media before the content: an icon, an image or a number.
#[component]
pub fn ItemMedia(props: ItemMediaProps) -> impl IntoElement {
    let size = ItemContext::size();
    // agentui: beside a title with a line under it, at the title's line
    // (`self-start translate-y-0.5`), in a compact row past the content's
    // own room over it (`mt-1`, a phone's `mt-2`).
    let described = ItemContext::described();
    let phone = matches!(idiom(), Idiom::Phone);
    view()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            if !described() {
                return s;
            }
            // The 2pt shift as a margin: a transform is not the layout's
            // (its place is reported, and the content is taller anyway).
            let over = match (size == ItemSize::Compact, phone) {
                (true, true) => 8.0,
                (true, false) => 4.0,
                _ => 0.0,
            };
            s.self_start().mt(px(over + 2.0))
        })
        .style_with(move |s| match props.variant.get() {
            ItemMediaVariant::Number => s.size_5().rounded_full().bg(color::muted()),
            ItemMediaVariant::Image => {
                let s = match size {
                    ItemSize::Xs => s.size_6(),
                    ItemSize::Sm => s.size_8(),
                    _ => s.size_10(),
                };
                s.overflow_hidden().rounded(crate::style::radius_sm()())
            }
            _ => s,
        })
        .child(
            when(
                move || props.variant.get() == ItemMediaVariant::Number,
                move || {
                    text()
                        .size(TextSize::Xs)
                        .tone(TextTone::Muted)
                        .weight(TextWeight::Medium)
                        .tabular_nums()
                        .child(props.children)
                },
            )
            .otherwise(move || props.children),
        )
}

/// Where an [`ItemMeta`]'s text sits in its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ItemMetaAlign {
    /// At the start, left aligned.
    Start,
    /// At the end, right aligned (default).
    #[default]
    End,
}

/// The group width under which an [`ItemMeta`]'s column goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PropEnum)]
pub enum ItemMetaHideBelow {
    /// 448pt.
    Md,
    /// 512pt.
    Lg,
    /// 576pt.
    Xl,
    /// 672pt (`"2xl"`).
    #[prop(rename = "2xl")]
    Xl2,
    /// 768pt (`"3xl"`).
    #[prop(rename = "3xl")]
    Xl3,
}

/// The props of [`ItemMeta`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemMetaProps {
    /// Where its text sits (default `"end"`).
    #[prop(default)]
    pub align: Prop<ItemMetaAlign>,
    /// In a group with `columns`: the column goes, on every row, when the
    /// group is narrower.
    pub hide_below: Prop<Option<ItemMetaHideBelow>>,
    /// The fact.
    pub children: Prop<Children>,
}

/// A fact of the row (a cost, a time): one line, small, muted, tabular; in
/// a group with `columns`, as wide as the widest of its column.
#[component]
pub fn ItemMeta(props: ItemMetaProps) -> impl IntoElement {
    let group = columns();
    let column = use_context::<ItemContext>().map_or(0, |cx| {
        let column = cx.metas.get();
        cx.metas.set(column + 1);
        column
    });
    let id = group.as_ref().map_or(0, |g| g.id());
    if let Some(group) = group.clone() {
        cleanup(move || group.remove(id, column));
    }
    let (visible_group, width_group, measure_group) = (group.clone(), group.clone(), group);
    let visible = computed(move || match (props.hide_below.get(), &visible_group) {
        (Some(below), Some(group)) => {
            group.width.get()
                >= match below {
                    ItemMetaHideBelow::Md => 448.0,
                    ItemMetaHideBelow::Lg => 512.0,
                    ItemMetaHideBelow::Xl => 576.0,
                    ItemMetaHideBelow::Xl2 => 672.0,
                    ItemMetaHideBelow::Xl3 => 768.0,
                }
        }
        _ => true,
    });
    // Hidden, not removed, when its column goes: a component's root that
    // renders nothing still takes a place (and a gap) in its row.
    view()
        .flex_shrink_0()
        .style_with(move |s| {
            if !visible.get() {
                return s.hidden();
            }
            match width_group.as_ref().map(|g| g.width_of(column)) {
                Some(width) if width > 0.0 => s.w(px(width)),
                _ => s,
            }
        })
        .child(when(visible, move || {
            let measure_group = measure_group.clone();
            text()
                .size(TextSize::Xs)
                .tone(TextTone::Muted)
                .flex_shrink_0()
                .number_of_lines(1)
                .tabular_nums()
                .style_with(move |s| match props.align.get() {
                    ItemMetaAlign::Start => s.self_start().text_left(),
                    ItemMetaAlign::End => s.self_end().text_right(),
                })
                .on_layout(move |bounds: &Bounds<Points>| {
                    if let Some(group) = &measure_group {
                        group.measure(id, column, bounds.size.width.0);
                    }
                })
                .child(props.children)
        }))
}

/// Controls at the row's end.
#[component]
pub fn ItemActions(props: ItemPartProps) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(props.children)
}

/// A row above the content, its ends apart.
#[component]
pub fn ItemHeader(props: ItemPartProps) -> impl IntoElement {
    header_row().child(props.children)
}

/// A row below the content, its ends apart.
#[component]
pub fn ItemFooter(props: ItemPartProps) -> impl IntoElement {
    header_row().child(props.children)
}

fn header_row() -> View {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
}

/// A line between items.
#[component]
pub fn ItemSeparator() -> impl IntoElement {
    view().accessible(false).h(px(1.0)).bg(color::border).my_2()
}

/// The props of [`ItemLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemLinkProps {
    /// Where it goes.
    pub href: Prop<SharedString>,
    /// What screen readers say.
    pub label: Prop<Option<SharedString>>,
    /// The link's text.
    pub children: Prop<Children>,
}

/// A link in a title: one line, medium.
#[component]
pub fn ItemLink(props: ItemLinkProps) -> impl IntoElement {
    nsh_base::link()
        .href(move || Some(props.href.get()))
        .accessibility_label(props.label)
        .min_w_0()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .rounded(radius_xs())
        .focus_visible(focus_ring_only)
        .child(title_text().child(props.children))
}

//! TodoList: agentui's `src/components/todo-list.tsx`, written by hand.
//! A plan flat in the conversation: its title and how many are done
//! (a bar and "2 of 5"), then its items, the one in progress medium with a
//! spinner, those done subtle and struck through.
// tsx2rs-override: src/components/todo-list.tsx#TodoList
// source-sha256: b23cf19264a47d7a0025848da1c45b01ed777cd1df42c1921cb193e107d4b8eb
// source-rev: 00d0a93

use nsh_core::{AccessibilityValue, LineHeight, prelude::*};

use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// agentui's `TodoItem["status"]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TodoStatus {
    /// `"pending"`: to do.
    #[default]
    Pending,
    /// `"running"`: in progress.
    Running,
    /// `"done"`.
    Done,
}

/// agentui's `TodoItem`: a thing to do.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TodoItem {
    /// Its id, unique in the list.
    pub id: SharedString,
    /// What is to be done, in the app's words.
    pub title: SharedString,
    /// Where it stands.
    pub status: TodoStatus,
}

/// agentui's `TodoListLabels["status"]`: each status, for screen readers.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct TodoStatusLabels {
    /// `"To do"`.
    #[prop(default = TodoStatusLabels::default().pending)]
    pub pending: SharedString,
    /// `"In progress"`.
    #[prop(default = TodoStatusLabels::default().running)]
    pub running: SharedString,
    /// `"Done"`.
    #[prop(default = TodoStatusLabels::default().done)]
    pub done: SharedString,
}

impl Default for TodoStatusLabels {
    fn default() -> Self {
        Self {
            pending: "To do".into(),
            running: "In progress".into(),
            done: "Done".into(),
        }
    }
}

impl TodoStatusLabels {
    fn of(&self, status: TodoStatus) -> SharedString {
        match status {
            TodoStatus::Pending => self.pending.clone(),
            TodoStatus::Running => self.running.clone(),
            TodoStatus::Done => self.done.clone(),
        }
    }
}

/// agentui's `TodoListLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct TodoListLabels {
    /// How many are done: `"2 of 5"`.
    #[prop(default = TodoListLabels::default().done)]
    pub done: crate::func::Func<dyn Fn(f64, f64) -> SharedString>,
    /// Each item's status, for screen readers.
    #[prop(default)]
    pub status: TodoStatusLabels,
}

impl Default for TodoListLabels {
    fn default() -> Self {
        Self {
            done: crate::func::Func(std::rc::Rc::new(|done: f64, items: f64| {
                SharedString::from(format!("{done} of {items}"))
            })
                as std::rc::Rc<dyn Fn(f64, f64) -> SharedString>),
            status: TodoStatusLabels::default(),
        }
    }
}

/// The props of [`TodoList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TodoListProps {
    /// Its title (agentui's default `"Plan"`).
    #[prop(default = "Plan".into())]
    pub title: Prop<SharedString>,
    /// Its items, in order.
    #[prop(default)]
    pub items: Prop<Vec<TodoItem>>,
    /// Custom content for an item whose plain title names the row.
    pub render_title: Prop<Option<Renderer<TodoItem>>>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<TodoListLabels>,
    /// Pre-formatted `labels.done(done, total)` override for TSX faces.
    pub done_label: Prop<Option<SharedString>>,
    /// Embedded inside a popover or sheet (no border or radius).
    #[prop(default)]
    pub embedded: Prop<bool>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `TodoList`.
#[component]
pub fn TodoList(props: TodoListProps) -> impl IntoElement {
    let done = computed(move || {
        props.items.with(|items| {
            items
                .iter()
                .filter(|i| i.status == TodoStatus::Done)
                .count()
        })
    });
    let count = computed(move || props.items.with(Vec::len));
    let said = move || {
        props
            .done_label
            .get()
            .unwrap_or_else(|| (props.labels.get().done)(done.get() as f64, count.get() as f64))
    };
    // In a popover, the popover's surface its edge: no border of its own, out to its edges.
    let in_popover = crate::slot::inside("popover-content");
    let header = view()
        .flex_row()
        .h_10()
        .items_center()
        .gap_2()
        .px_3()
        .child(
            glyph_stroked(|| IconName::CheckList, Some(IconTone::Muted), "2")
                .size_4()
                .flex_shrink_0(),
        )
        .child(
            text(move || props.title.get())
                .role(AccessibilityRole::Header)
                .accessibility_level(3)
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::NORMAL),
        )
        .child({
            let pct = move || {
                let n = count.get();
                if n == 0 {
                    0.0_f32
                } else {
                    (done.get() as f32 / n as f32) * 100.0
                }
            };
            view()
                .accessible(true)
                .role(AccessibilityRole::Progressbar)
                .optional_label(move || Some(said()))
                .accessibility_value(move || {
                    let p = pct();
                    Some(AccessibilityValue {
                        min: Some(0.0),
                        max: Some(100.0),
                        now: Some(p),
                        text: Some(std::sync::Arc::from(format!("{}%", p.round() as i32))),
                    })
                })
                .ml(Length::Auto)
                .w_12()
                .flex_shrink_0()
                .h(px(3.0))
                .rounded_full()
                .overflow_hidden()
                .style_with(|s| s.bg(color::border()))
                .child(
                    view()
                        .h_full()
                        .style_with(move |s| s.w(relative(pct() / 100.0)).bg(color::primary())),
                )
        })
        .child(text(said).flex_shrink_0().tabular_nums().style_with(|s| {
            s.text_size(px(number::text_xs()))
                .line_height(LineHeight::Points(px(number::leading_xs())))
                .text_color(color::subtle_foreground())
        }));
    let rows = each(
        move || props.items.get(),
        |item: &TodoItem| item.id.clone(),
        move |item, _| {
            let status = move || item.with(|i| i.status);
            view()
                .role(AccessibilityRole::Group)
                .flex_row()
                .min_h_8()
                .items_center()
                .gap_2()
                .px_3()
                .py_1()
                .optional_label(move || {
                    let label = props.labels.with(|l| l.status.of(status()));
                    Some(SharedString::from(format!(
                        "{label}: {}",
                        item.with(|i| i.title.clone())
                    )))
                })
                .style_with(move |s| match status() {
                    TodoStatus::Done => s.text_color(color::subtle_foreground()),
                    TodoStatus::Running => s.font_weight(FontWeight::MEDIUM),
                    TodoStatus::Pending => s,
                })
                .child(
                    when(
                        move || status() == TodoStatus::Running,
                        || {
                            crate::ui::spinner::spinner()
                                .size_4()
                                .flex_shrink_0()
                                .style_with(|s| s.text_color(color::foreground()))
                        },
                    )
                    .otherwise(move || {
                        let done = status() == TodoStatus::Done;
                        glyph_stroked(
                            move || {
                                if done {
                                    IconName::CheckmarkCircle02
                                } else {
                                    IconName::Circle
                                }
                            },
                            Some(IconTone::Muted),
                            "2",
                        )
                        .size_4()
                        .flex_shrink_0()
                        // A circle to do is fainter (agentui's `text-muted-foreground/60`).
                        .opacity(if done { 1.0 } else { 0.6 })
                    }),
                )
                .child(
                    view()
                        .min_w_0()
                        .child(
                            when(
                                move || props.render_title.get().is_some(),
                                move || {
                                    dynamic(move || {
                                        let value = item.get();
                                        props.render_title.get().map(|renderer| {
                                            renderer.render(value.id.clone(), value)
                                        })
                                    })
                                },
                            )
                            .otherwise(move || text(move || item.with(|i| i.title.clone()))),
                        )
                        .style_with(move |s| {
                            if status() == TodoStatus::Done {
                                s.line_through()
                                    .text_decoration_color(color::muted_foreground().opacity(0.5))
                            } else {
                                s
                            }
                        }),
                )
        },
    );
    view()
        .part_test_id(props.test_id)
        .flex_col()
        .w_full()
        .min_w_0()
        .optional_label(move || Some(props.title.get()))
        .style_with(move |s| {
            let s = s
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())));
            if props.embedded.get() {
                s
            } else if in_popover {
                s.mx(px(-12.0)).my(px(-12.0)).w(Length::Auto)
            } else {
                s.rounded(px(number::radius_xl()))
                    .border_1()
                    .border_color(color::border())
            }
        })
        .child(header)
        .child(
            view()
                .role(AccessibilityRole::List)
                .border_t(px(1.0))
                .py_1()
                .style_with(|s| s.border_color(color::border()))
                .child(rows),
        )
}

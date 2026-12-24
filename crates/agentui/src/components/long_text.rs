//! Long text with caller-formatted expansion labels.
// tsx2rs-override: src/components/long-text.tsx#LongRun
// source-sha256: 87776d2b61c7349f1c2dda8b6f53b474b483c0cec357788e2cc2300a3de8da51
// source-rev: af666c4

use nsh_core::prelude::*;

use super::copy_button::CopyButtonLabels;
use crate::ui::button::{ButtonSize, ButtonVariant};

use crate::{js, js::JsMatch};

/// agentui's `LongTextLabels`: its text and the functions that say a count, each agentui's `defaultLongTextLabels`'s unless given (a TSX caller's partial object, or a Rust caller's `..Default::default()`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct LongTextLabels {
    /// Its `longRunMore` (agentui's `defaultLongTextLabels`'s by default).
    #[prop(default = LongTextLabels::default().long_run_more)]
    pub long_run_more: crate::func::Func<dyn Fn(f64) -> SharedString>,
    /// Its `longRunCopy` (agentui's `defaultLongTextLabels`'s by default).
    #[prop(default = LongTextLabels::default().long_run_copy)]
    pub long_run_copy: SharedString,
}

impl Default for LongTextLabels {
    fn default() -> Self {
        Self {
            long_run_more: crate::func::Func(std::rc::Rc::new(move |characters: f64| {
                SharedString::from(format!(
                    "Show {} more {}",
                    js::locale_number(characters),
                    if characters == 1.0 {
                        SharedString::from("character")
                    } else {
                        SharedString::from("characters")
                    }
                ))
            })
                as std::rc::Rc<dyn Fn(f64) -> SharedString>),
            long_run_copy: SharedString::from("Copy all"),
        }
    }
}

/// agentui's `runHead`.
const RUN_HEAD: f64 = 512.0;

/// agentui's `runStep`.
const RUN_STEP: f64 = 16384.0;

/// agentui's `longRun`.
const LONG_RUN: f64 = 1024.0;

/// agentui's `longRunPattern`.
static LONG_RUN_PATTERN: std::sync::LazyLock<crate::js::Pattern> = std::sync::LazyLock::new(|| {
    crate::js::Pattern::new(
        &SharedString::from(format!("\\S{{{},}}", LONG_RUN + 1.0)),
        "g",
    )
});

/// What [`LongText`]'s render builds: its lists of elements and the values its JSX reads.
#[derive(Clone, PartialEq, Default)]
struct LongTextBuilt {
    parts: Vec<(crate::keyed::Key, LongTextParts)>,
    /// Which return ended the build (0: the last).
    ret: u8,
    ret_text: SharedString,
}

/// The rows of [`LongText`]'s `parts`, as its render pushes them: each element's values.
#[derive(Clone, PartialEq)]
enum LongTextParts {
    Text(SharedString),
    LongRun { r#match: JsMatch },
}

/// The props of [`LongRun`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LongRunProps {
    /// Localized expansion text for the remaining character count.
    pub format_labels: Prop<Option<crate::func::FormatLabels>>,
    /// agentui's `text`.
    pub text: Prop<SharedString>,
    /// agentui's `plain` (default `false`).
    #[prop(default)]
    pub plain: Prop<bool>,
    /// agentui's `labels`: its words, agentui's `defaultLongTextLabels` unless given.
    #[prop(default)]
    pub labels: Prop<LongTextLabels>,
}

/// agentui's `LongRun`.
#[component]
pub fn LongRun(props: LongRunProps) -> impl IntoElement {
    let shown = signal::<f64>(RUN_HEAD);
    let updates = crate::func::LabelUpdates::new();
    let localized = computed(move || {
        let mut labels = props.labels.get();
        if let Some(format) = props
            .format_labels
            .get()
            .and_then(|labels| labels.formatter(updates, "longRunMore"))
        {
            let default = labels.long_run_more;
            labels.long_run_more = crate::func::Func(std::rc::Rc::new(move |count: f64| {
                format(count.to_string(), String::new(), default(count))
            }));
        }
        labels
    });
    let rest = move || -> f64 { (js::len(&props.text.get())) - shown.get() };
    view()
        .child(
            when(
                move || rest() > 0.0,
                move || {
                    nsh_core::prelude::text(move || {
                        js::slice(&props.text.get(), 0.0, Some(shown.get()))
                    })
                },
            )
            .otherwise(move || nsh_core::prelude::text(move || props.text.get())),
        )
        .child(when(
            move || rest() > 0.0,
            move || {
                [
                    view()
                        .accessibility_elements_hidden(true)
                        .child("…")
                        .into_element(),
                    when(move || props.plain.get(), move || view().hidden())
                        .otherwise(move || {
                            view()
                                .ms_1()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .align_middle()
                                .whitespace_nowrap()
                                .child(
                                    crate::ui::button::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Xs)
                                        .on_press(move || {
                                            {
                                                let was = shown.get_untracked();
                                                shown.set(was + RUN_STEP)
                                            };
                                        })
                                        .child(text(move || {
                                            (localized.get().long_run_more)(rest())
                                        })),
                                )
                                .child(
                                    super::copy_button::copy_button()
                                        .value(props.text)
                                        .size(ButtonSize::IconXs)
                                        .labels(move || CopyButtonLabels {
                                            copy: props.labels.get().long_run_copy,
                                            ..Default::default()
                                        }),
                                )
                        })
                        .into_element(),
                ]
            },
        ))
}

/// The props of [`LongText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LongTextProps {
    /// Localized expansion text shared by the runs in this text.
    pub format_labels: Prop<Option<crate::func::FormatLabels>>,
    /// Its text.
    pub children: Prop<SharedString>,
    /// agentui's `labels`: its words, agentui's `defaultLongTextLabels` unless given.
    #[prop(default)]
    pub labels: Prop<LongTextLabels>,
}

/// agentui's `LongText`.
#[component]
pub fn LongText(props: LongTextProps) -> impl IntoElement {
    let all = move || -> LongTextLabels { props.labels.get() };
    let built = computed(move || -> LongTextBuilt {
        let mut parts: Vec<(crate::keyed::Key, LongTextParts)> = Vec::new();
        let mut at: f64 = 0.0;
        for r#match in (js::match_all(&props.children.get(), &LONG_RUN_PATTERN)).iter() {
            if (r#match).index > at {
                parts.push((
                    crate::keyed::Key::index(0, parts.len()),
                    LongTextParts::Text(js::slice(
                        &props.children.get(),
                        at,
                        Some((r#match).index),
                    )),
                ));
            }
            parts.push((
                crate::keyed::Key::number(1, (r#match).index),
                LongTextParts::LongRun {
                    r#match: r#match.clone(),
                },
            ));
            at = (r#match).index + js::len(&((r#match).group(0)));
        }
        if at == 0.0 {
            return LongTextBuilt {
                parts,
                ret: 1,
                ret_text: props.children.get(),
            };
        }
        if at < js::len(&props.children.get()) {
            parts.push((
                crate::keyed::Key::index(0, parts.len()),
                LongTextParts::Text(js::slice(&props.children.get(), at, None)),
            ));
        }
        LongTextBuilt {
            parts,
            ret: 0,
            ret_text: Default::default(),
        }
    });
    when(
        move || js::len(&props.children.get()) <= LONG_RUN,
        move || nsh_core::prelude::text(move || props.children.get()),
    )
    .otherwise(move || {
        when(
            move || built.with(|b| b.ret == 1),
            move || nsh_core::prelude::text(move || built.with(|b| b.ret_text.clone())),
        )
        .otherwise(move || {
            [each(
                move || built.with(|b| b.parts.clone()),
                |it: &(crate::keyed::Key, LongTextParts)| it.0.clone(),
                move |piece, _| match piece.with_untracked(|p| p.0.shape) {
                    0 => nsh_core::prelude::text(move || {
                        piece.with(|p| match &p.1 {
                            LongTextParts::Text(v) => v.clone(),
                            _ => unreachable!(),
                        })
                    })
                    .into_element(),
                    _ => self::long_run()
                        .format_labels(props.format_labels)
                        .text(move || {
                            (piece.with(|p| match &p.1 {
                                LongTextParts::LongRun { r#match: v, .. } => v.clone(),
                                _ => unreachable!(),
                            }))
                            .group(0)
                        })
                        .labels(all)
                        .into_element(),
                },
            )
            .into_element()]
        })
    })
}

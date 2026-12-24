//! ToolCallData: agentui's `src/components/tool-call-data.tsx`, written by
//! hand: a tool
//! call's input or output to read, a JSON object as its fields, on
//! agentui's CodeBlock.
// tsx2rs-override: src/components/tool-call-data.tsx#ToolCallData
// source-sha256: 3f10fd8e4afc8251157a080a6a1cef0660dc8634bf81f6d4d17a5feaca6b1bb1
// source-rev: 00d0a93
// tsx2rs-override: src/components/tool-call-data.tsx#FieldValue
// source-sha256: 952799af77a18b016532376b5ba62771446e725b7637050b9c2ad60cab909944
// source-rev: 00d0a93
// tsx2rs-override: src/components/tool-call-data.tsx#JsonBlock
// source-sha256: 7b5a5b966831b3420f9d0dd0930ef16b0dd2a1e4d3137503a3ce0bd91f259a13
// source-rev: 00d0a93

use nsh_core::{LineHeight, prelude::*};

use crate::components::clamp::{ClampLabels, clamp};
use crate::components::copy_button::CopyButtonLabels;
use crate::conversation::json::{Json, parse, parse_json};
use crate::ui::code_block::{
    CodeBlockSize, code_block, code_block_actions, code_block_content, code_block_copy_button,
    code_block_footer, code_block_header, code_block_title,
};
use crate::ui::icon::{IconName, icon};
use crate::ui::text::{TextSize, TextTone, TextWeight, plain_text};
use crate::ui::toggle::{ToggleSize, toggle};

/// agentui's `ToolCallDataLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ToolCallDataLabels {
    /// The header's toggle between the fields and the JSON as it came.
    #[prop(default = ToolCallDataLabels::default().raw)]
    pub raw: SharedString,
    /// Copy.
    #[prop(default = ToolCallDataLabels::default().copy)]
    pub copy: SharedString,
    /// Copied.
    #[prop(default = ToolCallDataLabels::default().copied)]
    pub copied: SharedString,
    /// Copying was refused.
    #[prop(default = ToolCallDataLabels::default().failed)]
    pub failed: SharedString,
    /// A field whose value is an empty string.
    #[prop(default = ToolCallDataLabels::default().empty)]
    pub empty: SharedString,
    /// A long value's "Show all" and its length.
    #[prop(default)]
    pub clamp: ClampLabels,
}

impl Default for ToolCallDataLabels {
    fn default() -> Self {
        Self {
            raw: "Raw JSON".into(),
            copy: "Copy".into(),
            copied: "Copied".into(),
            failed: "Could not copy".into(),
            empty: "Empty".into(),
            clamp: ClampLabels::default(),
        }
    }
}

/// Pre-formatted Clamp count labels for a single JSON string field (for TSX faces).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ToolCallFieldLabels {
    /// The JSON field name.
    pub key: SharedString,
    /// Override for `labels.clamp.lines(n)`.
    pub lines_label: Option<SharedString>,
    /// Override for `labels.clamp.words(n)`.
    pub words_label: Option<SharedString>,
}

/// The props of [`ToolCallData`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallDataProps {
    /// What was sent or came back, as text: JSON or not.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// `value` is a JSON value's text (agentui's non-string `value`), not
    /// text that may be JSON.
    #[prop(default)]
    pub structured: Prop<bool>,
    /// Whose it is: "Input", "Output".
    pub title: Prop<Option<SharedString>>,
    /// Custom title element, over `title`.
    pub title_slot: Prop<Option<Slot>>,
    /// Text that is not a JSON object: its language (default "text";
    /// "ansi" for a terminal's, its lines not wrapped).
    #[prop(default = SharedString::from("text"))]
    pub language: Prop<SharedString>,
    /// Under it, e.g. that it was cut short.
    pub note: Prop<Option<SharedString>>,
    /// Custom note element, over `note`.
    pub note_slot: Prop<Option<Slot>>,
    /// Before the toggle and copy, e.g. a button that opens it beside.
    pub actions: Prop<Option<Slot>>,
    /// Showing the JSON as it came rather than its fields (controlled).
    pub raw: Prop<Option<bool>>,
    /// Showing the JSON as it came at first.
    #[prop(default)]
    pub default_raw: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ToolCallDataLabels>,
    /// Optional per-field pre-formatted Clamp line/word labels (for TSX faces).
    #[prop(default)]
    pub field_labels: Prop<Vec<ToolCallFieldLabels>>,
    /// Its test id; `<id>:fields` and `<id>:value:<key>` are its parts'.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// What [`ToolCallData`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolCallDataEvent {
    /// The reader switched between the fields and the raw JSON.
    #[args(raw)]
    RawChange(bool),
    /// A string field's Clamp measured its total lines.
    #[args(key, lines)]
    FieldMeasure(SharedString, f64),
}

/// agentui's `JsonBlock`: a JSON value formatted and colored, folding past
/// 8 lines.
fn json_block(value: &Json) -> impl IntoElement + use<> {
    let code = SharedString::from(value.pretty());
    code_block().size(CodeBlockSize::Sm).lines(Some(8)).child(
        code_block_content()
            .wrap(true)
            .language(Some(SharedString::from("json")))
            .text(Some(code)),
    )
}

/// agentui's `FieldValue`: text as text, its lines kept, cut to 6 lines
/// over "Show all"; a number, true, false or null as code; an object or an
/// array, or text that is one in JSON, a JSON block.
fn field_value(
    key: SharedString,
    value: &Json,
    labels: Prop<ToolCallDataLabels>,
    field_labels: Prop<Vec<ToolCallFieldLabels>>,
    cx: Scope<ToolCallDataEvent>,
) -> AnyElement {
    match value {
        Json::Str(s) => {
            if let Some(parsed) = parse_json(s) {
                return json_block(&parsed).into_element();
            }
            if s.is_empty() {
                return plain_text(
                    move || labels.get().empty,
                    TextSize::Xs,
                    TextTone::Subtle,
                    TextWeight::Normal,
                    false,
                )
                .italic()
                .into_element();
            }
            let s = SharedString::from(s.clone());
            let key_lines = key.clone();
            let key_words = key.clone();
            let key_measure = key;
            clamp()
                .lines(6.0)
                .plain(Some(s.clone()))
                .labels(move || labels.get().clamp)
                .lines_label(move || {
                    field_labels.with(|all| {
                        all.iter()
                            .find(|fl| fl.key == key_lines)
                            .and_then(|fl| fl.lines_label.clone())
                    })
                })
                .words_label(move || {
                    field_labels.with(|all| {
                        all.iter()
                            .find(|fl| fl.key == key_words)
                            .and_then(|fl| fl.words_label.clone())
                    })
                })
                .on_measure(move |n: &f64| {
                    cx.emit(ToolCallDataEvent::FieldMeasure(key_measure.clone(), *n));
                })
                .child(
                    // agentui's `text-xs/5` (12/20): matches Clamp's 20pt line metric.
                    text(s).style_with(|s| {
                        s.text_size(px(crate::theme::number::text_xs()))
                            .line_height(LineHeight::Points(px(20.0)))
                            .text_color(crate::theme::color::foreground())
                    }),
                )
                .into_element()
        }
        Json::Arr(_) | Json::Obj(_) => json_block(value).into_element(),
        scalar => text(SharedString::from(scalar.to_js_string()))
            .style_with(|s| {
                s.text_size(px(crate::theme::number::text_xs()))
                    .line_height(LineHeight::Points(px(20.0)))
                    .text_color(crate::theme::color::foreground())
                    .font_family(crate::ui::text::mono_family())
            })
            .into_element(),
    }
}

/// What it shows: its fields, its text, or its JSON as it came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    Fields,
    Text,
    Raw,
}

/// agentui's `ToolCallData`: a tool call's input or output to read. A JSON
/// object (as text or a value) is its fields, each its key beside its
/// value (over it where narrower than 384 points, agentui's `@sm`); other
/// text is text in `language`, folding past 12 lines. Its header has its
/// title, the app's actions, a toggle to the JSON as it came and copy,
/// which copies it as it came.
#[component]
pub fn ToolCallData(props: ToolCallDataProps, cx: Scope<ToolCallDataEvent>) -> impl IntoElement {
    let own_raw = signal(untracked(|| props.default_raw.get()));
    let raw = computed(move || props.raw.get().unwrap_or_else(|| own_raw.get()));
    let parsed = computed(move || {
        props.value.with(|v| {
            if props.structured.get() {
                parse(v)
            } else {
                parse_json(v)
            }
        })
    });
    let fields = computed(move || {
        parsed.with(|p| match p {
            Some(Json::Obj(fields)) if !fields.is_empty() => Some(fields.clone()),
            _ => None,
        })
    });
    let shown = computed(move || {
        if fields.with(Option::is_some) && !raw.get() {
            Shown::Fields
        } else if parsed.with(Option::is_none) {
            Shown::Text
        } else {
            Shown::Raw
        }
    });
    let set_raw = move |next: bool| {
        own_raw.set(next);
        cx.emit(ToolCallDataEvent::RawChange(next));
    };
    // Narrower than agentui's `@sm` (24rem), a key goes over its value.
    let wide = signal(true);
    let part =
        move |suffix: &str| untracked(|| props.test_id.get()).map(|id| format!("{id}:{suffix}"));
    let header = code_block_header()
        .child(when(
            move || props.title_slot.with(Option::is_some),
            move || code_block_title().child(props.title_slot.place(|e| e)),
        ))
        .child(when(
            move || props.title_slot.with(Option::is_none) && props.title.with(Option::is_some),
            move || code_block_title().child(text(move || props.title.get().unwrap_or_default())),
        ))
        .child(
            code_block_actions()
                .child(when(
                    move || props.actions.with(Option::is_some),
                    move || props.actions.place(|e| e),
                ))
                .child(when(
                    move || fields.with(Option::is_some),
                    move || {
                        toggle()
                            .size(ToggleSize::Sm)
                            .accessibility_label(move || Some(props.labels.get().raw))
                            .pressed(move || Some(raw.get()))
                            .on_pressed_change(move |pressed: &bool| set_raw(*pressed))
                            .tooltip(
                                crate::ui::tooltip::tooltip()
                                    .child(text(move || props.labels.get().raw)),
                            )
                            .child(icon().name(IconName::Code))
                    },
                ))
                .child(
                    code_block_copy_button()
                        .value(move || props.value.get())
                        .labels(move || {
                            let l = props.labels.get();
                            CopyButtonLabels {
                                copy: l.copy,
                                copied: l.copied,
                                failed: l.failed,
                            }
                        }),
                ),
        );
    let body = when(
        move || shown.get() == Shown::Fields,
        move || {
            view()
                .when_some(part("fields"), |e, id| e.test_id(&id))
                .flex_col()
                .on_layout(move |b: &Bounds<Points>| {
                    let w = b.size.width.0 >= 384.0;
                    if w != wide.get_untracked() {
                        wide.set(w);
                    }
                })
                .child(each(
                    move || fields.get().unwrap_or_default(),
                    |f: &(String, Json)| f.0.clone(),
                    move |field, i| {
                        let key = untracked(|| field.with(|f| f.0.clone()));
                        view()
                            .flex_col()
                            .min_w_0()
                            .gap_0p5()
                            .px_3()
                            .py_2()
                            .style_with(move |s| {
                                let s = if i.get() > 0 {
                                    s.border_t_1().border_color(crate::theme::color::border())
                                } else {
                                    s
                                };
                                if wide.get() { s.flex_row().gap_3() } else { s }
                            })
                            .child(
                                plain_text(
                                    SharedString::from(key.clone()),
                                    TextSize::Xs,
                                    TextTone::Muted,
                                    TextWeight::Normal,
                                    false,
                                )
                                .font_family(crate::ui::text::mono_family())
                                .style_with(move |s| {
                                    if wide.get() {
                                        s.w_28().flex_shrink_0()
                                    } else {
                                        s
                                    }
                                }),
                            )
                            .child(
                                view()
                                    .when_some(part(&format!("value:{key}")), |e, id| {
                                        e.test_id(&id)
                                    })
                                    .min_w_0()
                                    .flex_1()
                                    .child(dynamic(move || {
                                        field.with(|f| {
                                            field_value(
                                                SharedString::from(f.0.clone()),
                                                &f.1,
                                                props.labels,
                                                props.field_labels,
                                                cx,
                                            )
                                        })
                                    })),
                            )
                    },
                ))
        },
    )
    .otherwise(move || {
        let code = computed(move || match parsed.get() {
            Some(json) => SharedString::from(json.pretty()),
            // In `language` ("ansi": a terminal's colors, its escapes not shown).
            None => props.value.get(),
        });
        code_block_content()
            .wrap(move || shown.get() == Shown::Raw || props.language.with(|l| l == "text"))
            .language(move || {
                Some(if parsed.with(Option::is_some) {
                    SharedString::from("json")
                } else {
                    props.language.get()
                })
            })
            .text(move || Some(code.get()))
    });
    code_block()
        .size(CodeBlockSize::Sm)
        .lines(move || {
            if shown.get() == Shown::Fields {
                None
            } else {
                Some(12)
            }
        })
        .test_id(props.test_id)
        .child(header)
        .child(body)
        .child(when(
            move || props.note_slot.with(Option::is_some),
            move || code_block_footer().child(props.note_slot.place(|e| e)),
        ))
        .child(when(
            move || props.note_slot.with(Option::is_none) && props.note.with(Option::is_some),
            move || code_block_footer().child(text(move || props.note.get().unwrap_or_default())),
        ))
}

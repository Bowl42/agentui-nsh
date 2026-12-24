//! The expanded editor (agentui's `expanded`): once the text is past its
//! eight lines, a button at the text's top end (⌘⇧E, Ctrl+Shift+E) makes
//! the composer tall, with a header of the draft's words and Write and
//! Preview tabs, the preview the text as Markdown; Collapse (or Escape)
//! goes back. Return breaks the line while it is expanded.

use nsh_core::keymap::{OverFocused, When};

use super::*;
use crate::scroll::scroll;
use crate::ui::tabs::{tabs, tabs_list, tabs_trigger};

/// The expanded editor's height: agentui's `min(40rem, 80dvh)`, less an
/// on-screen keyboard.
pub(super) fn height() -> f32 {
    let h = window().height.0 - keyboard_height().0;
    (h * 0.8).clamp(240.0, 640.0)
}

fn count_words(text: &str) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    #[cfg(target_vendor = "apple")]
    if !text.is_ascii() {
        use objc2_core_foundation::{
            CFRange, CFString, CFStringTokenizer, kCFStringTokenizerUnitWordBoundary,
        };
        let string = CFString::from_str(text);
        let range = CFRange {
            location: 0,
            length: string.length(),
        };
        let tokenizer = unsafe {
            CFStringTokenizer::new(
                None,
                Some(&string),
                range,
                kCFStringTokenizerUnitWordBoundary,
                None,
            )
        };
        if let Some(tokenizer) = tokenizer {
            let units: Vec<_> = text.encode_utf16().collect();
            let mut count = 0;
            while !tokenizer.advance_to_next_token().is_empty() {
                let part = tokenizer.current_token_range();
                let start = part.location as usize;
                let end = start + part.length as usize;
                if char::decode_utf16(units[start..end].iter().copied())
                    .flatten()
                    .any(char::is_alphanumeric)
                {
                    count += 1;
                }
            }
            return count;
        }
    }
    text.unicode_words().count()
}

/// The shortcut, as the platform writes it.
fn shortcut() -> &'static str {
    match os() {
        nsh_core::platform::Os::MacOs | nsh_core::platform::Os::Ios => "⌘⇧E",
        _ => "Ctrl+Shift+E",
    }
}

/// Opens or closes it, the focus back in the text.
pub(super) fn toggle(c: ComposerCx) {
    c.expanded.set(!c.expanded.get_untracked());
    c.preview.set(false);
    // The button that did it may go; the writing goes on (agentui's
    // `setExpanded`), now and once the text box has its new size.
    c.focus();
    request_animation_frame(move |_| c.focus());
}

/// Its keys: ⌘⇧E and Ctrl+Shift+E while the text has the focus or it is
/// expanded.
pub(super) fn keys(c: ComposerCx, expandable: Memo<bool>) {
    effect(move || {
        if c.disabled.get() || !expandable.get() || (!c.editor_focused.get() && !c.expanded.get()) {
            return;
        }
        for key in ["meta+shift+e", "ctrl+shift+e"] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    over_focused: OverFocused::Always,
                    ..Default::default()
                },
                move |_| toggle(c),
            );
        }
    });
    // In the preview, Escape goes back too (the text has no focus there).
    effect(move || {
        if !c.expanded.get() || !c.preview.get() {
            return;
        }
        on_key_with(
            "escape",
            KeyOptions {
                when: When::Always,
                over_focused: OverFocused::Always,
                ..Default::default()
            },
            move |_| toggle(c),
        );
    });
}

/// The expand (or collapse) button: 24 points, 40 to a finger.
fn button_of(c: ComposerCx, collapse: bool) -> nsh_base::ButtonElement {
    let touch = idiom() != Idiom::Desktop;
    let label = move || {
        let l = c.labels.get();
        if collapse { l.collapse } else { l.expand }
    };
    nsh_base::button()
        .accessibility_label(move || Some(label()))
        .accessibility_description(move || {
            SharedString::from(format!("{} · {}", label(), shortcut()))
        })
        .size(px(if touch { 40.0 } else { 24.0 }))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(crate::theme::number::radius_md()))
        .text_color(color::muted_foreground)
        .hover(|s| s.style_with(|s| s.text_color(color::foreground()).bg(color::muted())))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .on_press(move || toggle(c))
        .child(
            glyph_stroked(
                move || {
                    if collapse {
                        IconName::ArrowShrink02
                    } else {
                        IconName::ArrowExpand01
                    }
                },
                None,
                "2",
            )
            .size(px(14.0)),
        )
}

/// Expand, at the text's top end while it is past its height.
pub(super) fn expand_button(c: ComposerCx, expandable: Memo<bool>) -> impl IntoElement {
    when(
        move || expandable.get() && c.overflowing.get() && !c.expanded.get() && !c.line.get(),
        move || button_of(c, false).absolute().top_2().right_2(),
    )
}

/// The expanded editor's header: "Draft · 12 words", Write and Preview,
/// Collapse.
pub(super) fn header(c: ComposerCx) -> impl IntoElement {
    when(
        move || c.expanded.get(),
        move || {
            let words = move || {
                let l = c.labels.get();
                let count = c.word_count.get().unwrap_or_else(|| {
                    let raw = c.value.with(|v| composer_text(v));
                    match c.count_words.get() {
                        Some(f) => f(SharedString::from(raw)),
                        None => count_words(&raw) as f64,
                    }
                });
                format!("{} · {}", l.draft, (l.words)(count))
            };
            view()
                .test_id(&c.id("expanded-header"))
                .flex_row()
                .h_11()
                .w_full()
                .flex_shrink_0()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(color::border)
                .ps_4()
                .pe_2()
                .text_size(px(crate::theme::number::text_2sm()))
                .text_color(color::muted_foreground)
                .child(text(words))
                .child(view().flex_1())
                .child(
                    tabs()
                        .value(move || {
                            Some(SharedString::from(if c.preview.get() {
                                "preview"
                            } else {
                                "write"
                            }))
                        })
                        .on_value_change(move |v: &SharedString| {
                            let preview = v.as_ref() == "preview";
                            c.preview.set(preview);
                            if !preview {
                                request_animation_frame(move |_| c.focus());
                            }
                        })
                        .child(
                            tabs_list()
                                .child(
                                    tabs_trigger()
                                        .value("write")
                                        .child(text(move || c.labels.get().write)),
                                )
                                .child(
                                    tabs_trigger()
                                        .value("preview")
                                        .child(text(move || c.labels.get().preview)),
                                ),
                        ),
                )
                .child(button_of(c, true))
        },
    )
}

/// The preview: the text as Markdown, in the text's place.
pub(super) fn preview(c: ComposerCx) -> impl IntoElement {
    when(
        move || c.expanded.get() && c.preview.get(),
        move || {
            scroll()
                .test_id(&c.id("preview"))
                .w_full()
                .style_with(|s| s.h(px(height())))
                .child(
                    view().px_6().py_6().child(
                        crate::components::markdown::markdown()
                            .heading_offset(c.preview_heading_offset)
                            .math(c.preview_math)
                            .code_wrap(c.preview_code_wrap)
                            .children(move || {
                                SharedString::from(c.value.with(|v| composer_markdown(v)))
                            }),
                    ),
                )
        },
    )
}

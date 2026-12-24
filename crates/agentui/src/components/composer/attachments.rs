//! ComposerAttachments: agentui's row of the message's files over the text
//!: images as 64-point tiles
//! that scroll on their own line, other files as 44-point cards (or, the
//! `Chip` variant, 24-point chips), as many as fit on one line and a "+N"
//! that shows the rest. A file's upload is its state: a ring over its
//! picture or icon while it uploads (turning when its progress is not
//! known), a mark and a dashed edge when it failed, with Retry. Backspace
//! or Delete on a file removes it, the focus going to the one in its
//! place, or to the text.
// tsx2rs-override: src/components/composer.tsx#ComposerAttachments
// source-sha256: 0e37a7acf98b988646383f9e7c06726447536b5d71a0bfc4916cb7e6f5d5468b
// source-rev: 00d0a93

use std::collections::HashMap;

use nsh_core::keymap::{OverFocused, When};

use nsh_core::element::{ImageSrc, ReadSignal};

use super::*;
use crate::scroll::scroll;

/// How the files show (agentui's `variant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerAttachmentsVariant {
    /// Images as tiles, other files as cards (default).
    #[default]
    Card,
    /// Every file a chip, as in a line of text.
    Chip,
}

/// The props of [`ComposerAttachments`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerAttachmentsProps {
    /// How the files show.
    #[prop(default)]
    pub variant: Prop<ComposerAttachmentsVariant>,
}

/// A card's width (the TSX library's: agentui's hug their words, up to 256).
const CARD: f32 = 152.0;

/// What a file's upload says: uploading (its progress, `None` unknown),
/// failed (why), or nothing.
#[derive(Debug, Clone, PartialEq)]
enum Upload {
    Uploading(Option<f64>),
    Failed(SharedString),
    Done,
}

fn upload_of(a: &ComposerAttachment) -> Upload {
    match &a.upload {
        None => Upload::Done,
        Some(u) => match (&u.error, u.progress) {
            (Some(e), _) => Upload::Failed(e.clone()),
            (None, Some(p)) if p >= 1.0 => Upload::Done,
            (None, p) => Upload::Uploading(p),
        },
    }
}

/// Its state's words: why it failed, how far it uploaded, or its detail
/// (agentui's `attachmentStatus`).
fn status_of(a: &ComposerAttachment, labels: &ComposerLabels) -> Option<SharedString> {
    match upload_of(a) {
        Upload::Failed(e) => Some(e),
        Upload::Uploading(p) => Some(
            a.upload
                .as_ref()
                .and_then(|u| u.status.clone())
                .unwrap_or_else(|| (labels.uploading)(p)),
        ),
        Upload::Done => a.detail.clone(),
    }
}

/// A file's icon by its type and name (agentui's `AttachmentIcon`).
pub(super) fn icon_of(a: &ComposerAttachment) -> IconName {
    let kind = a.mime.as_deref().unwrap_or_default();
    let name = a.name.to_lowercase();
    let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
    if kind.starts_with("image/") {
        IconName::Image01
    } else if kind.starts_with("video/") {
        IconName::FileVideo
    } else if kind.starts_with("audio/") {
        IconName::FileAudio
    } else if kind == "text/plain" {
        IconName::Text
    } else if matches!(ext, "csv" | "tsv" | "xls" | "xlsx") {
        IconName::Csv01
    } else if matches!(ext, "zip" | "tar" | "gz" | "tgz" | "7z" | "rar") {
        IconName::FileZip
    } else if matches!(
        ext,
        "ts" | "tsx"
            | "js"
            | "jsx"
            | "mjs"
            | "cjs"
            | "py"
            | "rs"
            | "go"
            | "rb"
            | "java"
            | "kt"
            | "swift"
            | "c"
            | "cc"
            | "cpp"
            | "h"
            | "cs"
            | "php"
            | "sh"
            | "json"
            | "yml"
            | "yaml"
            | "toml"
            | "css"
            | "htm"
            | "html"
    ) {
        IconName::FileScript
    } else if kind == "application/pdf" || ext == "pdf" {
        IconName::Pdf01
    } else if matches!(ext, "md" | "txt" | "doc" | "docx" | "rtf") {
        IconName::Note01
    } else {
        IconName::File01
    }
}

/// An upload's ring, 20 points, from the top clockwise; not known how far,
/// a quarter of it turning (agentui's `ProgressRing`).
fn ring(c: ComposerCx, id: &str, progress: Option<f64>) -> View {
    let length = 2.0 * std::f64::consts::PI * 6.5;
    let shown = progress.unwrap_or(0.25);
    let circle = |dash: Option<f64>| {
        let dash = dash
            .map(|d| {
                format!(
                    r#" stroke-linecap="{}" stroke-dasharray="{} {length}""#,
                    if d > 0.0 { "round" } else { "butt" },
                    d * length
                )
            })
            .unwrap_or_default();
        ImageSrc::svg_markup(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none"><g transform="rotate(-90 8 8)"><circle cx="8" cy="8" r="6.5" stroke-width="2" stroke="currentColor"{dash}/></g></svg>"#
        ))
    };
    let label = untracked(|| (c.labels.get().uploading)(progress));
    let v = view()
        .test_id(id)
        .role(AccessibilityRole::Progressbar)
        .optional_label(move || Some(label.clone()))
        .relative()
        .size_5()
        .child(
            svg(circle(None))
                .absolute()
                .inset_0()
                .text_color(color::border),
        )
        .child(
            svg(circle(Some(shown)))
                .absolute()
                .inset_0()
                .text_color(color::muted_foreground),
        );
    if progress.is_none() && !reduce_motion() {
        v.animate_spin()
    } else {
        v
    }
}

/// A small square button of a chip or card: retry, remove (agentui's
/// `RowButton`).
fn row_button(label: SharedString, icon: IconName) -> nsh_base::ButtonElement {
    nsh_base::button()
        .accessibility_label(move || Some(label.clone()))
        .relative()
        .size_5()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(crate::theme::number::radius_xs()))
        .text_color(color::muted_foreground)
        .hover(|s| s.style_with(|s| s.bg(color::accent()).text_color(color::foreground())))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .child(glyph_stroked(move || icon, None, "2").size(px(12.0)))
}

/// agentui's `ComposerAttachments`: the value's files over the text.
#[component]
pub fn ComposerAttachments(props: ComposerAttachmentsProps) -> impl IntoElement {
    let c = composer_cx();
    let touch = idiom() != Idiom::Desktop;
    let cards = move || props.variant.get() == ComposerAttachmentsVariant::Card;
    let files = computed(move || {
        c.value
            .get()
            .into_iter()
            .filter_map(|p| p.attachment)
            // Those in the text are its chips.
            .filter(|a| {
                c.placement.get() == ComposerPlacement::Row || c.row.with(|r| r.contains(&a.id))
            })
            .collect::<Vec<_>>()
    });
    let tiles = computed(move || {
        if cards() {
            files.with(|f| f.iter().filter(|a| a.preview.is_some()).cloned().collect())
        } else {
            Vec::new()
        }
    });
    let rest = computed(move || {
        let cards = cards();
        files.with(|f| {
            f.iter()
                .filter(|a| !cards || a.preview.is_none())
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    // How many fit on the line with the "+N": measured widths, the line's.
    let line = signal(0.0f32);
    let widths = stored(HashMap::<SharedString, f32>::new());
    let measured = signal(0u32);
    let more_width = signal(48.0f32);
    let unfolded = signal(0usize);
    let shown = computed(move || {
        measured.get();
        let all = rest.with(Vec::len);
        if all <= unfolded.get() {
            return all;
        }
        let room = line.get();
        if room <= 0.0 {
            return all;
        }
        let (mut used, mut count) = (0.0f32, 0usize);
        for (i, a) in rest.get().iter().enumerate() {
            let w = if cards() {
                CARD
            } else {
                widths.with(|w| w.get(&a.id).copied().unwrap_or(CARD))
            };
            let next = w + if i > 0 { 8.0 } else { 0.0 };
            let more = if i + 1 < all {
                8.0 + more_width.get()
            } else {
                0.0
            };
            if i > 0 && used + next + more > room {
                break;
            }
            used += next;
            count += 1;
        }
        count.max(1)
    });
    let hidden = move || rest.with(Vec::len) - shown.get();
    // Each file's focus target, and the file that has the focus.
    let targets = stored(HashMap::<SharedString, ElementRef>::new());
    let focused = signal(None::<SharedString>);
    let order = move || {
        let mut ids: Vec<SharedString> = tiles.with(|t| t.iter().map(|a| a.id.clone()).collect());
        let n = untracked(|| shown.get());
        ids.extend(rest.with(|r| r.iter().take(n).map(|a| a.id.clone()).collect::<Vec<_>>()));
        ids
    };
    // The focus waits for the file to be gone from the value (the app's
    // value may come a frame later), then goes to the one chosen.
    let refocus = stored(None::<(SharedString, Option<SharedString>)>);
    effect(move || {
        let gone = files.with(|f| {
            refocus.with(|r| {
                r.as_ref()
                    .is_some_and(|(id, _)| !f.iter().any(|a| a.id == *id))
            })
        });
        if !gone {
            return;
        }
        let next = refocus.replace(None).and_then(|(_, next)| next);
        request_animation_frame(move |_| {
            match next.and_then(|id| targets.with(|t| t.get(&id).copied())) {
                Some(r) => r.focus(),
                None => c.focus(),
            }
        });
    });
    let remove = move |id: SharedString| {
        // The focus goes to the file in its place (or before it), or to
        // the text, chosen now.
        let ids = untracked(order);
        let at = ids.iter().position(|x| *x == id);
        let left: Vec<SharedString> = ids.into_iter().filter(|x| *x != id).collect();
        let next = at.and_then(|at| left.get(at.min(left.len().saturating_sub(1))).cloned());
        refocus.replace(Some((id.clone(), next)));
        let rest: ComposerValue = untracked(|| c.value.get())
            .into_iter()
            .filter(|p| p.attachment.as_ref().is_none_or(|x| x.id != id))
            .collect();
        c.set_value(rest);
    };
    // Backspace or Delete on a file removes it, as in the text.
    effect(move || {
        let Some(id) = focused.get() else { return };
        if c.disabled.get() {
            return;
        }
        for key in ["backspace", "delete"] {
            let id = id.clone();
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    over_focused: OverFocused::Always,
                    ..Default::default()
                },
                move |_| remove(id.clone()),
            );
        }
    });
    let watch = move |v: View, id: SharedString| -> View {
        let gone = id.clone();
        cleanup(move || {
            targets.with(|t| t.remove(&gone));
        });
        let out = id.clone();
        v.on(EventKind::FocusIn, move |_: &EventPayload| {
            focused.set(Some(id.clone()))
        })
        .on(EventKind::FocusOut, move |_: &EventPayload| {
            if focused.get_untracked().as_ref() == Some(&out) {
                focused.set(None);
            }
        })
    };
    let open = move |id: SharedString| {
        let f = c.open_attachment.with(|f| f.clone());
        f(id);
    };
    let retry = move |id: SharedString| {
        let f = c.retry_attachment.with(|f| f.clone());
        f(id);
    };
    let labels = move || c.labels.get();

    // An image, a 64-point tile.
    let tile = move |a: ReadSignal<ComposerAttachment>| {
        let first = a.get_untracked();
        let id = first.id.clone();
        let key = first.id.clone();
        let target = element_ref();
        targets.with(|t| t.insert(key.clone(), target));
        let up = move || a.with(upload_of);
        let failed = move || matches!(up(), Upload::Failed(_));
        let status = move || a.with(|a| status_of(a, &labels()));
        let name = move || a.with(|a| a.name.clone());
        let (rid, oid, xid) = (id.clone(), id.clone(), id.clone());
        let item = view()
            .test_id(&format!("attachment:{id}"))
            .group()
            .relative()
            .size_16()
            .flex_shrink_0()
            .overflow_hidden()
            .rounded(px(crate::theme::number::radius_lg()))
            .bg(color::muted)
            .accessibility_state(move || AccessibilityState {
                busy: matches!(up(), Upload::Uploading(_)),
                ..Default::default()
            })
            .child(
                image(move || {
                    ImageSrc::from(a.with(|a| a.preview.clone().unwrap_or_default().to_string()))
                })
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(dynamic(move || match up() {
                Upload::Done => view().hidden().into_element(),
                Upload::Failed(_) => view()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .bg(|| color::background().opacity(0.6))
                    .text_color(color::destructive)
                    .child(glyph_stroked(|| IconName::Alert02, None, "2").size(px(16.0)))
                    .into_element(),
                Upload::Uploading(p) => view()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .bg(|| color::background().opacity(0.6))
                    .child(ring(
                        c,
                        &format!("attachment:{}:progress", a.with_untracked(|a| a.id.clone())),
                        p,
                    ))
                    .into_element(),
            }))
            .child(when(
                move || c.opens_attachments.get(),
                move || {
                    let oid = oid.clone();
                    nsh_base::button()
                        .element_ref(&target)
                        .accessibility_label(move || Some(name()))
                        .accessibility_description(move || status().unwrap_or_default())
                        .absolute()
                        .inset_0()
                        .rounded(px(crate::theme::number::radius_lg()))
                        .focus_visible(|s| {
                            s.ring(px(3.0))
                                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                        })
                        .on_press(move || open(oid.clone()))
                },
            ))
            .child(
                view()
                    .absolute()
                    .top_0()
                    .right_0()
                    .flex_row()
                    .rounded(px(crate::theme::number::radius_sm()))
                    .bg(color::popover)
                    // On a hover or focus; always to a finger, or once it
                    // failed.
                    .style_with(move |s| if touch || failed() { s } else { s.opacity(0.0) })
                    .group_hover(|s| s.opacity(1.0))
                    .focus_within(|s| s.opacity(1.0))
                    .child(when(
                        move || failed() && c.retries_attachments.get(),
                        move || {
                            let rid = rid.clone();
                            let again = element_ref();
                            row_button((labels().retry_item)(name()), IconName::Refresh)
                                .element_ref(&again)
                                .on_press(move || {
                                    retry(rid.clone());
                                    again.focus();
                                })
                        },
                    ))
                    .child({
                        let remove_ref = element_ref();
                        if !untracked(|| c.opens_attachments.get()) {
                            targets.with(|t| t.insert(key.clone(), remove_ref));
                        }
                        row_button(
                            format!("{} {}", labels().remove, name()).into(),
                            IconName::Cancel01,
                        )
                        .element_ref(&remove_ref)
                        .disabled(c.disabled)
                        .on_press(move || remove(xid.clone()))
                    }),
            );
        watch(item, id)
    };

    // A file, a 44-point card: its tile and icon, its name over its state.
    let card = move |a: ReadSignal<ComposerAttachment>| {
        let first = a.get_untracked();
        let id = first.id.clone();
        let target = element_ref();
        targets.with(|t| t.insert(id.clone(), target));
        let up = move || a.with(upload_of);
        let failed = move || matches!(up(), Upload::Failed(_));
        let status = move || a.with(|a| status_of(a, &labels()));
        let name = move || a.with(|a| a.name.clone());
        let retries = move || failed() && c.retries_attachments.get();
        let tile_id = format!("attachment:{id}:tile");
        let tile_box = move || {
            view()
                .test_id(&tile_id)
                .relative()
                .size_8()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .rounded(px(crate::theme::number::radius_sm()))
                .text_color(color::muted_foreground)
                .style_with(|s| s.bg(color::muted()).dark(|s| s.bg(color::card())))
                .child(dynamic(move || match up() {
                    Upload::Failed(_) => glyph_stroked(|| IconName::Alert02, None, "2")
                        .size(px(16.0))
                        .into_element(),
                    Upload::Uploading(p) => ring(
                        c,
                        &format!("attachment:{}:progress", a.with_untracked(|a| a.id.clone())),
                        p,
                    )
                    .into_element(),
                    Upload::Done => {
                        let icon = a.with_untracked(icon_of);
                        glyph_stroked(move || icon, None, "2")
                            .size(px(16.0))
                            .into_element()
                    }
                }))
        };
        let (name_id, status_id) = (
            format!("attachment:{id}:name"),
            format!("attachment:{id}:status"),
        );
        let words = move || {
            view()
                .flex_col()
                .min_w_0()
                .child(
                    text(name)
                        .test_id(&name_id)
                        .truncate()
                        .text_size(px(crate::theme::number::text_2sm()))
                        .line_height(nsh_core::LineHeight::Points(px(16.0)))
                        .text_color(color::foreground),
                )
                .child(
                    text(move || status().unwrap_or_default())
                        .test_id(&status_id)
                        .truncate()
                        .text_size(px(crate::theme::number::text_2xs()))
                        .line_height(nsh_core::LineHeight::Points(px(16.0)))
                        .text_color(color::subtle_foreground)
                        .style_when(move || status().is_none(), |s| s.hidden()),
                )
        };
        let body_style = move |s: StyleRefinement| {
            s.flex_row()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2()
                .self_stretch()
                .ps_1()
                .pe(px(if retries() { 8.0 } else { 12.0 }))
        };
        let (oid, rid, xid) = (id.clone(), id.clone(), id.clone());
        let (tile_box_open, words_open) = (tile_box.clone(), words.clone());
        let item = view()
            .test_id(&format!("attachment:{id}"))
            .relative()
            .flex_row()
            .items_center()
            .h_11()
            .w(px(CARD))
            .min_w_0()
            .border_1()
            .rounded(px(crate::theme::number::radius_lg()))
            .bg(color::background)
            .style_with(move |s| {
                let s = s.border_color(color::border());
                if failed() { s.border_dashed() } else { s }
            })
            .accessibility_state(move || AccessibilityState {
                busy: matches!(up(), Upload::Uploading(_)),
                ..Default::default()
            })
            .child(
                when(
                    move || c.opens_attachments.get(),
                    move || {
                        let oid = oid.clone();
                        nsh_base::button()
                            .element_ref(&target)
                            .accessibility_label(move || Some(name()))
                            .accessibility_description(move || status().unwrap_or_default())
                            .style_with(body_style)
                            .rounded(px(crate::theme::number::radius_lg()))
                            .focus_visible(|s| {
                                s.ring(px(3.0))
                                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                            })
                            .on_press(move || open(oid.clone()))
                            .child(tile_box_open())
                            .child(words_open())
                    },
                )
                .otherwise(move || {
                    view()
                        .style_with(body_style)
                        .child(tile_box())
                        .child(words())
                }),
            )
            .child(when(retries, move || {
                let rid = rid.clone();
                let again = element_ref();
                row_button((labels().retry_item)(name()), IconName::Refresh)
                    .element_ref(&again)
                    .me_2()
                    .on_press(move || {
                        retry(rid.clone());
                        again.focus();
                    })
            }))
            .child({
                let remove_ref = element_ref();
                if !untracked(|| c.opens_attachments.get()) {
                    targets.with(|t| t.insert(id.clone(), remove_ref));
                }
                // On its corner, round, always shown; to a finger, a
                // 40-point target around it (agentui's `after:-inset-3`).
                let circle = view()
                    .size_5()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(color::background)
                    .ring(px(1.0))
                    .ring_color(color::border)
                    .child(glyph_stroked(|| IconName::Cancel01, None, "2").size(px(12.0)));
                let reach = if touch { 10.0 } else { 0.0 };
                nsh_base::button()
                    .element_ref(&remove_ref)
                    .accessibility_label(move || {
                        Some(format!("{} {}", labels().remove, name()).into())
                    })
                    .disabled(c.disabled)
                    .on_press(move || remove(xid.clone()))
                    .absolute()
                    .right(px(-8.0 - reach))
                    .top(px(-8.0 - reach))
                    .size(px(20.0 + 2.0 * reach))
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .text_color(color::muted_foreground)
                    .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                    .focus_visible(|s| {
                        s.ring(px(3.0))
                            .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                    })
                    .child(circle)
            });
        watch(item, id)
    };

    // A file as a chip, 24 points, as in a line of text.
    let chip_item = move |a: ReadSignal<ComposerAttachment>| {
        let first = a.get_untracked();
        let id = first.id.clone();
        let target = element_ref();
        targets.with(|t| t.insert(id.clone(), target));
        let up = move || a.with(upload_of);
        let failed = move || matches!(up(), Upload::Failed(_));
        let name = move || a.with(|a| a.name.clone());
        let retries = move || failed() && c.retries_attachments.get();
        let detail = move || {
            a.with(|a| match upload_of(a) {
                Upload::Failed(e) => Some(e),
                Upload::Uploading(Some(p)) => Some(format!("{}%", (p * 100.0).round()).into()),
                Upload::Uploading(None) => Some((labels().uploading)(None)),
                Upload::Done if a.preview.is_some() => None,
                Upload::Done => a.detail.clone(),
            })
        };
        let progress = move || match up() {
            Upload::Uploading(Some(p)) if p < 1.0 => Some(p.clamp(0.0, 1.0)),
            _ => None,
        };
        let uploading = move || matches!(up(), Upload::Uploading(_));
        let content = move || {
            let icon = a.with_untracked(icon_of);
            let thumb_id = format!("attachment:{}:image", a.with_untracked(|a| a.id.clone()));
            [
                dynamic(move || {
                    if failed() {
                        glyph_stroked(|| IconName::Alert02, None, "2")
                            .size(px(14.0))
                            .flex_shrink_0()
                            .into_element()
                    } else if let Some(src) = a.with(|a| a.preview.clone()) {
                        image(move || ImageSrc::from(src.to_string()))
                            .test_id(&thumb_id)
                            .size_4()
                            .flex_shrink_0()
                            .rounded(px(crate::theme::number::radius_xs()))
                            .style_when(uploading, |s| s.opacity(0.5))
                            .into_element()
                    } else {
                        glyph_stroked(move || icon, None, "2")
                            .size(px(14.0))
                            .flex_shrink_0()
                            .into_element()
                    }
                })
                .into_element(),
                text(name)
                    .test_id(&format!(
                        "attachment:{}:name",
                        a.with_untracked(|a| a.id.clone())
                    ))
                    .truncate()
                    .flex_shrink(1.0)
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .into_element(),
                text(move || detail().unwrap_or_default())
                    .test_id(&format!(
                        "attachment:{}:detail",
                        a.with_untracked(|a| a.id.clone())
                    ))
                    .truncate()
                    .flex_shrink(1.0)
                    .min_w_0()
                    .text_color(color::muted_foreground)
                    .style_when(move || detail().is_none(), |s| s.hidden())
                    .into_element(),
            ]
        };
        let (oid, rid, xid, wid) = (id.clone(), id.clone(), id.clone(), id.clone());
        let item = view()
            .test_id(&format!("attachment:{id}"))
            .group()
            .relative()
            .flex_row()
            .items_center()
            .gap_1()
            .h_6()
            .max_w_64()
            .min_w_0()
            .overflow_hidden()
            .ps_1()
            .pe(px(if touch { 4.0 } else { 8.0 }))
            .whitespace_nowrap()
            .rounded(px(crate::theme::number::radius_sm()))
            .inset_ring(px(1.0))
            .text_size(px(crate::theme::number::text_xs()))
            .line_height(nsh_core::LineHeight::Points(px(24.0)))
            .style_with(move |s| {
                let s = s
                    .bg(color::muted())
                    .text_color(color::foreground())
                    .inset_ring_color(color::border())
                    .dark(|s| s.bg(color::background()));
                if failed() {
                    s.inset_ring_color(color::foreground().opacity(0.4))
                } else {
                    s
                }
            })
            .accessibility_state(move || AccessibilityState {
                busy: matches!(up(), Upload::Uploading(_)),
                ..Default::default()
            })
            .on_layout(move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                let old = widths.with(|m| m.insert(wid.clone(), w));
                if old.is_none_or(|o| (o - w).abs() > 0.5) {
                    measured.update(|n| *n += 1);
                }
            })
            .child(
                when(
                    move || c.opens_attachments.get(),
                    move || {
                        let oid = oid.clone();
                        nsh_base::button()
                            .element_ref(&target)
                            .flex_row()
                            .min_w_0()
                            .flex_shrink(1.0)
                            .items_center()
                            .gap_1()
                            .rounded(px(crate::theme::number::radius_sm()))
                            .focus_visible(|s| {
                                s.ring(px(3.0))
                                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                            })
                            .on_press(move || open(oid.clone()))
                            .children(content())
                    },
                )
                .otherwise(move || {
                    view()
                        .flex_row()
                        .min_w_0()
                        .flex_shrink(1.0)
                        .items_center()
                        .gap_1()
                        .children(content())
                }),
            )
            .child(when(retries, move || {
                let rid = rid.clone();
                let again = element_ref();
                row_button((labels().retry_item)(name()), IconName::Refresh)
                    .element_ref(&again)
                    .ms_0p5()
                    .on_press(move || {
                        retry(rid.clone());
                        again.focus();
                    })
            }))
            .child({
                let remove_ref = element_ref();
                if !untracked(|| c.opens_attachments.get()) {
                    targets.with(|t| t.insert(id.clone(), remove_ref));
                }
                row_button(
                    format!("{} {}", labels().remove, name()).into(),
                    IconName::Cancel01,
                )
                .element_ref(&remove_ref)
                .disabled(c.disabled)
                .on_press(move || remove(xid.clone()))
                // Over its end on a hover or focus; to a finger, after it.
                .style_with(move |s| {
                    if touch || retries() {
                        s.ms_0p5()
                    } else {
                        s.absolute()
                            .right(px(2.0))
                            .top(px(2.0))
                            .bg(color::muted())
                            .opacity(0.0)
                    }
                })
                .group_hover(|s| s.opacity(1.0))
                .focus_visible(|s| s.opacity(1.0))
            })
            .child(
                view()
                    .test_id(&format!("attachment:{id}:progress"))
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .h_0p5()
                    .bg(color::foreground)
                    .style_with(move |s| match progress() {
                        Some(p) => s.w(relative(p as f32)),
                        None => s.hidden(),
                    }),
            );
        watch(item, id)
    };

    view()
        .test_id(&c.id("attachments"))
        .flex_col()
        .w_full()
        .gap_2()
        .style_with(move |s| {
            if cards() {
                s.px_3().pt_3()
            } else {
                s.px_2().pt_2()
            }
        })
        .style_when(move || files.with(Vec::is_empty), |s| s.hidden())
        .child(when(
            move || tiles.with(|t| !t.is_empty()),
            move || {
                scroll()
                    .test_id(&c.id("attachment-tiles"))
                    .horizontal()
                    .w_full()
                    .h_16()
                    .child(view().flex_row().gap_2().child(each(
                        move || tiles.get(),
                        |a| a.id.clone(),
                        move |a, _| tile(a),
                    )))
            },
        ))
        .child(when(
            move || rest.with(|r| !r.is_empty()),
            move || {
                view()
                    .flex_row()
                    .flex_wrap()
                    .w_full()
                    .gap_2()
                    .on_layout(move |b: &Bounds<Points>| {
                        if (b.size.width.0 - line.get_untracked()).abs() > 0.5 {
                            line.set(b.size.width.0);
                        }
                    })
                    .child(each(
                        move || {
                            let n = shown.get();
                            rest.with(|r| r.iter().take(n).cloned().collect::<Vec<_>>())
                        },
                        |a| a.id.clone(),
                        move |a, _| {
                            if untracked(cards) {
                                card(a).into_element()
                            } else {
                                chip_item(a).into_element()
                            }
                        },
                    ))
                    .child(when(
                        move || hidden() > 0,
                        move || {
                            nsh_base::button()
                                .accessibility_label(move || Some((labels().more)(hidden() as f64)))
                                .expanded(Some(false))
                                .on_layout(move |b: &Bounds<Points>| {
                                    if (b.size.width.0 - more_width.get_untracked()).abs() > 0.5 {
                                        more_width.set(b.size.width.0);
                                    }
                                })
                                .on_press(move || unfolded.set(rest.with(Vec::len)))
                                .relative()
                                .flex_row()
                                .items_center()
                                .text_size(px(crate::theme::number::text_2sm()))
                                .text_color(color::muted_foreground)
                                .style_with(move |s| {
                                    if cards() {
                                        s.h_11()
                                            .rounded(px(crate::theme::number::radius_lg()))
                                            .border_1()
                                            .border_color(color::border())
                                            .bg(color::background())
                                            .px_3()
                                    } else {
                                        s.h_6()
                                            .rounded(px(crate::theme::number::radius_sm()))
                                            .bg(color::muted())
                                            .px_2()
                                            .inset_ring(px(1.0))
                                            .inset_ring_color(color::border())
                                    }
                                })
                                .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                                .focus_visible(|s| {
                                    s.ring(px(3.0))
                                        .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                                })
                                .child(text(move || format!("+{}", hidden())))
                        },
                    ))
            },
        ))
}

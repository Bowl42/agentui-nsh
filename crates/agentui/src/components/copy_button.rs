//! CopyButton: agentui's `src/components/copy-button.tsx`, written by hand
//! (tools/tsx2rs rules.md, section 8: an override of the whole declaration,
//! checked against its source by `cli.ts overrides`). agentui clones the
//! caller's button into a tooltip trigger, holds `string | CopyData |
//! CopyData[]` and copies Blobs; here the button holds its hint (nsh's
//! `tooltip`), the value is text with an optional HTML form (nsh's
//! clipboard takes those two), and the look and states are agentui's: a
//! ghost icon button whose copy, tick and failure icons cross-fade and
//! shrink (`transition-[opacity,scale] motion-fade`, `scale-75 opacity-0`),
//! its label the hint, said politely when it changes, and gone after two
//! seconds; with `show_label`, the words beside the icon in a box as wide
//! as the widest of them.
// tsx2rs-override: src/components/copy-button.tsx#CopyButton
// source-sha256: 2f63302cd4c8474daf865d83daca788bed0874928127ccceadb3ba548776c90b
// source-rev: 00d0a93

use std::{future::Future, pin::Pin, rc::Rc};

use nsh_core::{
    element::{ComponentBuilder, StyleRefinement},
    prelude::*,
};

pub use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// Payload returned by an async [`CopyProvider`] (`text/plain`, optional `text/html`,
/// or optional `image` source).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CopyPayload {
    /// Plain-text representation.
    pub text: SharedString,
    /// Optional HTML representation.
    pub html: Option<SharedString>,
    /// Optional image source (`data:` URI, `http(s)://`/`asset:/` URL, or local path).
    pub image: Option<SharedString>,
}

/// Async clipboard data producer for [`CopyButton`] (Rust equivalent of
/// agentui's `CopyData` / `CopyData[]`).
pub type CopyProvider =
    crate::func::Func<dyn Fn() -> Pin<Box<dyn Future<Output = Result<CopyPayload, ()>>>>>;

/// agentui's `CopyButtonLabels`: its words, for other languages.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CopyButtonLabels {
    /// Its `copy` (agentui's `"Copy"` by default).
    #[prop(default = CopyButtonLabels::default().copy)]
    pub copy: SharedString,
    /// Its `copied` (agentui's `"Copied"` by default).
    #[prop(default = CopyButtonLabels::default().copied)]
    pub copied: SharedString,
    /// Its `failed`: the clipboard refused (agentui's `"Could not copy"` by default).
    #[prop(default = CopyButtonLabels::default().failed)]
    pub failed: SharedString,
}

impl Default for CopyButtonLabels {
    fn default() -> Self {
        Self {
            copy: "Copy".into(),
            copied: "Copied".into(),
            failed: "Could not copy".into(),
        }
    }
}

/// The props of [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CopyButtonProps {
    /// What it copies, as text (agentui's `value: string`).
    pub value: Prop<SharedString>,
    /// The same as HTML, for apps that paste formatting (agentui's
    /// `CopyData` of `text/html`); the text is the plain form.
    pub html: Prop<Option<SharedString>>,
    /// An image to copy in place of the text, by its address (agentui's
    /// `CopyData` of `image/png`, MediaViewer's "Copy image"): nsh's
    /// clipboard takes the image the address loads. The host reports no
    /// refusal of an image, so it says copied.
    pub image: Prop<Option<SharedString>>,
    /// agentui's `variant` (default `"ghost"`).
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// agentui's `size` (default `"icon-sm"`).
    #[prop(default = ButtonSize::IconSm)]
    pub size: Prop<ButtonSize>,
    /// agentui's `labels`: its words, agentui's unless given.
    #[prop(default)]
    pub labels: Prop<CopyButtonLabels>,
    /// agentui's `showLabel`: its word beside the icon, no hint.
    #[prop(default)]
    pub show_label: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Extra press area on each side, in points (agentui's touch hit areas).
    #[prop(default)]
    pub hit_slop: Prop<f32>,
    /// Async data provider returning plain text and optional HTML (pure Rust `CopyData` path).
    pub copy_provider: Prop<Option<CopyProvider>>,
    /// When `true`, pressing emits [`CopyButtonEvent::CopyRequest`] and waits for
    /// [`CopyButtonMethods::finish_copy`], [`CopyButtonMethods::resolve_copy`], or
    /// [`CopyButtonMethods::resolve_image`].
    #[prop(default)]
    pub async_copy: Prop<bool>,
    /// Monotonic token bumped when an opaque async value changes so feedback resets.
    #[prop(default)]
    pub value_version: Prop<u64>,
    /// Its test id, on its button (its root is a choice of two).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopyButtonEvent {
    /// It was pressed (`onClick`), before it copies.
    Press,
    /// An async copy request was initiated (`asyncCopy`); answer via [`CopyButtonMethods`].
    #[args(id)]
    CopyRequest(u64),
}

/// Imperative completion hooks for [`CopyButton`] when `asyncCopy` is enabled.
pub struct CopyButtonMethods {
    finish: Rc<dyn Fn(u64, bool)>,
    resolve: Rc<dyn Fn(u64, SharedString, Option<SharedString>)>,
    resolve_image: Rc<dyn Fn(u64, SharedString)>,
}

#[methods]
impl CopyButtonMethods {
    /// Reports whether an async copy request succeeded or failed.
    pub fn finish_copy(&self, id: u64, ok: bool) {
        (self.finish)(id, ok);
    }

    /// Writes resolved async text/HTML to the native clipboard and updates feedback.
    pub fn resolve_copy(&self, id: u64, text: SharedString, html: Option<SharedString>) {
        (self.resolve)(id, text, html);
    }

    /// Resolves an async image source into a base64 `data:` URI when needed,
    /// writes it to the clipboard (or [`CopyBridge`]), and updates feedback.
    pub fn resolve_image(&self, id: u64, image: SharedString) {
        (self.resolve_image)(id, image);
    }
}

/// What became of the last copy, and of which value.
#[derive(Debug, Clone, PartialEq)]
struct Copy {
    value: SharedString,
    html: Option<SharedString>,
    image: Option<SharedString>,
    version: u64,
    copied: bool,
}

/// What it says now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Said {
    Copy,
    Copied,
    Failed,
}

/// An icon of the three, shown while it says `when`: the others fade and
/// shrink to 75% in place (agentui's `grid *:col-start-1 *:row-start-1`).
fn swap(
    name: IconName,
    tone: Option<IconTone>,
    said: Memo<Said>,
    when: Said,
    side: Memo<f32>,
) -> AnyElement {
    glyph_stroked(move || name, tone, "2")
        .col_start(1)
        .row_start(1)
        .style_with(move |s: StyleRefinement| {
            let side = side.get();
            let s = s
                .w(px(side))
                .h(px(side))
                .transition()
                .duration(crate::theme::motion::FADE)
                .ease_bezier(
                    crate::theme::ease::UI[0],
                    crate::theme::ease::UI[1],
                    crate::theme::ease::UI[2],
                    crate::theme::ease::UI[3],
                );
            if said.get() == when {
                s
            } else {
                s.scale(0.75).opacity(0.0)
            }
        })
        .into_element()
}

/// Maximum raw image bytes fetched into a base64 `data:` URI for clipboard
/// copy (32 MiB raw ≈ 43 MiB encoded, within nsh's 48 MiB clipboard image limit).
const MAX_COPY_IMAGE_BYTES: usize = 32 * 1024 * 1024;

/// Detects a clipboard-supported image MIME type (matching nsh-platform-macos
/// `IMAGE_TYPES`) from magic bytes first, then `Content-Type`, then URL path
/// extension.
fn image_mime(bytes: &[u8], content_type: Option<&str>, url: &str) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(b"BM") {
        return Some("image/bmp");
    }
    if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        return Some("image/tiff");
    }
    if let Some(ct) = content_type {
        let bare = ct.split(';').next().unwrap_or("").trim();
        if bare.eq_ignore_ascii_case("image/png") {
            return Some("image/png");
        }
        if bare.eq_ignore_ascii_case("image/jpeg") || bare.eq_ignore_ascii_case("image/jpg") {
            return Some("image/jpeg");
        }
        if bare.eq_ignore_ascii_case("image/gif") {
            return Some("image/gif");
        }
        if bare.eq_ignore_ascii_case("image/webp") {
            return Some("image/webp");
        }
        if bare.eq_ignore_ascii_case("image/bmp") {
            return Some("image/bmp");
        }
        if bare.eq_ignore_ascii_case("image/tiff") {
            return Some("image/tiff");
        }
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let ext = path.rsplit('.').next()?;
    if ext.eq_ignore_ascii_case("png") {
        Some("image/png")
    } else if ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg") {
        Some("image/jpeg")
    } else if ext.eq_ignore_ascii_case("gif") {
        Some("image/gif")
    } else if ext.eq_ignore_ascii_case("webp") {
        Some("image/webp")
    } else if ext.eq_ignore_ascii_case("bmp") {
        Some("image/bmp")
    } else if ext.eq_ignore_ascii_case("tif") || ext.eq_ignore_ascii_case("tiff") {
        Some("image/tiff")
    } else {
        None
    }
}

/// Resolves an image source into a `data:` URI suitable for
/// `set_clipboard_image` (macOS rejects non-`data:` URIs). `data:` URIs pass
/// through unchanged; `http(s)://` and `asset:/` URLs are fetched via
/// `nsh_core::prelude::fetch`; local paths are read from disk.
pub(super) async fn resolve_image_data_uri(src: &str) -> Option<String> {
    let trimmed = src.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("data:") {
        return Some(trimmed.to_owned());
    }
    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("asset:/")
    {
        let resp = fetch(trimmed).await.ok()?;
        if !resp.ok() || resp.body.is_empty() || resp.body.len() > MAX_COPY_IMAGE_BYTES {
            return None;
        }
        let mime = image_mime(&resp.body, resp.header("content-type"), trimmed)?;
        return Some(crate::viewers::raster::data_uri(mime, &resp.body));
    }
    let path = trimmed.strip_prefix("file://").unwrap_or(trimmed);
    let bytes = std::fs::read(path).ok()?;
    if bytes.is_empty() || bytes.len() > MAX_COPY_IMAGE_BYTES {
        return None;
    }
    let mime = image_mime(&bytes, None, path)?;
    Some(crate::viewers::raster::data_uri(mime, &bytes))
}

/// Fetches a non-`data:` image source into a base64 `data:` URI and writes it
/// through `bridge` or `set_clipboard_image`, aborting without side effects if
/// the button was unmounted or superseded by a newer copy request.
async fn write_resolved_image(
    src: SharedString,
    value: SharedString,
    html: Option<SharedString>,
    bridge: Option<CopyBridge>,
    disposed: Rc<std::cell::Cell<bool>>,
    request_seq: Rc<std::cell::Cell<u64>>,
    req: u64,
) -> Option<bool> {
    let resolved = resolve_image_data_uri(&src).await;
    if disposed.get() || request_seq.get() != req {
        return None;
    }
    let Some(uri) = resolved else {
        return Some(false);
    };
    let ok = if let Some(br) = bridge {
        (br.0)(value, html, Some(uri.into())).await.is_ok()
    } else {
        set_clipboard_image(uri);
        true
    };
    Some(ok)
}

/// Optional clipboard bridge provided via context by a host component (e.g.
/// `TablePreview` or `MediaViewer` under `answers_by_methods`) so a TSX face
/// can route writes through JS's `Clipboard` module (`writeText` / `write` /
/// `writeImage`). Pure Rust callers leave this absent and use nsh-core's
/// native clipboard directly.
#[derive(Clone)]
pub(crate) struct CopyBridge(pub(crate) Rc<CopyWrite>);

/// A bridged write: the text, its HTML form and an image, answered when done.
type CopyWrite =
    dyn Fn(SharedString, Option<SharedString>, Option<SharedString>) -> crate::answer::Replied<()>;

/// Records a copy's result: its request, the text, HTML and image copied,
/// the value's version, and whether it succeeded.
type RecordCopy = dyn Fn(u64, SharedString, Option<SharedString>, Option<SharedString>, u64, bool);

/// agentui's `CopyButton`.
#[component(methods = CopyButtonMethods)]
pub fn CopyButton(props: CopyButtonProps, cx: Scope<CopyButtonEvent>) -> impl IntoElement {
    let result = signal::<Option<Copy>>(None);
    let hovered = signal(false);
    let hint_open = signal(false);
    let request_seq = Rc::new(std::cell::Cell::new(0u64));
    let active_snapshot = Rc::new(std::cell::RefCell::new(
        None::<(
            u64,
            SharedString,
            Option<SharedString>,
            Option<SharedString>,
            u64,
        )>,
    ));
    let disposed = Rc::new(std::cell::Cell::new(false));
    {
        let disposed = disposed.clone();
        let request_seq = request_seq.clone();
        cleanup(move || {
            disposed.set(true);
            request_seq.set(request_seq.get().wrapping_add(1));
        });
    }
    // A result shows for two seconds.
    effect(move || {
        if result.with(|r| r.is_none()) {
            return;
        }
        let timeout = set_timeout(std::time::Duration::from_millis(2000), move || {
            result.try_set(None);
        });
        cleanup(move || timeout.cancel());
    });
    // Of the value it holds now: a value changed since (streaming) is not said copied.
    let said = computed(move || {
        result.with(|r| match r {
            Some(r)
                if r.value == props.value.get()
                    && r.html == props.html.get()
                    && r.image == props.image.get()
                    && r.version == props.value_version.get() =>
            {
                if r.copied {
                    Said::Copied
                } else {
                    Said::Failed
                }
            }
            _ => Said::Copy,
        })
    });
    let label = move || {
        let l = props.labels.get();
        match said.get() {
            Said::Copy => l.copy,
            Said::Copied => l.copied,
            Said::Failed => l.failed,
        }
    };
    // agentui's live region (`aria-live="polite"`): the result, said once.
    effect(move || {
        if said.get() != Said::Copy && !props.async_copy.get_untracked() {
            let l = untracked(label);
            announce_for_accessibility(l.to_string());
        }
    });
    let record: Rc<RecordCopy> = {
        let disposed = disposed.clone();
        let request_seq = request_seq.clone();
        Rc::new(
            move |req: u64,
                  value: SharedString,
                  html: Option<SharedString>,
                  image: Option<SharedString>,
                  version: u64,
                  ok: bool| {
                if disposed.get() || request_seq.get() != req {
                    return;
                }
                result.try_set(Some(Copy {
                    value: value.clone(),
                    html: html.clone(),
                    image: image.clone(),
                    version,
                    copied: ok,
                }));
                if value == props.value.get_untracked()
                    && html == props.html.get_untracked()
                    && image == props.image.get_untracked()
                    && version == props.value_version.get_untracked()
                    && hovered.try_get().unwrap_or(false)
                    && !props.show_label.get_untracked()
                {
                    hint_open.try_set(true);
                }
            },
        )
    };
    let bridge = Rc::new(use_context::<CopyBridge>());
    cx.methods(CopyButtonMethods {
        finish: {
            let active_snapshot = active_snapshot.clone();
            let record = record.clone();
            Rc::new(move |req: u64, ok: bool| {
                let Some((id, value, html, image, version)) = active_snapshot.borrow().clone()
                else {
                    return;
                };
                if id != req {
                    return;
                }
                record(req, value, html, image, version, ok);
            })
        },
        resolve: {
            let active_snapshot = active_snapshot.clone();
            let record = record.clone();
            let bridge = bridge.clone();
            Rc::new(
                move |req: u64, text_val: SharedString, html_val: Option<SharedString>| {
                    let Some((id, value, html, image, version)) = active_snapshot.borrow().clone()
                    else {
                        return;
                    };
                    if id != req {
                        return;
                    }
                    if let Some(bridge) = (*bridge).clone() {
                        let replied = (bridge.0)(text_val, html_val, None);
                        let record = record.clone();
                        spawn(async move {
                            let ok = replied.await.is_ok();
                            record(req, value, html, image, version, ok);
                        });
                        return;
                    }
                    let record = record.clone();
                    spawn(async move {
                        let wrote = match html_val {
                            Some(h) => {
                                let mut item = ClipboardItem::default();
                                item.text = text_val.to_string();
                                item.html = Some(h.to_string());
                                set_clipboard_item(item).await
                            }
                            None => set_clipboard(text_val.to_string()).await,
                        };
                        record(
                            req,
                            value,
                            html,
                            image,
                            version,
                            !matches!(wrote, ClipboardWrite::Failed),
                        );
                    });
                },
            )
        },
        resolve_image: {
            let active_snapshot = active_snapshot.clone();
            let record = record.clone();
            let bridge = bridge.clone();
            let disposed = disposed.clone();
            let request_seq = request_seq.clone();
            Rc::new(move |req: u64, img: SharedString| {
                let Some((id, value, html, image, version)) = active_snapshot.borrow().clone()
                else {
                    return;
                };
                if id != req {
                    return;
                }
                let br = (*bridge).clone();
                if img.trim().starts_with("data:") {
                    let trimmed: SharedString = img.trim().to_owned().into();
                    if let Some(br) = br {
                        let replied = (br.0)(SharedString::default(), None, Some(trimmed));
                        let record = record.clone();
                        spawn(async move {
                            let ok = replied.await.is_ok();
                            record(req, value, html, image, version, ok);
                        });
                    } else {
                        set_clipboard_image(trimmed.to_string());
                        record(req, value, html, image, version, true);
                    }
                    return;
                }
                let record = record.clone();
                let disposed = disposed.clone();
                let request_seq = request_seq.clone();
                spawn(async move {
                    if let Some(ok) = write_resolved_image(
                        img,
                        SharedString::default(),
                        None,
                        br,
                        disposed,
                        request_seq,
                        req,
                    )
                    .await
                    {
                        record(req, value, html, image, version, ok);
                    }
                });
            })
        },
    });
    // Its icons' side: the button's size's (`[&_svg:not([class*='size-'])]`).
    let footer = super::agent_turn_footer::footer_narrow();
    let compact =
        move || footer.is_some_and(|narrow| narrow.get() || !crate::platform::is_desktop());
    let side = computed(move || match (props.show_label.get(), props.size.get()) {
        _ if footer.is_some_and(|narrow| narrow.get()) => 20.0,
        _ if footer.is_some() => 16.0,
        (_, ButtonSize::Xs | ButtonSize::IconXs) => 12.0,
        (true, ButtonSize::IconSm) | (_, ButtonSize::Sm) => 14.0,
        _ => 16.0,
    });
    let copy: Rc<dyn Fn()> = Rc::new(move || {
        cx.emit(CopyButtonEvent::Press);
        let value = props.value.get_untracked();
        let html = props.html.get_untracked();
        let image = props.image.get_untracked();
        let version = props.value_version.get_untracked();
        let req = request_seq.get().wrapping_add(1);
        request_seq.set(req);
        if props.async_copy.get_untracked() {
            *active_snapshot.borrow_mut() = Some((req, value, html, image, version));
            cx.emit(CopyButtonEvent::CopyRequest(req));
            return;
        }
        if let Some(provider) = props.copy_provider.get_untracked() {
            let fut = (provider.0)();
            let br = (*bridge).clone();
            let disposed = disposed.clone();
            let request_seq = request_seq.clone();
            let record = record.clone();
            spawn(async move {
                let Ok(payload) = fut.await else {
                    record(req, value, html, image, version, false);
                    return;
                };
                if disposed.get() || request_seq.get() != req {
                    return;
                }
                if let Some(payload_image) = payload.image {
                    if let Some(ok) = write_resolved_image(
                        payload_image,
                        payload.text,
                        payload.html,
                        br,
                        disposed,
                        request_seq,
                        req,
                    )
                    .await
                    {
                        record(req, value, html, image, version, ok);
                    }
                    return;
                }
                if let Some(br) = br {
                    let ok = (br.0)(payload.text, payload.html, None).await.is_ok();
                    record(req, value, html, image, version, ok);
                    return;
                }
                let wrote = match payload.html {
                    Some(h) => {
                        let mut item = ClipboardItem::default();
                        item.text = payload.text.to_string();
                        item.html = Some(h.to_string());
                        set_clipboard_item(item).await
                    }
                    None => set_clipboard(payload.text.to_string()).await,
                };
                record(
                    req,
                    value,
                    html,
                    image,
                    version,
                    !matches!(wrote, ClipboardWrite::Failed),
                );
            });
            return;
        }
        if let Some(img) = image {
            let br = (*bridge).clone();
            if img.trim().starts_with("data:") {
                let trimmed: SharedString = img.trim().to_owned().into();
                if let Some(br) = br {
                    let replied = (br.0)(value.clone(), html.clone(), Some(trimmed));
                    let record = record.clone();
                    spawn(async move {
                        let ok = replied.await.is_ok();
                        record(req, value, html, Some(img), version, ok);
                    });
                } else {
                    set_clipboard_image(trimmed.to_string());
                    record(req, value, html, Some(img), version, true);
                }
                return;
            }
            let disposed = disposed.clone();
            let request_seq = request_seq.clone();
            let record = record.clone();
            spawn(async move {
                if let Some(ok) = write_resolved_image(
                    img.clone(),
                    value.clone(),
                    html.clone(),
                    br,
                    disposed,
                    request_seq,
                    req,
                )
                .await
                {
                    record(req, value, html, Some(img), version, ok);
                }
            });
            return;
        }
        if let Some(bridge) = (*bridge).clone() {
            let replied = (bridge.0)(value.clone(), html.clone(), None);
            let record = record.clone();
            spawn(async move {
                let ok = replied.await.is_ok();
                record(req, value, html, None, version, ok);
            });
            return;
        }
        let record = record.clone();
        spawn(async move {
            let wrote = match html.clone() {
                Some(h) => {
                    let mut item = ClipboardItem::default();
                    item.text = value.to_string();
                    item.html = Some(h.to_string());
                    set_clipboard_item(item).await
                }
                None => set_clipboard(value.to_string()).await,
            };
            record(
                req,
                value,
                html,
                None,
                version,
                !matches!(wrote, ClipboardWrite::Failed),
            );
        });
    });
    let icons = move || {
        view()
            .grid()
            .accessible(false)
            .child(swap(IconName::Copy01, None, said, Said::Copy, side))
            .child(swap(IconName::Tick02, None, said, Said::Copied, side))
            // A failure, not "close": a crossed circle in the error colour.
            .child(swap(
                IconName::CancelCircle,
                Some(IconTone::Destructive),
                said,
                Said::Failed,
                side,
            ))
    };
    let make_button = move |copy: Rc<dyn Fn()>| {
        crate::ui::button::button()
            .variant(props.variant)
            .size(move || match (props.show_label.get(), props.size.get()) {
                (true, ButtonSize::IconSm) => ButtonSize::Sm,
                (_, size) => size,
            })
            .disabled(props.disabled)
            .hit_slop(props.hit_slop)
            .on_press(move || copy())
            .style_with(move |s| {
                if compact() {
                    s.size_10()
                } else if footer.is_some() {
                    s.size_8()
                } else {
                    s
                }
            })
            .when_some(untracked(|| props.test_id.get()), |b, id| b.test_id(&id))
    };
    let copy_label = copy.clone();
    let copy_icon = copy;
    when(props.show_label, move || {
        // Every word in one cell, the shown one visible: as wide as the widest, so it does not jump.
        let word = move |which: Said| {
            text(move || {
                let l = props.labels.get();
                match which {
                    Said::Copy => l.copy,
                    Said::Copied => l.copied,
                    Said::Failed => l.failed,
                }
            })
            .col_start(1)
            .row_start(1)
            .text_left()
            .style_with(move |s| {
                if said.get() == which {
                    s
                } else {
                    s.invisible()
                }
            })
        };
        make_button(copy_label.clone())
            .child(icons())
            .child(
                view()
                    .grid()
                    .accessible(false)
                    .child(word(Said::Copy))
                    .child(word(Said::Copied))
                    // The failure's word takes its room only while it is said.
                    .child(when(
                        move || said.get() == Said::Failed,
                        move || word(Said::Failed),
                    )),
            )
            .accessibility_label(move || Some(label()))
    })
    .otherwise(move || {
        let hint_id = untracked(|| props.test_id.get()).map(|id| format!("{id}:hint"));
        view()
            .self_start()
            .on_mouse_enter(move |_: &MouseEvent| {
                hovered.set(true);
                hint_open.set(true);
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                hovered.set(false);
                hint_open.set(false);
            })
            .child(
                make_button(copy_icon.clone())
                    .accessibility_label(move || Some(label()))
                    .tooltip(
                        crate::ui::tooltip::tooltip()
                            .when_some(hint_id, |t, id| t.test_id(&id))
                            .open(move || Some(hint_open.get()))
                            .on_open_change(move |open: &bool| hint_open.set(*open))
                            .child(text(label)),
                    )
                    .child(icons()),
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_mime_sniffs_bytes_then_header_then_extension() {
        assert_eq!(
            image_mime(b"\x89PNG\r\n\x1a\nrest", None, "https://example.com/x"),
            Some("image/png")
        );
        assert_eq!(
            image_mime(&[0xFF, 0xD8, 0xFF, 0xE0], None, "https://example.com/x"),
            Some("image/jpeg")
        );
        assert_eq!(
            image_mime(b"GIF89a...", None, "https://example.com/x"),
            Some("image/gif")
        );
        assert_eq!(
            image_mime(b"RIFF\x00\x00\x00\x00WEBP", None, "https://example.com/x"),
            Some("image/webp")
        );
        assert_eq!(
            image_mime(
                b"opaque",
                Some("image/jpeg; charset=binary"),
                "https://example.com/x"
            ),
            Some("image/jpeg")
        );
        assert_eq!(
            image_mime(b"opaque", None, "https://example.com/photo.png?v=1"),
            Some("image/png")
        );
        assert_eq!(
            image_mime(
                b"<html>not an image</html>",
                Some("text/html"),
                "https://example.com/page"
            ),
            None
        );
    }

    #[test]
    fn copy_bridge_receives_fetched_data_uri_for_remote_image() {
        use nsh_engine::{EngineConfig, Root};
        use nsh_testing::{Headless, StubNetwork, StubResponse};
        use std::sync::Arc;

        #[component]
        fn BridgedCopy() -> impl IntoElement {
            let captured = signal(SharedString::from(""));
            provide_context(CopyBridge(Rc::new(move |_value, _html, image| {
                let (reply, replied) = crate::answer::reply::<()>();
                if let Some(src) = image {
                    captured.set(src);
                    reply.ok(());
                } else {
                    reply.fail("");
                }
                replied
            })));
            view()
                .p_4()
                .child(
                    copy_button()
                        .test_id("bridged-ok")
                        .value("")
                        .image(Some("https://example.com/photo.png".into()))
                        .labels(CopyButtonLabels {
                            copy: "Copy bridged".into(),
                            ..Default::default()
                        }),
                )
                .child(
                    copy_button()
                        .test_id("bridged-404")
                        .value("")
                        .image(Some("https://example.com/missing.png".into()))
                        .labels(CopyButtonLabels {
                            copy: "Copy missing".into(),
                            ..Default::default()
                        }),
                )
                .child(text(move || captured.get()).test_id("captured"))
        }

        let png_bytes: Vec<u8> = vec![
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H',
            b'D', b'R',
        ];
        let mut ok_response = StubResponse::default();
        ok_response.status = 200;
        ok_response.headers = vec![("content-type".into(), "image/png".into())];
        ok_response.body = png_bytes.clone();
        let mut not_found = StubResponse::default();
        not_found.status = 404;
        let network = Arc::new(StubNetwork::new([
            ("GET https://example.com/photo.png".to_owned(), ok_response),
            ("GET https://example.com/missing.png".to_owned(), not_found),
        ]));
        let root = Root::of::<BridgedCopy>().tokens(crate::theme::snapshot_tokens());
        let mut config = EngineConfig::new(root);
        config.network = Some(network);
        let mut app = Headless::start(config).expect("the engine starts");

        app.wait_for("label:Copy bridged").unwrap();
        app.press("id:bridged-ok").unwrap();
        app.wait_for("label:Copied").unwrap();
        let uri = app
            .screen()
            .texts()
            .into_iter()
            .find(|t| t.starts_with("data:"))
            .expect("CopyBridge should receive a base64 PNG data URI")
            .to_owned();
        assert!(
            uri.starts_with("data:image/png;base64,"),
            "CopyBridge should receive a base64 PNG data URI, got {uri}"
        );
        let (mime, decoded) = nsh_core::image::decode_data_uri(&uri).expect("valid data URI");
        assert_eq!(mime, "image/png");
        assert_eq!(decoded, png_bytes);

        app.press("id:bridged-404").unwrap();
        app.wait_for("label:Could not copy").unwrap();
    }
}

//! A link's address pasted into the text (agentui's `pasteLink`,
//! `resolveChip`, `pasteAs` and `PasteAsBar`): a chip at once, resolving
//! while the app finds its title (the `ResolveLink` event, answered by the
//! `resolved` method), and a bar over the composer to keep it as a link, a
//! preview or its address.

use std::collections::{HashMap, HashSet};

use super::*;

/// How the pasted address is kept (agentui's `PastedLink["mode"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PasteMode {
    Link,
    Preview,
    Plain,
}

/// The address pasted last, while its bar shows: where it is (its chip's
/// position, or its text's start) and how it is kept.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pasted {
    url: String,
    at: usize,
    mode: PasteMode,
}

/// The pasted address, and the resolutions asked and answered.
#[derive(Clone, Copy)]
pub(super) struct Links {
    pub(super) pasted: Signal<Option<Pasted>>,
    /// The text as the bar last left it: a change to it puts the bar away
    /// (typing, agentui's key listener).
    seen: Stored<String>,
    resolved: Stored<HashMap<String, Option<ComposerLink>>>,
    asked: Stored<HashSet<String>>,
}

impl Links {
    pub(super) fn new() -> Self {
        Self {
            pasted: signal(None),
            seen: stored(String::new()),
            resolved: stored(HashMap::new()),
            asked: stored(HashSet::new()),
        }
    }
}

/// An address alone outside code (agentui's `urlPattern`).
pub(super) fn pasted_url<'a>(state: &EditorState, text: &'a str) -> Option<&'a str> {
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    (!rest.is_empty()
        && !t
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '<' | '>' | '"'))
        && !fence::in_code(state))
    .then_some(t)
}

/// A link chip of `url`: resolved (its details), or resolving.
fn chip(schema: &Schema, url: &str, done: Option<&ComposerLink>, preview: bool) -> Option<Node> {
    let link = match done {
        Some(d) => ComposerLink {
            url: url.to_owned().into(),
            preview,
            resolving: false,
            ..d.clone()
        },
        None => ComposerLink {
            url: url.to_owned().into(),
            preview,
            resolving: true,
            ..Default::default()
        },
    };
    let json = chips::node_json(&ComposerPart {
        link: Some(link),
        ..Default::default()
    })?;
    schema.node_from_json(&json).ok()
}

use nsh_base::rich_editor::model::Node;

/// Asks the app for `url`'s details, once (agentui's `resolveChip`).
pub(super) fn ask(composer: ComposerCx, url: &str) {
    let links = composer.links;
    if links.resolved.with(|r| r.contains_key(url)) || !links.asked.with(|a| a.insert(url.into())) {
        return;
    }
    let f = composer.resolve_link.with(|f| f.clone());
    f(url.to_owned().into());
}

/// An address pasted at the caret: its chip, resolving, and the bar.
pub(super) fn paste(composer: ComposerCx, url: &str) {
    if let Some(url) = insert(composer, url) {
        ask(composer, url);
    }
}

/// Inserts at the current selection and returns the address to resolve, if any.
pub(super) fn insert(composer: ComposerCx, url: &str) -> Option<&str> {
    let s = composer.session.with(|s| s.clone())?;
    let state = s.state();
    let done = composer.links.resolved.with(|r| r.get(url).cloned());
    let sel = state.selection();
    let mut tr = state.tr();
    // An address the app could not resolve stays an address.
    let Some(Some(node)) = (match &done {
        Some(None) => None,
        Some(Some(d)) => Some(chip(state.schema(), url, Some(d), false)),
        None => Some(chip(state.schema(), url, None, false)),
    }) else {
        tr.insert_text(url, None, None);
        let _ = s.dispatch(tr);
        composer.sync_sink_after(&s, &state);
        return None;
    };
    let at = sel.from();
    tr.replace_with_node(sel.from(), sel.to(), node).ok()?;
    let after = tr.mapping.map(sel.to(), 1);
    let doc = tr.doc().clone();
    tr.set_selection(nsh_base::rich_editor::state::TextSelection::create(
        &doc, after, None,
    ));
    s.dispatch(tr).ok()?;
    composer.sync_sink_after(&s, &state);
    composer.links.seen.replace(text_of(&s.state()));
    composer.links.pasted.set(Some(Pasted {
        url: url.into(),
        at,
        mode: PasteMode::Link,
    }));
    done.is_none().then_some(url)
}

/// The app's answer for `url` (agentui's `settle`): its resolving chips
/// take its details, or become its address.
pub(super) fn settle(composer: ComposerCx, url: &str, details: Option<ComposerLink>) {
    let links = composer.links;
    links.asked.with(|a| a.remove(url));
    links
        .resolved
        .with(|r| r.insert(url.into(), details.clone()));
    let Some(s) = composer.session.with(|s| s.clone()) else {
        return;
    };
    let state = s.state();
    let mut found = Vec::new();
    state.doc().descendants(&mut |node, pos, _, _| {
        if node.ty().name() == "linkChip"
            && chips::flag(node, "resolving")
            && node.attrs().get("url").and_then(Value::as_str) == Some(url)
        {
            found.push((pos, node.clone()));
        }
        true
    });
    if found.is_empty() {
        return;
    }
    let mut tr = state.tr();
    tr.set_add_to_history(false);
    // From the end, so the positions before stay.
    for (pos, node) in found.into_iter().rev() {
        match &details {
            Some(d) => {
                let preview = chips::flag(&node, "preview");
                if let Some(next) = chip(state.schema(), url, Some(d), preview) {
                    let _ = tr.replace_with_node(pos, pos + node.node_size(), next);
                }
            }
            None => {
                tr.insert_text(url, Some(pos), Some(pos + node.node_size()));
                if links
                    .pasted
                    .with_untracked(|p| p.as_ref().is_some_and(|p| p.at == pos))
                {
                    links.pasted.set(None);
                }
            }
        }
    }
    let _ = s.dispatch(tr);
}

/// The bar's choice (agentui's `pasteAs`).
fn paste_as(composer: ComposerCx, mode: PasteMode) {
    let links = composer.links;
    let Some(pasted) = links.pasted.get_untracked() else {
        return;
    };
    if pasted.mode == mode {
        return;
    }
    let Some(s) = composer.session.with(|s| s.clone()) else {
        return;
    };
    let state = s.state();
    let mut tr = state.tr();
    let url = pasted.url.clone();
    let units = url.encode_utf16().count();
    let caret = |tr: &mut Transaction, at: usize| {
        let doc = tr.doc().clone();
        tr.set_selection(nsh_base::rich_editor::state::TextSelection::create(
            &doc, at, None,
        ));
    };
    let next = if mode == PasteMode::Plain {
        let Some(node) = state.doc().node_at(pasted.at) else {
            return;
        };
        tr.insert_text(&url, Some(pasted.at), Some(pasted.at + node.node_size()));
        caret(&mut tr, pasted.at + units);
        Pasted { mode, ..pasted }
    } else if pasted.mode == PasteMode::Plain {
        let here = state
            .doc()
            .text_between(pasted.at, pasted.at + units, None, None);
        if here != url {
            return;
        }
        let done = links.resolved.with(|r| r.get(&url).cloned().flatten());
        let Some(node) = chip(
            state.schema(),
            &url,
            done.as_ref(),
            mode == PasteMode::Preview,
        ) else {
            return;
        };
        if tr
            .replace_with_node(pasted.at, pasted.at + units, node)
            .is_err()
        {
            return;
        }
        caret(&mut tr, pasted.at + 1);
        ask(composer, &url);
        Pasted { mode, ..pasted }
    } else {
        if tr
            .set_node_attribute(
                pasted.at,
                "preview",
                Value::Bool(mode == PasteMode::Preview),
            )
            .is_err()
        {
            return;
        }
        Pasted { mode, ..pasted }
    };
    let _ = s.dispatch(tr);
    links.seen.replace(text_of(&s.state()));
    links.pasted.set(Some(next));
}

/// The text changed: other than by the bar, it puts the bar away.
pub(super) fn changed(composer: ComposerCx, state: &EditorState) {
    let links = composer.links;
    if links.pasted.with_untracked(Option::is_some) && links.seen.with(|t| *t != text_of(state)) {
        links.pasted.set(None);
    }
}

/// The bar, over the composer's top edge at the address (agentui's
/// `PasteAsBar`, `absolute bottom-full -mb-1` at the address's left less
/// 4, kept inside the composer): "Paste as", Link, Preview and Plain text
/// (pressed as kept), "Esc". Escape, typing or a press elsewhere puts it
/// away.
pub(super) fn bar(composer: ComposerCx, anchor: ElementRef) -> impl IntoElement {
    let links = composer.links;
    // Where it stands, in the root view: the address's start, measured as
    // it shows (the frame's and the text box's places, the address's in
    // the text).
    let place = signal(None::<Bounds<Points>>);
    let width = signal(0.0f32);
    effect(move || {
        // Again once its width is known, to keep it inside the composer, and
        // as the composer is laid out again (a line with a chip is taller).
        width.get();
        composer.laid_out.get();
        let Some(at) = links.pasted.with(|p| p.as_ref().map(|p| p.at)) else {
            place.set(None);
            return;
        };
        let Some(coords) = composer
            .session
            .with(|s| s.as_ref().and_then(|s| s.coords_at_pos(at)))
        else {
            return;
        };
        spawn(async move {
            let frame = anchor.measure();
            let text_box = composer.editor_box.measure();
            let (Some(frame), Some(text_box)) = (frame.await, text_box.await) else {
                return;
            };
            let w = width.get_untracked();
            let left = frame.page.x.0;
            let right = left + frame.frame.size.width.0 - w;
            let x = (text_box.page.x.0 + coords.origin.x.0 - 4.0)
                .min(right)
                .max(left);
            place.try_set(Some(Bounds::new(
                Point::new(px(x), frame.page.y),
                Size::new(px(1.0), frame.frame.size.height),
            )));
        });
    });
    when(
        move || links.pasted.with(Option::is_some),
        move || {
            let mode = move || links.pasted.with(|p| p.as_ref().map(|p| p.mode));
            let option = move |m: PasteMode, icon: IconName| {
                let label = move || {
                    let l = composer.labels.get();
                    match m {
                        PasteMode::Link => l.paste_link,
                        PasteMode::Preview => l.paste_preview,
                        PasteMode::Plain => l.paste_plain,
                    }
                };
                // agentui's `aria-pressed`: a toggle, its state pressed (crate::press).
                nsh_base::toggle()
                    .accessibility_label(move || Some(label()))
                    .pressed(move || mode() == Some(m))
                    .relative()
                    .h_7()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .rounded(px(crate::theme::number::radius_md()))
                    .text_size(px(crate::theme::number::text_xs()))
                    .style_with(move |s| {
                        if mode() == Some(m) {
                            s.bg(color::muted()).text_color(color::foreground())
                        } else {
                            s.text_color(color::muted_foreground())
                        }
                    })
                    .hover(|s| s.style_with(|s| s.text_color(color::foreground())))
                    .on_change(move |_: &bool| paste_as(composer, m))
                    .child(glyph_stroked(move || icon, None, "2").size(px(14.0)))
                    .child(text(label))
            };
            overlay()
                .anchor_to(move || match place.get() {
                    Some(b) => nsh_core::overlay::OverlayAnchor::Bounds(b),
                    None => anchor.node().map_or(
                        nsh_core::overlay::OverlayAnchor::None,
                        nsh_core::overlay::OverlayAnchor::Node,
                    ),
                })
                .placement(Placement::Top)
                .align(Align::Start)
                .offset(px(-4.0))
                // A press elsewhere puts it away (agentui's `pointerdown` away).
                .on_press_outside(move |_: &Point<Points>| links.pasted.set(None))
                // Escape puts it away, the link kept as it is, and writing
                // goes on (agentui's bar's own Escape).
                .on_cancel(move || {
                    links.pasted.set(None);
                    composer.focus();
                })
                .child(
                    view()
                        .role(AccessibilityRole::Group)
                        .optional_label(move || Some(composer.labels.get().paste_as))
                        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .p_1()
                        .rounded(px(crate::theme::number::radius_lg()))
                        .bg(color::popover)
                        .text_color(color::popover_foreground)
                        .text_size(px(crate::theme::number::text_xs()))
                        .shadow_lg()
                        .child(
                            text(move || composer.labels.get().paste_as)
                                .ps_2()
                                .pe_1()
                                .text_color(color::subtle_foreground)
                                .accessible(false),
                        )
                        .child(option(PasteMode::Link, IconName::Link01))
                        .child(option(PasteMode::Preview, IconName::WebDesign01))
                        .child(option(PasteMode::Plain, IconName::Text))
                        .child(
                            text("Esc")
                                .ps_1()
                                .pe_2()
                                .text_size(px(crate::theme::number::text_2xs()))
                                .text_color(color::subtle_foreground)
                                .accessible(false),
                        ),
                )
        },
    )
}

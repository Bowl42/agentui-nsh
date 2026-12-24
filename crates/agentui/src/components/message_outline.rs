//! MessageOutline: agentui's `src/components/message-outline.tsx`, written
//! by hand: a long message's
//! outline, its headings (the one being read marked, those read darker)
//! beside it or in a popover from a pill over it, the previous and next
//! section, and a button that jumps to its end.
// tsx2rs-override: src/components/message-outline.tsx#MessageOutline
// source-sha256: 5f03c7bcda0d28ee017e3ec8dd2f97a63b145b42109fb4688a87294572f45892
// source-rev: 00d0a93

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use nsh_core::{LineHeight, prelude::*};

use crate::components::clamp::ClampScroll;
use crate::components::floating_button::floating_button;
use crate::components::markdown::{MarkdownHeading, MarkdownOutlineRegistry};
use crate::func::Func;
use crate::popup::PopupParts;
use crate::scroll::scroll;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};
use crate::ui::message_scroller::ScrollerLink;

type Count = Func<dyn Fn(f64) -> SharedString>;
type Position = Func<dyn Fn(f64, f64) -> SharedString>;

/// agentui's `MessageOutlineLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct MessageOutlineLabels {
    /// Over the headings, and the outline's name: "On this answer".
    #[prop(default = MessageOutlineLabels::default().title)]
    pub title: SharedString,
    /// The button to the previous section: "Previous section".
    #[prop(default = MessageOutlineLabels::default().previous)]
    pub previous: SharedString,
    /// The button to the next section: "Next section".
    #[prop(default = MessageOutlineLabels::default().next)]
    pub next: SharedString,
    /// The button that opens the message in a reader: "Open in reader".
    #[prop(default = MessageOutlineLabels::default().open)]
    pub open: SharedString,
    /// At the bottom while there is more below: "Jump to end · 4 screens".
    #[prop(default = MessageOutlineLabels::default().end)]
    pub end: Count,
    /// On the pill: which section of how many, "3 / 7".
    #[prop(default = MessageOutlineLabels::default().position)]
    pub position: Position,
}

impl Default for MessageOutlineLabels {
    fn default() -> Self {
        Self {
            title: "On this answer".into(),
            previous: "Previous section".into(),
            next: "Next section".into(),
            open: "Open in reader".into(),
            end: Func(Rc::new(|n: f64| {
                SharedString::from(format!(
                    "Jump to end · {n} {}",
                    if n == 1.0 { "screen" } else { "screens" }
                ))
            }) as Rc<dyn Fn(f64) -> SharedString>),
            position: Func(
                Rc::new(|i: f64, n: f64| SharedString::from(format!("{i} / {n}")))
                    as Rc<dyn Fn(f64, f64) -> SharedString>,
            ),
        }
    }
}

/// A heading of the message, as its outline shows it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct OutlineHeading {
    /// What [`MessageOutlineEvent::Select`] reports.
    pub id: SharedString,
    /// Its words.
    pub text: SharedString,
    /// Under another heading: shown further in.
    #[prop(default)]
    pub sub: bool,
}

/// Where the outline goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum MessageOutlineSide {
    /// `"auto"`: beside the message (the caller knows there is room).
    #[default]
    Auto,
    /// `"aside"`: beside the message.
    Aside,
    /// `"pill"`: a button over the message that opens it.
    Pill,
}

/// The props of [`MessageOutline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageOutlineProps {
    /// The message's headings, in order.
    #[prop(default)]
    pub headings: Prop<Vec<OutlineHeading>>,
    /// The heading of the section being read (an index).
    #[prop(default)]
    pub active: Prop<f64>,
    /// How much of the message has come into view, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// The message's height in views of what scrolls it.
    #[prop(default)]
    pub screens: Prop<f64>,
    /// The views still below the view.
    #[prop(default)]
    pub below: Prop<f64>,
    /// How many views tall the message is before the outline shows (3).
    #[prop(default = 3.0)]
    pub min_screens: Prop<f64>,
    /// Beside it, over it, or where it fits.
    #[prop(default)]
    pub side: Prop<MessageOutlineSide>,
    /// With `side` `"pill"`: false shows none (a minimap has its sections).
    #[prop(default = true)]
    pub pill: Prop<bool>,
    /// It has a button that opens the message in a reader ([`MessageOutlineEvent::Open`]).
    #[prop(default)]
    pub openable: Prop<bool>,
    /// It has a button that jumps to the end ([`MessageOutlineEvent::End`]).
    #[prop(default)]
    pub endable: Prop<bool>,
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<MessageOutlineLabels>,
    /// The end button's words, over `labels.end` (TSX's function label).
    pub end_label: Prop<Option<SharedString>>,
    /// The pill's position, over `labels.position` (TSX's function label).
    pub position_label: Prop<Option<SharedString>>,
    /// Optional content (e.g. a Rust [`crate::components::Markdown`]) whose
    /// headings and scroll geometry this outline observes directly.
    #[prop(default)]
    pub children: Prop<Children>,
    /// Optional test id; with children, its scroll is `<id>:scroll` and its
    /// nav container `<id>:navigation`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// A test id of a part, `<id>:<suffix>`.
fn part_id(id: Prop<Option<SharedString>>, suffix: &str) -> Option<String> {
    untracked(|| id.get()).map(|id| format!("{id}:{suffix}"))
}

/// A heading discovered from a descendant Rust [`crate::components::Markdown`].
#[derive(Clone)]
struct ObservedEntry {
    id: SharedString,
    text: SharedString,
    sub: bool,
    top: f64,
    element: ElementRef,
}

impl PartialEq for ObservedEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.text == other.text
            && self.sub == other.sub
            && (self.top - other.top).abs() < 0.5
            && self.element == other.element
    }
}

/// The events of a [`MessageOutline`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageOutlineEvent {
    /// A heading was chosen (by its id): go to its section.
    #[args(id)]
    Select(SharedString),
    /// The message is to open in a reader.
    Open,
    /// Go to the message's end.
    End,
}

/// agentui's `MessageOutline`: either from the reading geometry its caller
/// measures, or wrapping children (e.g. Rust [`crate::components::Markdown`])
/// in a scroll whose headings it discovers through [`MarkdownOutlineRegistry`].
/// Once the message is `minScreens` views tall with two headings or more, its
/// outline (agentui's `MessageOutlineNav`) appears beside it or as a pill
/// opening a popover; while more than a view is below, a button jumps to its
/// end.
#[component]
pub fn MessageOutline(
    props: MessageOutlineProps,
    cx: Scope<MessageOutlineEvent>,
) -> impl IntoElement {
    let has_children = !untracked(|| props.children.with(|c| c.is_empty()));
    if has_children {
        return observed_outline(props, cx).into_element();
    }
    let headings = computed(move || props.headings.get());
    let progress = computed(move || props.progress.get());
    let screens = computed(move || props.screens.get());
    let below = computed(move || props.below.get());
    let active = computed(move || {
        let last = headings.with(Vec::len).saturating_sub(1) as f64;
        props.active.get().min(last).max(0.0) as usize
    });
    let select: Rc<dyn Fn(usize)> = Rc::new(move |i: usize| {
        if let Some(h) = headings.with_untracked(|hs| hs.get(i).cloned()) {
            cx.emit(MessageOutlineEvent::Select(h.id));
        }
    });
    let on_end: Rc<dyn Fn()> = Rc::new(move || cx.emit(MessageOutlineEvent::End));
    let (test_id, endable, side) = (props.test_id, props.endable, props.side);
    outline_surface(
        props,
        headings,
        active,
        progress,
        screens,
        below,
        endable,
        computed(move || side.get() == MessageOutlineSide::Pill),
        select,
        on_end,
        cx,
    )
    .part_test_id(test_id)
    .into_element()
}

/// Children-observing mode: provides [`MarkdownOutlineRegistry`] so
/// descendant Rust Markdowns report their headings and refs directly, and
/// renders the outline beside or over them. agentui's follows what scrolls
/// it: inside a scroller (a `MessageScroller`, or another outline's
/// scroll: [`ClampScroll`]) it reads that one's offset and viewport, so many
/// answers share one scroll (agentui's Many) and only a long one with
/// headings measures as it scrolls; with none around, it wraps its children
/// in a scroll of its own (`<id>:scroll`), as agentui's follows the page.
fn observed_outline(props: MessageOutlineProps, cx: Scope<MessageOutlineEvent>) -> View {
    let around = use_context::<ClampScroll>();
    // The message's top in the content of the scroller around (shared mode).
    let body_top = signal(0.0f64);
    let body_ref = element_ref();
    type SourceMap = HashMap<u64, (Vec<MarkdownHeading>, HashMap<SharedString, ElementRef>)>;
    let sources: Rc<RefCell<SourceMap>> = Rc::new(RefCell::new(HashMap::new()));
    let entries: Signal<Vec<ObservedEntry>> = signal(Vec::new());
    let offset = signal(0.0f64);
    let viewport_h = signal(0.0f64);
    let content_h = signal(0.0f64);
    let width = signal(0.0f64);
    let scroll_ref = element_ref();
    let revision = Rc::new(Cell::new(0u64));
    let disposed = Rc::new(Cell::new(false));
    {
        let disposed = disposed.clone();
        let revision = revision.clone();
        cleanup(move || {
            disposed.set(true);
            revision.set(revision.get().wrapping_add(1));
        });
    }

    let recompute: Rc<dyn Fn()> = {
        let sources = sources.clone();
        let revision = revision.clone();
        let disposed = disposed.clone();
        Rc::new(move || {
            let version = revision.get().wrapping_add(1);
            revision.set(version);
            let sources = sources.clone();
            let revision = revision.clone();
            let disposed = disposed.clone();
            spawn(async move {
                // Headings are placed in the message: in its own scroll's
                // content, or from the message's top in a scroller around.
                // Every measure of a pass goes out at once, with the scroll
                // offset read now: one commit's layout answers them all
                // (nsh-core 0.8.1 `ElementRef::measure`, element_ref.rs
                // 543-548). Awaited one after another, each would answer
                // from a later commit, and a scroller still settling at its
                // end in between would leave the message's top and its
                // headings' places from different offsets.
                let frame = if around.is_some() {
                    body_ref
                } else {
                    scroll_ref
                };
                let snapshot: Vec<(Vec<MarkdownHeading>, HashMap<SharedString, ElementRef>)> =
                    sources.borrow().values().cloned().collect();
                // One heading or none: no outline, nothing to measure
                // (agentui's Many: they cost little).
                let many = snapshot.iter().map(|(hs, _)| hs.len()).sum::<usize>() >= 2;
                let frame_at = frame.measure();
                let around_at = around.map(|a| (a.viewport.measure(), a.offset.get_untracked()));
                let own_offset = offset.get_untracked();
                let heading_at: Vec<_> = if many {
                    snapshot
                        .into_iter()
                        .flat_map(|(hs, refs)| {
                            hs.into_iter()
                                .filter_map(move |h| refs.get(&h.id).map(|&el| (h, el)))
                        })
                        .map(|(h, el)| (h, el, el.measure()))
                        .collect()
                } else {
                    Vec::new()
                };
                let Some(vp) = frame_at.await else {
                    return;
                };
                if version != revision.get() || disposed.get() {
                    return;
                }
                let base = if let Some((view_at, at)) = around_at {
                    let Some(view) = view_at.await else {
                        return;
                    };
                    if version != revision.get() || disposed.get() {
                        return;
                    }
                    let top = vp.page.y.0 as f64 - view.page.y.0 as f64 + at;
                    if (body_top.get_untracked() - top).abs() > 0.5 {
                        body_top.set(top);
                    }
                    let h = view.frame.size.height.0 as f64;
                    if (viewport_h.get_untracked() - h).abs() > 0.5 {
                        viewport_h.set(h);
                    }
                    0.0
                } else {
                    own_offset
                };
                if !many {
                    if entries.with_untracked(|cur| !cur.is_empty()) {
                        entries.set(Vec::new());
                    }
                    return;
                }
                let mut raw: Vec<(MarkdownHeading, f64, ElementRef)> = Vec::new();
                for (h, el, at) in heading_at {
                    let Some(b) = at.await else {
                        continue;
                    };
                    if version != revision.get() || disposed.get() {
                        return;
                    }
                    let top = b.page.y.0 as f64 - vp.page.y.0 as f64 + base;
                    raw.push((h, top, el));
                }
                if version != revision.get() || disposed.get() {
                    return;
                }
                raw.sort_by(|a, b| a.1.total_cmp(&b.1));
                let top_level = raw.iter().map(|(h, _, _)| h.level).min().unwrap_or(2);
                let next: Vec<ObservedEntry> = raw
                    .into_iter()
                    .map(|(h, top, element)| ObservedEntry {
                        id: h.id,
                        text: h.text,
                        sub: h.level > top_level,
                        top,
                        element,
                    })
                    .collect();
                if entries.with_untracked(|cur| *cur != next) {
                    entries.set(next);
                }
            });
        })
    };

    let registry = MarkdownOutlineRegistry {
        report: {
            let sources = sources.clone();
            let recompute = recompute.clone();
            Rc::new(move |source_id, hs, refs| {
                sources.borrow_mut().insert(source_id, (hs, refs));
                recompute();
            })
        },
        remove: {
            let sources = sources.clone();
            let recompute = recompute.clone();
            Rc::new(move |source_id| {
                sources.borrow_mut().remove(&source_id);
                recompute();
            })
        },
    };
    provide_context(registry);
    if let Some(around) = around {
        // How far into the message the scroller around reads; a long one
        // with headings measures again as it scrolls (agentui follows its
        // scroll only once it is `minScreens` views tall).
        let follow = recompute.clone();
        effect(move || {
            let at = around.offset.get();
            offset.set((at - body_top.get_untracked()).max(0.0));
            let tall = content_h.get_untracked() / viewport_h.get_untracked().max(1.0)
                >= props.min_screens.get_untracked();
            if tall && entries.with_untracked(|e| e.len() >= 2) {
                follow();
            }
        });
        effect(move || {
            let top = body_top.get();
            offset.set((around.offset.get_untracked() - top).max(0.0));
        });
    } else {
        provide_context(ClampScroll {
            viewport: scroll_ref,
            offset: computed(move || offset.get()),
        });
    }

    let headings = computed(move || {
        entries.with(|es| {
            es.iter()
                .map(|e| OutlineHeading {
                    id: e.id.clone(),
                    text: e.text.clone(),
                    sub: e.sub,
                })
                .collect::<Vec<_>>()
        })
    });
    let active = computed(move || {
        let y = offset.get() + 24.0;
        entries.with(|es| {
            let mut idx = 0usize;
            for (i, e) in es.iter().enumerate() {
                if e.top <= y {
                    idx = i;
                }
            }
            idx
        })
    });
    let progress = computed(move || {
        let denom = (content_h.get() - viewport_h.get()).max(1.0);
        (offset.get() / denom * 100.0).clamp(0.0, 100.0)
    });
    let screens = computed(move || content_h.get() / viewport_h.get().max(1.0));
    let below = computed(move || {
        (content_h.get() - viewport_h.get() - offset.get()).max(0.0) / viewport_h.get().max(1.0)
    });
    let is_pill = computed(move || match props.side.get() {
        MessageOutlineSide::Pill => true,
        MessageOutlineSide::Aside => false,
        MessageOutlineSide::Auto => {
            let w = width.get();
            w > 0.0 && w < 560.0
        }
    });
    let shown = move || {
        headings.with(Vec::len) >= 2
            && screens.get() >= props.min_screens.get()
            && !(is_pill.get() && !props.pill.get())
    };
    let show_end = move || below.get() > 0.0;

    // A jump in the scroller around is the reader's: a MessageScroller
    // stops following its end first (and drops its pending jumps), so a
    // reply still streaming does not pull them back down.
    let link = around.and_then(|_| ScrollerLink::of(None));
    let held = link.clone();
    let jump = Rc::new(move |around: ClampScroll, y: f64| match &link {
        Some(link) => link.jump_to(y),
        None => around
            .viewport
            .scroll_to(Point::new(px(0.0), px(y.max(0.0) as f32)), false),
    });
    // The outline's owner, for the jump's task: a listener runs under the
    // owner it was made under and a task ends with the owner it was spawned
    // under (nsh-core-0.8.1 src/element/builder.rs:56-63,
    // src/element/ambient.rs:1489-1513), and a pick in the pill's popup
    // closes that popup, disposing what is in it (this crate's
    // src/popup.rs:651-655), which would end the jump before its measures
    // answer.
    let outline_owner = Owner::current();
    let select: Rc<dyn Fn(usize)> = {
        let jump = jump.clone();
        Rc::new(move |i: usize| {
            if let Some(entry) = entries.with_untracked(|es| es.get(i).cloned()) {
                match around {
                    // A reveal leaves lists alone (nsh-core-0.8.1
                    // src/core/measure.rs:491-497): the scroller around is
                    // scrolled to the heading itself, where it is now. The
                    // scroller lets go of its end first, so nothing moves
                    // it between the measure and the jump; the heading and
                    // the view answer from one commit, at the offset read
                    // with them (the entries' places are a pass's, which a
                    // growing reply may have left behind).
                    Some(around) => {
                        if let Some(link) = &held {
                            link.release();
                        }
                        let heading_at = entry.element.measure();
                        let view_at = around.viewport.measure();
                        let at = around.offset.get_untracked();
                        let known = body_top.get_untracked() + entry.top;
                        let jump = jump.clone();
                        outline_owner.run(|| {
                            spawn(async move {
                                let y = match (heading_at.await, view_at.await) {
                                    (Some(h), Some(v)) => at + (h.page.y.0 - v.page.y.0) as f64,
                                    _ => known,
                                };
                                jump(around, y);
                            })
                        });
                    }
                    None => entry.element.reveal(
                        RevealOptions::default()
                            .vertical(ScrollAlignment::Start)
                            .animated(false),
                    ),
                }
                entry.element.focus();
                cx.emit(MessageOutlineEvent::Select(entry.id));
            }
        })
    };
    let on_end: Rc<dyn Fn()> = Rc::new(move || {
        match around {
            // The message's end at the view's bottom.
            Some(around) => {
                let y = body_top.get_untracked() + content_h.get_untracked()
                    - viewport_h.get_untracked();
                jump(around, y);
            }
            None => scroll_ref.scroll_to(
                Point::new(px(0.0), px(content_h.get_untracked() as f32)),
                false,
            ),
        }
        cx.emit(MessageOutlineEvent::End);
    });

    let recompute_vp = recompute.clone();
    let recompute_body = recompute;
    let open = signal(false);
    let select_nav: Rc<dyn Fn(usize)> = {
        let select = select.clone();
        Rc::new(move |i: usize| {
            open.set(false);
            select(i);
        })
    };
    let parts = NavParts {
        headings,
        progress,
        labels: props.labels,
        openable: props.openable,
    };
    let nav: Rc<dyn Fn() -> View> =
        Rc::new(move || outline_nav(parts, active, select_nav.clone(), cx));
    let end_btn = {
        let on_end = on_end.clone();
        move || outline_end_button(props.labels, props.end_label, below, on_end.clone())
    };
    let pill_bar = {
        let nav = nav.clone();
        move || {
            outline_pill_bar(
                props.labels,
                props.position_label,
                headings,
                active,
                open,
                nav.clone(),
            )
        }
    };

    // Its own scroll fills the room it is given; in a scroller, the
    // message is as tall as it is.
    let fills = around.is_none();
    view()
        .part_test_id(props.test_id)
        .when(fills, |v| v.flex_1().min_h_0())
        .flex_row()
        .gap_4()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0 as f64))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex_col()
                .child(when(move || shown() && is_pill.get(), pill_bar))
                .child(if around.is_some() {
                    // In the scroller around: the message as it is.
                    view()
                        .element_ref(&body_ref)
                        .gap_3()
                        .on_layout(move |b: &Bounds<Points>| {
                            let h = b.size.height.0 as f64;
                            let changed = (content_h.get_untracked() - h).abs() > 0.5;
                            content_h.set(h);
                            if changed {
                                recompute_vp();
                            }
                        })
                        .child(props.children)
                        .into_element()
                } else {
                    scroll()
                        .element_ref(&scroll_ref)
                        .when_some(part_id(props.test_id, "scroll"), |e, id| e.test_id(&id))
                        .flex_1()
                        .min_w_0()
                        .on_layout(move |b: &Bounds<Points>| {
                            let h = b.size.height.0 as f64;
                            let changed = (viewport_h.get_untracked() - h).abs() > 0.5;
                            viewport_h.set(h);
                            if changed {
                                recompute_vp();
                            }
                        })
                        .on_scroll(move |e: &ScrollEvent| {
                            offset.set(e.offset.y.0 as f64);
                            viewport_h.set(e.size.height.0 as f64);
                            content_h.set(e.content_size.height.0 as f64);
                        })
                        .child(
                            view()
                                .gap_3()
                                .on_layout(move |b: &Bounds<Points>| {
                                    let h = b.size.height.0 as f64;
                                    let changed = (content_h.get_untracked() - h).abs() > 0.5;
                                    content_h.set(h);
                                    if changed {
                                        recompute_body();
                                    }
                                })
                                .child(props.children),
                        )
                        .into_element()
                })
                .child(when(move || is_pill.get() && show_end(), end_btn.clone())),
        )
        .child(when(
            move || !is_pill.get(),
            move || {
                let end_btn = end_btn.clone();
                let nav = nav.clone();
                // In a scroller around, held at the view's top while the
                // message passes under it (agentui's `sticky top-0`).
                let nav_h = signal(0.0f64);
                view()
                    .when_some(part_id(props.test_id, "navigation"), |e, id| e.test_id(&id))
                    .w_56()
                    .flex_shrink_0()
                    // Its own height, not the row's: stretched, it would be
                    // as tall as the message and leave no room to travel.
                    .self_start()
                    .flex_col()
                    .gap_2()
                    .on_layout(move |b: &Bounds<Points>| nav_h.set(b.size.height.0 as f64))
                    .style_with(move |s| {
                        if fills {
                            return s;
                        }
                        // An offset, not a transform (a choice): the frame,
                        // where presses land, moves with it (hit extents come
                        // from frames, nsh-core-0.8.1 src/core/measure.rs:734-766).
                        let room = (content_h.get() - nav_h.get()).max(0.0);
                        s.relative().top(px(offset.get().min(room) as f32))
                    })
                    .child(when(shown, move || nav()))
                    .child(when(show_end, end_btn))
            },
        ))
}

#[allow(clippy::too_many_arguments)]
fn outline_surface(
    props: MessageOutlineProps,
    headings: Memo<Vec<OutlineHeading>>,
    active: Memo<usize>,
    progress: Memo<f64>,
    screens: Memo<f64>,
    below: Memo<f64>,
    endable: Prop<bool>,
    pill: Memo<bool>,
    select: Rc<dyn Fn(usize)>,
    on_end: Rc<dyn Fn()>,
    cx: Scope<MessageOutlineEvent>,
) -> View {
    let shown = move || {
        headings.with(Vec::len) >= 2
            && screens.get() >= props.min_screens.get()
            && !(pill.get() && !props.pill.get())
    };
    let open = signal(false);
    let select_nav: Rc<dyn Fn(usize)> = Rc::new(move |i: usize| {
        open.set(false);
        select(i);
    });
    let parts = NavParts {
        headings,
        progress,
        labels: props.labels,
        openable: props.openable,
    };
    let nav: Rc<dyn Fn() -> View> =
        Rc::new(move || outline_nav(parts, active, select_nav.clone(), cx));
    let pill_bar = {
        let nav = nav.clone();
        move || {
            outline_pill_bar(
                props.labels,
                props.position_label,
                headings,
                active,
                open,
                nav.clone(),
            )
        }
    };
    view()
        .relative()
        .min_w_0()
        .child(when(move || shown() && pill.get(), pill_bar))
        .child(when(move || shown() && !pill.get(), move || nav()))
        .child(when(
            move || below.get() > 0.0 && endable.get(),
            move || outline_end_button(props.labels, props.end_label, below, on_end.clone()),
        ))
}

fn outline_pill_bar(
    labels: Prop<MessageOutlineLabels>,
    position_label: Prop<Option<SharedString>>,
    headings: Memo<Vec<OutlineHeading>>,
    active: Memo<usize>,
    open: Signal<bool>,
    nav: Rc<dyn Fn() -> View>,
) -> View {
    let title = move || labels.with(|l| l.title.clone());
    let count = move || headings.with(Vec::len);
    let position = move || {
        position_label
            .get()
            .unwrap_or_else(|| (labels.get().position)((active.get() + 1) as f64, count() as f64))
    };
    let current = move || {
        headings
            .with(|hs| hs.get(active.get()).map(|h| h.text.clone()))
            .unwrap_or_default()
    };
    let popup =
        crate::popup::Popup::held(move || Some(open.get()), false, move |v| open.set(v), false);
    let small = |s: nsh_core::element::StyleRefinement| {
        s.text_size(px(number::text_2xs()))
            .line_height(LineHeight::Points(px(number::leading_2xs())))
            .text_color(color::muted_foreground())
    };
    // On a band of the page's colour, so the text scrolling past
    // doesn't show round the button.
    view()
        .flex_row()
        .py_2()
        .mb_1()
        .style_with(|s| s.bg(color::background()))
        .child(
            nsh_base::button()
                .element_ref(&popup.anchor)
                .test_id("message-outline-trigger")
                .expanded(move || Some(open.get()))
                .has_popup(true)
                .accessibility_label(move || {
                    Some(SharedString::from(format!(
                        "{}: {} {}",
                        title(),
                        current(),
                        position()
                    )))
                })
                .on_press(move || open.set(!open.get_untracked()))
                // agentui's FloatingButton as a 32pt tab of the section.
                .flex_row()
                .h_8()
                .max_w(relative(1.0))
                .items_center()
                .gap_2()
                .ps_3()
                .pe_2()
                .style_with(|s| {
                    s.rounded(px(number::radius_lg()))
                        .bg(color::background())
                        .text_color(color::foreground())
                        .shadow(crate::theme::shadow::FLOAT.layers())
                        .dark(|s| s.bg(color::muted()))
                })
                .hover(|s| s.style_with(|s| s.bg(color::muted()).dark(|s| s.bg(color::accent()))))
                .focus_visible(|s| {
                    s.ring(px(3.0))
                        .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                })
                .child(glyph_stroked(|| IconName::ListView, Some(IconTone::Muted), "2").size_4())
                .child(
                    text(current)
                        .min_w_0()
                        .flex_shrink(1.0)
                        .truncate()
                        .style_with(|s| {
                            s.text_size(px(number::text_2sm()))
                                .line_height(LineHeight::Points(px(number::leading_2sm())))
                        }),
                )
                .child(
                    text(position)
                        .flex_shrink_0()
                        .tabular_nums()
                        .style_with(small),
                )
                .child(
                    glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Muted), "2").size_4(),
                ),
        )
        .child(crate::popup::positioner(
            Some(popup),
            None,
            || {},
            move |o| {
                o.placement(|| Placement::Bottom)
                    .align(|| Align::Start)
                    .offset(|| px(4.0))
                    .z_index(50)
                    .child(
                        scroll()
                            .popup_dialog()
                            .optional_label(move || Some(title()))
                            .p_3()
                            .shadow_md()
                            .max_h(crate::popup::available_height())
                            .style_with(|s| {
                                s.rounded(px(number::radius_2xl()))
                                    .bg(color::popover())
                                    .text_color(color::popover_foreground())
                            })
                            .child(view().flex_shrink_0().child(nav())),
                    )
            },
        ))
}

fn outline_end_button(
    labels: Prop<MessageOutlineLabels>,
    end_label: Prop<Option<SharedString>>,
    below: Memo<f64>,
    on_end: Rc<dyn Fn()>,
) -> View {
    view().flex_row().justify_center().child(
        floating_button()
            .test_id("message-outline-end")
            .on_press(move || on_end())
            .child(glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Muted), "2").size_4())
            .child(
                text(move || {
                    end_label
                        .get()
                        .unwrap_or_else(|| (labels.get().end)(below.get().ceil()))
                })
                .style_with(|s| s.text_color(color::muted_foreground())),
            ),
    )
}

/// What the nav reads of the outline's props.
#[derive(Clone, Copy)]
struct NavParts {
    headings: Memo<Vec<OutlineHeading>>,
    progress: Memo<f64>,
    labels: Prop<MessageOutlineLabels>,
    openable: Prop<bool>,
}

/// agentui's `MessageOutlineNav`: "On this answer" and how far the reader
/// is, its headings, then the previous and next section and, openable, the
/// reader.
fn outline_nav(
    props: NavParts,
    active: Memo<usize>,
    select: Rc<dyn Fn(usize)>,
    cx: Scope<MessageOutlineEvent>,
) -> View {
    let title = move || props.labels.with(|l| l.title.clone());
    let size = |s: nsh_core::element::StyleRefinement| {
        s.text_size(px(number::text_2sm()))
            .line_height(LineHeight::Points(px(number::leading_2sm())))
    };
    view()
        .role(AccessibilityRole::Navigation)
        .optional_label(move || Some(title()))
        .test_id("message-outline-nav")
        .w_48()
        .flex_col()
        .style_with(size)
        .child(
            view()
                .flex_row()
                .h_7()
                .items_center()
                .justify_between()
                .font_weight(FontWeight::MEDIUM)
                .style_with(|s| {
                    s.text_size(px(number::text_2xs()))
                        .line_height(LineHeight::Points(px(number::leading_2xs())))
                        .text_color(color::subtle_foreground())
                })
                .child(text(title).accessible(false))
                .child(
                    text(move || SharedString::from(format!("{}%", props.progress.get().round())))
                        .tabular_nums(),
                ),
        )
        .child(view().role(AccessibilityRole::List).child(each(
            move || props.headings.get(),
            |h: &OutlineHeading| h.id.clone(),
            {
                let select = select.clone();
                move |h: ReadSignal<OutlineHeading>, i: ReadSignal<usize>| {
                    let select = select.clone();
                    let current = move || i.get() == active.get();
                    let read = move || i.get() < active.get();
                    nsh_base::button()
                        .selected(current)
                        .accessibility_label(move || Some(h.with(|h| h.text.clone())))
                        .on_press(move || select(i.get_untracked()))
                        .relative()
                        .flex_row()
                        .h_7()
                        .w_full()
                        .items_center()
                        .border_l_1()
                        .style_with(move |s| {
                            let s = s
                                .border_color(color::border())
                                .text_color(color::subtle_foreground());
                            let s = if h.with(|h| h.sub) {
                                s.pl_6()
                            } else {
                                s.pl_3()
                            };
                            if current() {
                                s.border_color(color::foreground())
                                    .text_color(color::foreground())
                            } else if read() {
                                s.text_color(color::muted_foreground())
                            } else {
                                s
                            }
                        })
                        .hover(|s| {
                            s.style_with(move |s| {
                                if read() {
                                    s
                                } else {
                                    s.text_color(color::foreground())
                                }
                            })
                        })
                        .focus_visible(|s| {
                            s.ring(px(3.0))
                                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                        })
                        .child(
                            // The current heading's 2pt bar, over its border.
                            view()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(px(-1.0))
                                .w_0p5()
                                .style_with(move |s| {
                                    let s = s.bg(color::foreground());
                                    if current() { s } else { s.hidden() }
                                }),
                        )
                        .child(
                            text(move || h.with(|h| h.text.clone()))
                                .min_w_0()
                                .truncate()
                                .style_with(move |s| {
                                    if current() {
                                        s.font_weight(FontWeight::MEDIUM)
                                    } else {
                                        s
                                    }
                                }),
                        )
                }
            },
        )))
        .child(
            view()
                .flex_row()
                .mt_3()
                .ml(px(-8.0))
                .gap_0p5()
                .child(outline_button(
                    move || props.labels.with(|l| l.previous.clone()),
                    IconName::ArrowUp02,
                    move || active.get() == 0,
                    {
                        let select = select.clone();
                        move || select(active.get_untracked().wrapping_sub(1))
                    },
                ))
                .child(outline_button(
                    move || props.labels.with(|l| l.next.clone()),
                    IconName::ArrowDown02,
                    move || active.get() + 1 >= props.headings.with(Vec::len),
                    move || select(active.get_untracked() + 1),
                ))
                .child(when(
                    move || props.openable.get(),
                    move || {
                        outline_button(
                            move || props.labels.with(|l| l.open.clone()),
                            IconName::ArrowExpand01,
                            || false,
                            move || cx.emit(MessageOutlineEvent::Open),
                        )
                    },
                )),
        )
}

/// agentui's `OutlineButton`: a 28pt ghost icon button, its 14pt arrow in
/// the faintest grey till hovered, its name in a tooltip.
fn outline_button(
    label: impl Fn() -> SharedString + Copy + 'static,
    icon: IconName,
    disabled: impl Fn() -> bool + 'static,
    press: impl Fn() + 'static,
) -> crate::ui::button::ButtonElement {
    button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .disabled(disabled)
        .accessibility_label(move || Some(label()))
        .tooltip(crate::ui::tooltip::tooltip().child(text(label)))
        .on_press(press)
        .group()
        .child(
            glyph_stroked(move || icon, Some(IconTone::Subtle), "2")
                .size_3p5()
                .group_hover(|s| s.style_with(|s| s.tint_color(color::foreground()))),
        )
}

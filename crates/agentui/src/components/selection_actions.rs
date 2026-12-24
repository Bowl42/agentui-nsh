//! SelectionActions, SelectionAction and SelectionQuote: agentui's
//! `src/components/selection-actions.tsx`, written by hand (tools/tsx2rs
//!, "The turn's family by hand"): a selectable region whose
//! selected text gets a bar of actions over it (Quote, Explain). nsh's
//! selection gives the region's plain text and its UTF-16 start. Markdown
//! descendants supply the document for reconstructing the selected fragment.
// tsx2rs-override: src/components/selection-actions.tsx#SelectionActions
// source-sha256: 5a9021582ec4e4a1761b912a6f9b44408df9a3893a0fae4eb8348f703564bf26
// source-rev: 00d0a93
// tsx2rs-override: src/components/selection-actions.tsx#SelectionAction
// source-sha256: 4dc476cc7bb45cefacc451fc94b0bfabdeb41a391f0b3d77f4524a1040c767db
// source-rev: 00d0a93
// tsx2rs-override: src/components/selection-actions.tsx#SelectionQuote
// source-sha256: 4e78eb5da867902ce68204da52c65eef3b4640ce5a6c9a9dd80b5fa3f80608c9
// source-rev: 00d0a93

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use nsh_base::text_view::{Block, Document, Inline};

use nsh_core::{
    LineHeight,
    element::{Idiom, KeyOptions, Spawned, TextSelectionEvent},
    keymap::{OverFocused, When},
    prelude::*,
};

use crate::theme::{color, number};
use crate::ui::icon::{IconName, glyph};
use crate::ui::text::{TextSize, TextTone, TextWeight, plain_text};

/// Screen bounds of a text selection, in page points.
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct SelectionBounds {
    /// Left edge in page coordinates.
    pub x: f64,
    /// Top edge in page coordinates.
    pub y: f64,
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
}

/// agentui's `SelectionActionsSelection`: what was selected, as the
/// actions get it.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct SelectionActionsSelection {
    /// The selected text, as a copy gives it.
    pub text: SharedString,
    /// Where it starts in the region's text, in UTF-16 code units, when
    /// the platform knows it.
    pub start: Option<f64>,
    /// The selection's page bounds, when the platform knows them.
    pub bounds: Option<SelectionBounds>,
}

/// agentui's `SelectionActionsLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SelectionActionsLabels {
    /// The bar's name for screen readers: "Selection actions".
    #[prop(default = SelectionActionsLabels::default().toolbar)]
    pub toolbar: SharedString,
    /// Said in the bar past `maxLength`: "Selection is too long to quote".
    #[prop(default = SelectionActionsLabels::default().too_long)]
    pub too_long: SharedString,
}

impl Default for SelectionActionsLabels {
    fn default() -> Self {
        Self {
            toolbar: "Selection actions".into(),
            too_long: "Selection is too long to quote".into(),
        }
    }
}

/// agentui's `SelectionQuoteLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SelectionQuoteLabels {
    /// The button: "Quote".
    #[prop(default = SelectionQuoteLabels::default().quote)]
    pub quote: SharedString,
}

impl Default for SelectionQuoteLabels {
    fn default() -> Self {
        Self {
            quote: "Quote".into(),
        }
    }
}

thread_local! {
    /// The region whose bar shows: one at a time, as agentui's.
    static SHOWN: RefCell<Weak<Region>> = const { RefCell::new(Weak::new()) };
}

/// Pure press-hold state machine: keeps the bar open when a pointer press on
/// the bar clears the platform selection before the press completes.
#[derive(Debug, Default)]
struct HoldState {
    held: Cell<bool>,
    cleared: Cell<bool>,
}

impl HoldState {
    fn retain(&self) {
        self.held.set(true);
    }

    /// Returns `true` if the selection cleared while held and dismissal should run now.
    fn release(&self) -> bool {
        self.held.set(false);
        self.cleared.get()
    }

    /// Returns `true` if not held and a delayed dismissal should be scheduled.
    fn on_clear(&self) -> bool {
        self.cleared.set(true);
        !self.held.get()
    }

    fn on_select(&self) {
        self.cleared.set(false);
    }

    fn reset(&self) {
        self.held.set(false);
        self.cleared.set(false);
    }
}

fn selection_bounds(page: Option<Bounds<Points>>) -> Option<SelectionBounds> {
    page.map(|b| SelectionBounds {
        x: b.origin.x.0 as f64,
        y: b.origin.y.0 as f64,
        width: b.size.width.0 as f64,
        height: b.size.height.0 as f64,
    })
}

struct Action {
    node: ElementRef,
    left: Rc<Cell<f32>>,
    disabled: Prop<bool>,
}

type Source = Rc<dyn Fn() -> Document>;

pub(super) fn register_source(read: impl Fn() -> Document + 'static) {
    if let Some(RegionContext(region)) = use_context::<RegionContext>() {
        let source: Source = Rc::new(read);
        region.sources.borrow_mut().push(source.clone());
        cleanup(move || {
            region
                .sources
                .borrow_mut()
                .retain(|item| !Rc::ptr_eq(item, &source))
        });
    }
}

struct Fragment {
    start: usize,
    end: usize,
    cursor: usize,
}

impl Fragment {
    fn take(&mut self, text: &str) -> String {
        let start = self.start.saturating_sub(self.cursor);
        let end = self.end.saturating_sub(self.cursor).min(text.len());
        self.cursor += text.len();
        text.get(start..end).unwrap_or_default().to_owned()
    }

    fn inline(&mut self, nodes: &[Inline]) -> String {
        let mut out = String::new();
        for node in nodes {
            let body = match node {
                Inline::Strong { content }
                | Inline::Emphasis { content }
                | Inline::Strikethrough { content }
                | Inline::Underline { content }
                | Inline::Highlight { content, .. }
                | Inline::TextStyle { content, .. }
                | Inline::Superscript { content }
                | Inline::Subscript { content }
                | Inline::Small { content }
                | Inline::Link { content, .. } => self.inline(content),
                _ => self.take(&node.plain_text()),
            };
            if body.is_empty() {
                continue;
            }
            out.push_str(&match node {
                Inline::Strong { .. } => format!("**{body}**"),
                Inline::Emphasis { .. } => format!("_{body}_"),
                Inline::Code { .. } => format!("`{body}`"),
                Inline::Link { url, .. } if !url.is_empty() && body != *url => {
                    format!("[{body}]({url})")
                }
                _ => body,
            });
        }
        out
    }

    fn blocks(&mut self, blocks: &[Block], separator: &str, depth: usize) -> String {
        let mut result = Vec::new();
        for (index, block) in blocks.iter().enumerate() {
            if index > 0 {
                self.cursor += separator.len();
            }
            let body = match block {
                Block::Paragraph { content } => self.inline(content),
                Block::Heading { level, content, .. } => {
                    let body = self.inline(content);
                    if body.is_empty() {
                        continue;
                    }
                    format!("{} {body}", "#".repeat(*level as usize))
                }
                Block::CodeBlock(code) => {
                    let body = self.take(code.code.trim_end_matches('\n'));
                    if body.is_empty() {
                        continue;
                    }
                    format!(
                        "```{}\n{body}\n```",
                        code.language.as_deref().unwrap_or_default()
                    )
                }
                Block::Blockquote { children, .. } => self
                    .blocks(children, "\n\n", depth)
                    .lines()
                    .map(|line| format!("> {line}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
                Block::List {
                    items,
                    ordered,
                    start,
                    ..
                } => {
                    let mut rows = Vec::new();
                    for (at, item) in items.iter().enumerate() {
                        if at > 0 {
                            self.cursor += 1;
                        }
                        let body = self.blocks(&item.children, "\n", depth + 1);
                        if body.is_empty() {
                            continue;
                        }
                        let prefix = if *ordered {
                            format!("{}.", *start as usize + at)
                        } else {
                            "-".to_owned()
                        };
                        rows.push(format!("{}{prefix} {body}", "  ".repeat(depth)));
                    }
                    rows.join("\n")
                }
                Block::Table(_) => self
                    .take(&block.plain_text())
                    .replace('\t', " | ")
                    .replace('\n', "\n\n"),
                _ => self.take(&block.plain_text()),
            };
            if !body.is_empty() {
                result.push(body);
            }
        }
        result.join(separator)
    }
}

fn selected_markdown(doc: &Document, selected: &str, offset: Option<u32>) -> Option<String> {
    let plain = doc.plain_text();
    let start = if let Some(offset) = offset {
        let mut units = 0;
        plain.char_indices().find_map(|(index, ch)| {
            let here = units == offset as usize;
            units += ch.len_utf16();
            here.then_some(index)
        })?
    } else {
        let index = plain.find(selected)?;
        if plain.rfind(selected)? != index {
            return None;
        }
        index
    };
    if !plain[start..].starts_with(selected) {
        return None;
    }
    let end = start + selected.len();
    let mut fragment = Fragment {
        start,
        end,
        cursor: 0,
    };
    // Document::plain_text inserts a separator only after nonempty output.
    // Nested blocks instead separate by position, including empty rules.
    let notes = doc.footnotes.iter().flat_map(|note| &note.children);
    let mut parts = Vec::new();
    for block in doc.blocks.iter().chain(notes) {
        if fragment.cursor != 0 {
            fragment.cursor += 2;
        }
        let part = fragment.blocks(std::slice::from_ref(block), "\n\n", 0);
        if !part.is_empty() {
            parts.push(part);
        }
    }
    let text = parts.join("\n\n");
    (fragment.cursor >= end && !text.is_empty()).then_some(text)
}

/// What a region shares with its actions.
struct Region {
    /// The selection the bar is shown for.
    selected: Signal<Option<SelectionActionsSelection>>,
    /// Tab went into the bar.
    entered: Signal<bool>,
    /// The selectable region.
    region: ElementRef,
    /// The actions' buttons and where each starts along the bar (they are
    /// made in no set order): Tab focuses the first, the arrows move along
    /// them.
    actions: RefCell<Vec<Action>>,
    sources: RefCell<Vec<Source>>,
    stop: Signal<Option<ElementRef>>,
    /// The action with the focus (or that last had it).
    current: Cell<usize>,
    /// Press hold across selection clear while pressing the bar or an action.
    hold: HoldState,
    /// The pending dismissal or (on touch screens) showing.
    timer: RefCell<Option<Spawned<()>>>,
}

impl Region {
    fn clear_timer(&self) {
        if let Some(t) = self.timer.borrow_mut().take() {
            t.cancel();
        }
    }

    fn dismiss(&self) {
        SHOWN.with(|shown| {
            if std::ptr::eq(shown.borrow().as_ptr(), self) {
                *shown.borrow_mut() = Weak::new();
            }
        });
        self.clear_timer();
        self.hold.reset();
        self.selected.set(None);
        self.current.set(0);
        self.stop.set(None);
        self.entered.set(false);
    }

    /// Holds the bar open across a pointer press that may clear the selection.
    fn retain(&self) {
        self.hold.retain();
        self.clear_timer();
    }

    /// Releases a held press; if the selection cleared meanwhile, schedules dismissal.
    fn release(self: &Rc<Self>) {
        if self.hold.release() {
            self.later(0, |r| r.dismiss());
        }
    }

    /// Shows the bar for `next`, closing another region's (one shows at a
    /// time, as agentui's).
    fn show(self: &Rc<Self>, next: SelectionActionsSelection) {
        let before = SHOWN.with(|shown| shown.replace(Rc::downgrade(self)));
        if let Some(before) = before.upgrade()
            && !Rc::ptr_eq(&before, self)
        {
            before.dismiss();
            SHOWN.with(|shown| *shown.borrow_mut() = Rc::downgrade(self));
        }
        self.selected.set(Some(next));
    }

    fn later(self: &Rc<Self>, ms: u64, f: impl FnOnce(&Rc<Region>) + 'static) {
        self.clear_timer();
        let me: Weak<Region> = Rc::downgrade(self);
        let t = set_timeout(Duration::from_millis(ms), move || {
            if let Some(me) = me.upgrade() {
                me.timer.borrow_mut().take();
                f(&me);
            }
        });
        *self.timer.borrow_mut() = Some(t);
    }

    // Reconcile without moving keyboard focus when the toolbar appears or
    // an action becomes unavailable. Continue forward, wrapping at the end.
    fn refresh_stop(&self, first_layout: bool) {
        let mut actions = self.actions.borrow_mut();
        actions.sort_by(|a, b| a.left.get().total_cmp(&b.left.get()));
        let stop = self.stop.get_untracked();
        // Registration order is arbitrary. As each button reports its first
        // position, prefer the leading enabled button until the bar is entered.
        let start = if first_layout && !self.entered.get_untracked() {
            0
        } else {
            actions
                .iter()
                .position(|a| Some(a.node) == stop)
                .unwrap_or(0)
        };
        let next = actions
            .iter()
            .cycle()
            .skip(start)
            .take(actions.len())
            .find(|a| !a.disabled.get_untracked())
            .map(|a| a.node);
        self.current.set(
            actions
                .iter()
                .filter(|a| !a.disabled.get_untracked())
                .position(|a| Some(a.node) == next)
                .unwrap_or(0),
        );
        drop(actions);
        if next != stop {
            self.stop.set(next);
        }
    }

    /// Focuses action `at` (around the ends): the bar's one stop.
    fn focus(&self, at: usize) {
        let mut actions: Vec<_> = self
            .actions
            .borrow()
            .iter()
            .filter(|action| !action.disabled.get_untracked())
            .map(|action| (action.node, action.left.get()))
            .collect();
        if actions.is_empty() {
            return;
        }
        actions.sort_by(|a, b| a.1.total_cmp(&b.1));
        let at = at % actions.len();
        self.current.set(at);
        let node = actions[at].0;
        self.stop.set(Some(node));
        set_timeout(Duration::ZERO, move || node.focus());
    }

    /// The bar's arrows, Home and End move along its actions (agentui's
    /// toolbar).
    fn arrow(&self, e: &KeyEvent) {
        let n = self
            .actions
            .borrow()
            .iter()
            .filter(|action| !action.disabled.get_untracked())
            .count();
        if n == 0 {
            return;
        }
        let at = self.current.get();
        match e.key.as_ref() {
            "ArrowRight" => self.focus(at + 1),
            "ArrowLeft" => self.focus(at + n - 1),
            "Home" => self.focus(0),
            "End" => self.focus(n - 1),
            _ => {}
        }
    }

    /// An action ran: the selection and the bar go.
    fn done(&self) {
        self.region.clear_selection();
        self.dismiss();
    }
}

/// The region an action is in.
#[derive(Clone)]
struct RegionContext(Rc<Region>);

/// The props of [`SelectionActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectionActionsProps {
    /// The selectable content.
    pub content: Prop<Option<Slot>>,
    /// The actions (SelectionQuote, SelectionAction), made each time the
    /// bar shows.
    #[prop(lazy)]
    pub children: Prop<Children>,
    /// Longer selections get no actions, only `labels.tooLong`.
    pub max_length: Prop<Option<f64>>,
    /// Not selectable, no bar.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<SelectionActionsLabels>,
}

/// The methods of a [`SelectionActions`]'s ref: the region's selection
/// commands.
pub struct SelectionActionsMethods {
    region: ElementRef,
}

#[methods]
impl SelectionActionsMethods {
    /// Selects all of the region's text.
    pub fn select_all(&self) {
        self.region.select_all();
    }

    /// Clears the region's selection.
    pub fn clear_selection(&self) {
        self.region.clear_selection();
    }

    /// Scrolls the region into view.
    pub fn reveal(&self) {
        self.region.reveal(RevealOptions::default());
    }
}

/// agentui's `SelectionActions`: a selectable region; selected text gets a
/// bar of actions over it (under it on touch screens), not modal: Escape
/// or a press outside closes it and keeps the selection, Tab goes into it.
#[component(methods = SelectionActionsMethods)]
pub fn SelectionActions(props: SelectionActionsProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let region = element_ref();
    let state = Rc::new(Region {
        selected: signal(None),
        entered: signal(false),
        region,
        actions: RefCell::new(Vec::new()),
        sources: RefCell::new(Vec::new()),
        stop: signal(None),
        current: Cell::new(0),
        hold: HoldState::default(),
        timer: RefCell::new(None),
    });
    cx.methods(SelectionActionsMethods { region });
    provide_context(RegionContext(state.clone()));
    {
        let state = state.clone();
        cleanup(move || state.clear_timer());
    }
    let selected = state.selected;
    let entered = state.entered;
    let too_long = move || {
        selected.with(|s| {
            s.as_ref().is_some_and(|s| {
                props
                    .max_length
                    .get()
                    .is_some_and(|max| s.text.encode_utf16().count() as f64 > max)
            })
        })
    };
    // Tab goes into the bar, from wherever the focus is.
    let owner = Owner::current();
    {
        let state = state.clone();
        effect(move || {
            if selected.with(Option::is_none) || entered.get() || props.disabled.get() || too_long()
            {
                return;
            }
            let state = state.clone();
            on_key_with(
                "tab",
                KeyOptions {
                    when: When::Always,
                    over_focused: OverFocused::Always,
                    ..Default::default()
                },
                move |_| {
                    // Once the key is handled: entering drops this binding.
                    let state = state.clone();
                    owner.run(|| {
                        set_timeout(Duration::ZERO, move || {
                            state.entered.set(true);
                            state.focus(0);
                        })
                    });
                },
            );
        });
    }
    let touch = matches!(idiom(), Idiom::Phone | Idiom::Pad);
    // The selection's box, updated reactively as the selection moves.
    let bounds = signal::<Option<Bounds<Points>>>(None);
    let on_select = {
        let state = state.clone();
        move |e: &TextSelectionEvent| {
            state.clear_timer();
            if props.disabled.get_untracked() {
                state.dismiss();
                return;
            }
            if e.text.trim().is_empty() {
                // A press on the bar may clear the selection first: while held
                // (`retain`), keep the bar open until `release`; otherwise wait
                // briefly in case the press completes.
                if state.hold.on_clear() {
                    state.later(100, |r| r.dismiss());
                }
                return;
            }
            state.hold.on_select();
            let page = e.page_bounds;
            let mut document = Document::default();
            for read in state.sources.borrow().iter() {
                let source = read();
                document.blocks.extend(source.blocks);
                for note in source.footnotes {
                    document.blocks.extend(note.children);
                }
            }
            let next = SelectionActionsSelection {
                text: selected_markdown(&document, &e.text, e.start)
                    .unwrap_or_else(|| e.text.clone())
                    .into(),
                start: e.start.map(f64::from),
                bounds: selection_bounds(page),
            };
            if touch {
                state.later(300, move |s| {
                    bounds.set(page);
                    s.show(next);
                });
            } else {
                bounds.set(page);
                state.show(next);
            }
        }
    };
    let build_overlay = {
        let state = state.clone();
        move |o: nsh_core::element::Overlay| {
            let dismiss = {
                let state = state.clone();
                move || state.dismiss()
            };
            let dismiss2 = dismiss.clone();
            let keys = state.clone();
            let down = state.clone();
            let up = state.clone();
            o.whitespace_normal()
                .placement(if touch {
                    Placement::Bottom
                } else {
                    Placement::Top
                })
                .offset(px(4.0))
                .margin(px(8.0))
                .on_cancel(dismiss)
                .on_press_outside(move |_: &Point<Points>| dismiss2())
                .p_1()
                .style_with(|s| {
                    s.rounded(px(number::radius_lg()))
                        .bg(color::popover())
                        .text_color(color::popover_foreground())
                        .shadow(crate::theme::shadow::FLOAT.layers())
                })
                .child(
                    view()
                        .role(AccessibilityRole::Toolbar)
                        .optional_label(move || Some(props.labels.get().toolbar))
                        .accessibility_orientation(Some(nsh_core::geometry::Axis::Horizontal))
                        .on_key_down(move |e: &KeyEvent| keys.arrow(e))
                        .on_press_down(move |_: &PressEvent| down.retain())
                        .on_press_up(move |_: &PressEvent| up.release())
                        .flex_row()
                        .items_center()
                        .gap_0p5()
                        .child(
                            when(too_long, move || {
                                plain_text(
                                    move || props.labels.get().too_long,
                                    TextSize::Xs,
                                    TextTone::Muted,
                                    TextWeight::Normal,
                                    false,
                                )
                                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                                .px_2()
                            })
                            .otherwise(move || props.children.get()),
                        ),
                )
        }
    };
    view()
        .element_ref(&region)
        .selectable(move || !props.disabled.get())
        .on_text_selection_change(on_select)
        .child(props.content.place(|e| e))
        .child(when(
            move || selected.with(Option::is_some) && !props.disabled.get(),
            move || {
                let with_bounds = build_overlay.clone();
                let with_region = build_overlay.clone();
                when(
                    move || bounds.with(Option::is_some),
                    move || {
                        with_bounds(
                            overlay().anchor_bounds(move || bounds.get().unwrap_or_default()),
                        )
                    },
                )
                .otherwise(move || with_region(overlay().anchor(&region)))
            },
        ))
}

/// The props of [`SelectionAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectionActionProps {
    /// Its icon, before its words.
    pub icon: Prop<Option<IconName>>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its words.
    pub children: Prop<Children>,
}

/// The events of a [`SelectionAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectionActionEvent {
    /// It was pressed, with the selection it is for (`onAction`); the
    /// selection then clears.
    #[args(selection)]
    Action(SelectionActionsSelection),
}

/// agentui's `SelectionAction`: a button of the bar, handed the selection;
/// the selection then clears.
#[component]
pub fn SelectionAction(
    props: SelectionActionProps,
    cx: Scope<SelectionActionEvent>,
) -> impl IntoElement {
    let region = use_context::<RegionContext>().map(|c| c.0);
    let me = element_ref();
    let x = Rc::new(Cell::new(f32::INFINITY));
    if let Some(r) = &region {
        r.actions.borrow_mut().push(Action {
            node: me,
            left: x.clone(),
            disabled: props.disabled,
        });
        let watch = Rc::downgrade(r);
        effect(move || {
            let _ = props.disabled.get();
            if let Some(r) = watch.upgrade() {
                r.refresh_stop(false);
            }
        });
        let r = Rc::downgrade(r);
        cleanup(move || {
            if let Some(r) = r.upgrade() {
                r.actions.borrow_mut().retain(|a| a.node != me);
                if r.stop.try_get().flatten() == Some(me) {
                    r.refresh_stop(false);
                }
            }
        });
    }
    let stop = region.as_ref().map(|region| region.stop);
    let layout = region.clone();
    let press = region.clone();
    let down = region.clone();
    let up = region;
    crate::ink::provide_fixed(crate::ui::icon::IconTone::Default);
    // agentui's `<Button variant="ghost" size="sm" />` on the toolbar's
    // button (its ref is the one Tab focuses).
    nsh_base::button()
        .element_ref(&me)
        .focusable(move || {
            !props.disabled.get() && stop.is_none_or(|active| active.get() == Some(me))
        })
        .on_layout(move |b: &Bounds<Points>| {
            let previous = x.replace(b.origin.x.0);
            if let Some(r) = &layout {
                r.refresh_stop(previous.is_infinite());
            }
        })
        .on_press_down(move || {
            if let Some(r) = &down {
                r.retain();
            }
        })
        .on_press_up(move || {
            if let Some(r) = &up {
                r.release();
            }
        })
        .disabled(props.disabled)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h_7()
        .gap_1()
        .px_2()
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .style_with(|s| {
            s.rounded(px(number::radius_md()))
                .text_color(color::foreground())
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
        })
        .hover(|s| {
            s.style_with(|s| {
                s.bg(color::muted())
                    .dark(|s| s.bg(color::muted().opacity(0.5)))
            })
        })
        .focus_visible(|s| {
            s.ring(px(3.0)).style_with(|s| {
                s.border_color(color::ring())
                    .ring_color(color::ring().opacity(0.5))
            })
        })
        .disabled_style(|s| s.opacity(0.5))
        .on_press(move || {
            if let Some(r) = &press
                && let Some(selection) = r.selected.get_untracked()
            {
                cx.emit(SelectionActionEvent::Action(selection));
                // After the event has reached its handler: done disposes the bar.
                r.later(0, |r| r.done());
            }
        })
        .child(when(
            move || props.icon.with(Option::is_some),
            move || glyph(move || props.icon.get().unwrap_or_default(), None).size_4(),
        ))
        .children_each(props.children, |child, _| -> AnyElement {
            if child.is_text() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`SelectionQuote`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectionQuoteProps {
    /// Its words.
    #[prop(default)]
    pub labels: Prop<SelectionQuoteLabels>,
}

/// The events of a [`SelectionQuote`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectionQuoteEvent {
    /// It was pressed, with the selection (`onQuote`).
    #[args(selection)]
    Quote(SelectionActionsSelection),
}

/// agentui's `SelectionQuote`: the standard action, Quote, e.g. into the
/// composer as a quote chip.
#[component]
pub fn SelectionQuote(
    props: SelectionQuoteProps,
    cx: Scope<SelectionQuoteEvent>,
) -> impl IntoElement {
    selection_action()
        .icon(Some(IconName::QuoteDown))
        .on_action(move |s: &SelectionActionsSelection| {
            cx.emit(SelectionQuoteEvent::Quote(s.clone()));
        })
        .child(text(move || props.labels.get().quote))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rich_selection_uses_utf16_offsets_and_preserves_partial_formatting() {
        let doc = nsh_base::text_view::Parser::new()
            .markdown("🌱 **Seed** and [guide](https://example.com)");
        assert_eq!(
            selected_markdown(&doc, "eed and guide", Some(4)).as_deref(),
            Some("**eed** and [guide](https://example.com)")
        );
        assert_eq!(selected_markdown(&doc, "Seed", Some(0)), None);
    }

    #[test]
    fn retain_holds_bar_across_cleared_selection_until_release() {
        let hold = HoldState::default();
        // Clearing while not held schedules dismissal immediately.
        assert!(hold.on_clear());
        hold.reset();

        // Clearing while held suppresses dismissal until release.
        hold.retain();
        assert!(!hold.on_clear());
        assert!(hold.release());

        // A new non-empty selection while held cancels pending dismissal on release.
        hold.retain();
        assert!(!hold.on_clear());
        hold.on_select();
        assert!(!hold.release());
    }

    #[test]
    fn selection_bounds_converts_page_bounds() {
        assert_eq!(selection_bounds(None), None);
        let b = Bounds::new(
            Point::new(px(12.0), px(24.0)),
            Size::new(px(80.0), px(20.0)),
        );
        assert_eq!(
            selection_bounds(Some(b)),
            Some(SelectionBounds {
                x: 12.0,
                y: 24.0,
                width: 80.0,
                height: 20.0,
            })
        );
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn selection_skips_empty_leading_rules_and_keeps_wrapped_formatting() {
        let doc = nsh_base::text_view::Parser::new().markdown("---\n\n~~**Notes**~~");
        assert_eq!(
            selected_markdown(&doc, "Notes", Some(0)).as_deref(),
            Some("**Notes**")
        );
    }

    #[test]
    fn selection_can_start_inside_a_footnote() {
        let doc = nsh_base::text_view::Parser::new().markdown("Read[^1]\n\n[^1]: **Details**");
        assert_eq!(
            selected_markdown(&doc, "Details", None).as_deref(),
            Some("**Details**")
        );
    }

    #[component]
    fn ActionStops() -> impl IntoElement {
        let disabled = signal(false);
        view()
            .flex_row()
            .child(
                selection_action()
                    .test_id("unavailable")
                    .disabled(true)
                    .child("Unavailable"),
            )
            .child(
                selection_action()
                    .test_id("first")
                    .disabled(move || disabled.get())
                    .child("First"),
            )
            .child(selection_action().test_id("next").child("Next"))
            .child(
                nsh_base::button()
                    .test_id("disable")
                    .on_press(move || disabled.set(true))
                    .child("Disable"),
            )
    }

    #[component]
    fn StopRegion() -> impl IntoElement {
        let visible = signal(false);
        view()
            .child(
                nsh_base::button()
                    .on_press(move || visible.set(true))
                    .child("Reveal"),
            )
            .child(when(
                move || visible.get(),
                || selection_actions().content(action_stops()),
            ))
    }

    #[test]
    fn first_enabled_stop_advances_when_disabled() {
        use std::collections::HashMap;
        use std::sync::{Arc, Mutex};

        let root = nsh_engine::Root::of::<StopRegion>().tokens(crate::theme::snapshot_tokens());
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(root)).unwrap();
        app.wait_for("Reveal").unwrap();
        let stops = Arc::new(Mutex::new(HashMap::new()));
        let mounted = stops.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let nsh_core::MountItem::ViewProps { id, props } = item {
                    mounted.lock().unwrap().insert(*id, props.focusable);
                }
            }
        });
        let check = |app: &nsh_testing::Headless, active: &str| {
            let stops = stops.lock().unwrap();
            for selector in ["id:unavailable", "id:first", "id:next"] {
                let id = app.screen().id(selector).unwrap();
                assert_eq!(stops[&id], Some(selector == active), "{selector}");
            }
        };
        app.press("Reveal").unwrap();
        app.wait_for("id:next").unwrap();
        app.settle();
        check(&app, "id:first");
        app.press("id:disable").unwrap();
        app.settle();
        check(&app, "id:next");
    }
}

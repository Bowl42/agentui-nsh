//! agentui's Pagination on nsh-core primitives, written as nsh-base's
//! pagination is (`nsh_base::pagination_items`, its places and its keyboard)
//! but drawing agentui's items: Previous and Next with their arrow and word,
//! a page its number, an ellipsis its icon. nsh-base's pagination takes the
//! look of its items through `itemClass` alone and draws the rest through a
//! `renderItem` that renders an item again whenever its state changes (the
//! current page, Previous's target), which cost 1,000 paginations three
//! times nsh-base's update. Here the row is made once, a place for each item
//! it can hold (`visiblePages` + 2), each with a page view and an ellipsis
//! view whose content is made once; a page change sets what the places show
//! (their numbers, their states, which of the two shows) and makes no view
//! (tools/tsx2rs/rules.md, "Native widgets").
//!
//! The generated Pagination calls this module; apps do not need to.

use std::rc::Rc;

use nsh_base::PaginationItem;
use nsh_core::{AccessibilityCurrent, prelude::*};

/// The fewest pages a pagination shows (nsh-base's).
const MIN_VISIBLE: u32 = 5;

/// What the generated Pagination gives the pager: its props and its look.
pub struct Pager {
    /// The current page, from 1.
    pub page: Prop<u32>,
    /// How many pages there are.
    pub total_pages: Prop<u32>,
    /// The most pages shown at once.
    pub visible_pages: Prop<u32>,
    /// Only Previous, the children and Next.
    pub compact: Prop<bool>,
    /// No item takes a press.
    pub disabled: Prop<bool>,
    /// Each item's class string (`selected:` the current page, `disabled:`).
    pub item_class: &'static str,
    /// Previous's name for screen readers.
    pub previous_label: &'static str,
    /// Next's name for screen readers.
    pub next_label: &'static str,
    /// Previous's content, made once.
    pub previous: Box<dyn Fn() -> AnyElement>,
    /// Next's content, made once.
    pub next: Box<dyn Fn() -> AnyElement>,
    /// An ellipsis's content, made while a place shows one.
    pub ellipsis: Rc<dyn Fn() -> AnyElement>,
    /// A page was picked.
    pub change: Rc<dyn Fn(u32)>,
}

/// Which item has the keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Previous,
    Place(usize),
    Next,
}

/// What every item reads.
#[derive(Clone, Copy)]
struct State {
    disabled: Prop<bool>,
    compact: Prop<bool>,
    total: Memo<u32>,
    current: Memo<u32>,
    items: Memo<Vec<PaginationItem>>,
    focused: Stored<Option<Focus>>,
    /// A press from the keyboard asked for this page (from the page it
    /// was pressed on): the focus follows it to the place that shows it.
    follow: Signal<Option<(u32, u32)>>,
    change: Stored<Rc<dyn Fn(u32)>>,
}

impl State {
    /// Reports `page` when it is another page there is and nothing is
    /// disabled; the keyboard focus on `from` follows it.
    fn request(self, page: u32, from: Focus) {
        let (current, total) = (self.current.get_untracked(), self.total.get_untracked());
        if self.disabled.get_untracked() || page == current || !(1..=total).contains(&page) {
            return;
        }
        if self.focused.get() == Some(from) {
            let follows = match from {
                Focus::Place(_) => true,
                Focus::Previous | Focus::Next => page == 1 || page == total,
            };
            if follows {
                self.follow.set(Some((current, page)));
            }
        }
        let change = self.change.with(|c| c.clone());
        change(page);
    }

    fn focus(self, item: Focus, focused: bool) {
        match (focused, self.focused.get()) {
            (true, _) => {
                self.focused.replace(Some(item));
            }
            (false, Some(held)) if held == item => {
                self.focused.replace(None);
            }
            _ => {}
        }
    }
}

/// Previous or Next: its content made once, disabled at its end.
fn step(
    state: State,
    previous: bool,
    class: &'static str,
    label: &'static str,
    content: AnyElement,
) -> AnyElement {
    let item = if previous {
        Focus::Previous
    } else {
        Focus::Next
    };
    let (current, total) = (state.current, state.total);
    let at_end = computed(move || {
        if previous {
            current.get() <= 1
        } else {
            current.get() >= total.get()
        }
    });
    let disabled = computed(move || state.disabled.get() || at_end.get());
    view()
        .role(AccessibilityRole::Link)
        .optional_label(Some(SharedString::from(label)))
        .disabled(move || disabled.get())
        .app_class(Some(SharedString::from(class)))
        .on_focus(move || state.focus(item, true))
        .on_blur(move || state.focus(item, false))
        .on_press(move || {
            if disabled.get_untracked() {
                return;
            }
            let c = current.get_untracked();
            state.request(if previous { c - 1 } else { c + 1 }, item);
        })
        .child(content)
        .into_element()
}

/// Place `at`: a page view and (past the first place, always page 1) an
/// ellipsis view, which show the item the place holds, if any.
fn place(
    state: State,
    at: usize,
    class: &'static str,
    ellipsis: &Rc<dyn Fn() -> AnyElement>,
) -> Vec<AnyElement> {
    let item = computed(move || state.items.with(|items| items.get(at).cloned()));
    let number = computed(move || match item.get() {
        Some(PaginationItem::Page(page)) => Some(page),
        _ => None,
    });
    let current = computed(move || number.get() == Some(state.current.get()));
    let page_shown = computed(move || number.get().is_some() && !state.compact.get());
    let me = element_ref();
    effect(move || {
        let Some((_, to)) = state.follow.get() else {
            return;
        };
        if !page_shown.get() || number.get() != Some(to) || state.current.get() != to {
            return;
        }
        untracked(|| {
            state.follow.set(None);
            if state.focused.get().is_some() && state.focused.get() != Some(Focus::Place(at)) {
                me.focus();
            }
        });
    });
    let page = view()
        .role(AccessibilityRole::Link)
        .disabled(state.disabled)
        .accessibility_state(move || {
            let current = current.get();
            AccessibilityState {
                selected: current,
                current: current.then_some(AccessibilityCurrent::Page),
                ..AccessibilityState::default()
            }
        })
        .app_class(Some(SharedString::from(class)))
        .style_when(move || !page_shown.get(), |s| s.hidden())
        .element_ref(&me)
        .on_focus(move || state.focus(Focus::Place(at), true))
        .on_blur(move || state.focus(Focus::Place(at), false))
        .on_press(move || {
            if let Some(page) = number.get_untracked() {
                state.request(page, Focus::Place(at));
            }
        })
        .child(text(move || {
            number.get().map(|n| n.to_string()).unwrap_or_default()
        }))
        .into_element();
    if at == 0 {
        return vec![page];
    }
    let ellipsis_shown = computed(move || {
        matches!(item.get(), Some(PaginationItem::Ellipsis(_))) && !state.compact.get()
    });
    let more = view()
        .optional_label(Some(SharedString::from("More pages")))
        .style_when(move || !ellipsis_shown.get(), |s| s.hidden())
        // Made while the place shows an ellipsis: at most two of the places do.
        .child(when(move || ellipsis_shown.get(), {
            let ellipsis = ellipsis.clone();
            move || ellipsis()
        }))
        .into_element();
    vec![page, more]
}

/// The pages of a set as agentui draws them: a navigation of Previous, the
/// pages around the current one (the first and the last always, ellipses
/// for the runs left out), the children and Next.
pub fn pagination(p: Pager, children: Prop<Children>) -> View {
    let total = computed(move || p.total_pages.get().max(1));
    let current = computed(move || p.page.get().clamp(1, total.get()));
    let visible = p.visible_pages;
    let items =
        computed(move || nsh_base::pagination_items(current.get(), total.get(), visible.get()));
    let state = State {
        disabled: p.disabled,
        compact: p.compact,
        total,
        current,
        items,
        focused: stored(None),
        follow: signal(None),
        change: stored(p.change.clone()),
    };
    // A press answered with another page than the one asked for leaves the focus where it is.
    effect(move || {
        let current = current.get();
        untracked(|| {
            if let Some((from, to)) = state.follow.get()
                && current != from
                && current != to
            {
                state.follow.set(None);
            }
        });
    });
    let class = p.item_class;
    let ellipsis = p.ellipsis.clone();
    // Made again only when the number of places changes.
    let count = computed(move || visible.get().max(MIN_VISIBLE) as usize + 2);
    let pages = dynamic(move || {
        (0..count.get())
            .flat_map(|at| place(state, at, class, &ellipsis))
            .collect::<Vec<_>>()
    });
    view()
        .role(AccessibilityRole::Navigation)
        .flex_row()
        .child(step(state, true, class, p.previous_label, (p.previous)()))
        .child(pages)
        .child(children)
        .child(step(state, false, class, p.next_label, (p.next)()))
}

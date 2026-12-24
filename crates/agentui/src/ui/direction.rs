//! DirectionProvider and `use_direction`: agentui's `src/components/ui/direction.tsx`,
//! applying native layout direction inheritance and a reactive reading-direction context.

use nsh_core::element::{ComponentBuilder, watch_order};
use nsh_core::geometry::Axis;
use nsh_core::keymap::{OverFocused, When};
use nsh_core::prelude::*;
use std::rc::Rc;

/// Supported reading directions (`"ltr"` or `"rtl"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum Direction {
    /// Left-to-right reading order.
    #[default]
    Ltr,
    /// Right-to-left reading order.
    Rtl,
}

#[derive(Clone, Copy)]
struct DirectionContext(Prop<Direction>);

#[derive(Clone, Copy)]
pub(crate) struct DirectionFocus(pub(crate) Signal<bool>);

/// Reads the nearest [`DirectionProvider`] reactively, defaulting to [`Direction::Ltr`].
pub fn use_direction() -> Direction {
    use_context::<DirectionContext>().map_or(Direction::Ltr, |ctx| ctx.0.get())
}

pub(crate) fn focused_key(key: &str, repeat: bool, run: impl Fn() + 'static) {
    on_key_with(
        key,
        KeyOptions {
            when: When::NotEditing,
            for_focus: true,
            over_focused: OverFocused::Always,
            repeat,
            ..Default::default()
        },
        move |_| run(),
    );
}

#[derive(Clone)]
struct Tab {
    node: ElementRef,
    disabled: Prop<bool>,
    checked: Memo<bool>,
    select: Rc<dyn Fn()>,
}

#[derive(Clone)]
struct TabList {
    items: Signal<Vec<Tab>>,
    focused: Signal<Option<ElementRef>>,
    order: nsh_core::element::OrderWatch,
}

pub(crate) fn tab_list(vertical: bool) -> Axis {
    let axis = if vertical {
        Axis::Vertical
    } else {
        Axis::Horizontal
    };
    let Some(direction) = use_context::<DirectionContext>() else {
        return axis;
    };
    let items = signal_with(Vec::<Tab>::new(), SignalEquals::Never);
    let focused = signal(None::<ElementRef>);
    let order = watch_order(
        move || items.with(|tabs| tabs.iter().map(|tab| tab.node).collect()),
        move |order| {
            items.update(|tabs| *tabs = order.iter().map(|&index| tabs[index].clone()).collect())
        },
    );
    provide_context(TabList {
        items,
        focused,
        order,
    });
    effect(move || {
        let Some(current) = focused.get() else { return };
        let rtl = direction.0.get() == Direction::Rtl;
        let arrows = if vertical {
            ["up", "down"]
        } else {
            ["left", "right"]
        };
        for key in arrows.into_iter().chain(["home", "end"]) {
            focused_key(key, true, move || {
                let enabled: Vec<_> = items
                    .get_untracked()
                    .into_iter()
                    .filter(|tab| !tab.disabled.get_untracked())
                    .collect();
                let Some(index) = enabled.iter().position(|tab| tab.node == current) else {
                    return;
                };
                let count = enabled.len();
                let next = match key {
                    "home" => 0,
                    "end" => count - 1,
                    "down" => index + 1,
                    "up" => index + count - 1,
                    _ if (key == "left") == rtl => index + 1,
                    _ => index + count - 1,
                };
                let target = &enabled[next % count];
                focused.set(Some(target.node));
                target.node.focus();
                (target.select)();
            });
        }
    });
    axis
}

pub(crate) fn tab<Builder: ComponentBuilder>(
    builder: Builder,
    checked: Memo<bool>,
    disabled: Prop<bool>,
    select: impl Fn() + 'static,
) -> Builder {
    let Some(TabList {
        items,
        focused,
        order,
    }) = use_context::<TabList>()
    else {
        return builder;
    };
    let node = element_ref();
    items.update(|tabs| {
        tabs.push(Tab {
            node,
            disabled,
            checked,
            select: Rc::new(select),
        })
    });
    order.invalidate();
    cleanup(move || {
        if let Some(mut tabs) = items.try_get() {
            tabs.retain(|tab| tab.node != node);
            items.set(tabs);
        }
    });
    node.on_focus_in(move || focused.set(Some(node)));
    node.on_focus_out(move || {
        if focused.get_untracked() == Some(node) {
            focused.set(None);
        }
    });
    builder.element_ref(&node).focusable(move || {
        focused.get().or_else(|| {
            items.with(|tabs| {
                let mut enabled = tabs.iter().filter(|tab| !tab.disabled.get());
                enabled
                    .clone()
                    .find(|tab| tab.checked.get())
                    .or_else(|| enabled.next())
                    .map(|tab| tab.node)
            })
        }) == Some(node)
    })
}

/// The props of [`DirectionProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DirectionProviderProps {
    /// Reading direction for the subtree (default `"ltr"`).
    #[prop(default)]
    pub direction: Prop<Direction>,
    /// Subtree content.
    pub children: Prop<Children>,
}

/// Applies native layout direction and provides [`use_direction`] to its subtree.
#[component]
pub fn DirectionProvider(props: DirectionProviderProps) -> impl IntoElement {
    provide_context(DirectionContext(props.direction));
    let scope = element_ref();
    if use_context::<DirectionFocus>().is_none() {
        let within = signal(false);
        scope.on_focus_in(move || within.set(true));
        scope.on_focus_out(move || within.set(false));
        provide_context(DirectionFocus(within));
    }
    view()
        .element_ref(&scope)
        .direction(move || match props.direction.get() {
            Direction::Ltr => LayoutDirection::Ltr,
            Direction::Rtl => LayoutDirection::Rtl,
        })
        .child(props.children)
}

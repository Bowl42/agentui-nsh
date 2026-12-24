//! VirtualList: agentui's `src/components/virtual-list.tsx`, written by hand
//! (tools/tsx2rs rules.md, section 8: an override of the whole declaration,
//! checked against its source by `cli.ts overrides`). agentui's is
//! TanStack's virtualizer over a scrolling div, measuring each item's
//! height; here it is nsh's own virtualized list (recycled cells, measured
//! rows, keys that keep a row's cell and size when rows come before it),
//! which a native list does on the engine thread. A row is the app's
//! renderer's content for the item's key: JS's function or a Rust closure
//! (nsh's `Renderer`), made again only for a key it has not shown with that
//! index. `actionsRef` is the component's methods: agentui's `scrollToKey`
//! and `scrollToOffset`, and `scrollToIndex`.
// tsx2rs-override: src/components/virtual-list.tsx#VirtualList
// source-sha256: cea955e2469d44fcb4c47b10db4495f2ed63d62d435edd75ad81fa63f03d67a8
// source-rev: 00d0a93

use nsh_core::prelude::*;

/// What a [`VirtualList`] asks its renderer for: an item's key and place.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct VirtualListRow {
    /// The item's key (agentui's `getKey`).
    pub key: SharedString,
    /// Its index among the items.
    pub index: f64,
}

/// The props of [`VirtualList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VirtualListProps {
    /// The items' keys, in order (agentui's `items` and `getKey`): rows,
    /// their measured heights and scrolling follow them.
    #[prop(default = vec![])]
    pub keys: Prop<Vec<SharedString>>,
    /// Renders the item of a row (agentui's `renderItem`).
    pub render_item: Prop<Option<Renderer<VirtualListRow>>>,
    /// An item's height before it has been measured, in points (agentui's
    /// `estimateSize`, default 40).
    #[prop(default = 40.0)]
    pub estimate_size: Prop<f64>,
    /// What screen readers call the list.
    pub label: Prop<Option<SharedString>>,
}

/// Where `scroll_to_key` puts the item (agentui's `align`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum VirtualListAlign {
    /// At the list's start.
    Start,
    /// In its middle.
    Center,
    /// At its end.
    End,
    /// agentui's default (TanStack's `auto`: the least scroll that shows
    /// it). nsh's list places a row at a fraction of the view only
    /// (nsh-core-0.8.1 src/core/list.rs:1890-1893, `offset_for_index`), so
    /// here it is the start.
    #[default]
    Auto,
}

/// The events of a [`VirtualList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VirtualListEvent {
    /// Scrolled near its end (`onEndReached`).
    EndReached,
}

/// The methods of a [`VirtualList`]'s ref (agentui's `actionsRef`).
pub struct VirtualListMethods {
    list: ElementRef,
    count: Memo<usize>,
    keys: Prop<Vec<SharedString>>,
}

#[methods]
impl VirtualListMethods {
    /// Scrolls the item at `index` to the list's start, mounted or not.
    pub fn scroll_to_index(&self, index: u32) {
        if (index as usize) < self.count.get_untracked() {
            self.list
                .scroll_to_index(index, Percentage(0.0), px(0.0), false);
        }
    }

    /// Scrolls to the item with `key`, mounted or not, placed by `align`;
    /// false if no item has it (agentui's `scrollToKey`).
    pub fn scroll_to_key(&self, key: SharedString, align: Option<VirtualListAlign>) -> bool {
        let Some(index) = self
            .keys
            .with_untracked(|k| k.iter().position(|k| *k == key))
        else {
            return false;
        };
        let at = match align.unwrap_or_default() {
            VirtualListAlign::Start | VirtualListAlign::Auto => 0.0,
            VirtualListAlign::Center => 0.5,
            VirtualListAlign::End => 1.0,
        };
        self.list
            .scroll_to_index(index as u32, Percentage(at), px(0.0), false);
        true
    }

    /// Scrolls to `offset` points from the start.
    pub fn scroll_to_offset(&self, offset: f64) {
        self.list.scroll_to_offset(px(offset as f32), false);
    }
}

/// agentui's `VirtualList`: a long list of which only the items near the
/// view exist.
#[component(methods = VirtualListMethods)]
pub fn VirtualList(props: VirtualListProps, cx: Scope<VirtualListEvent>) -> impl IntoElement {
    let list = element_ref();
    provide_context(crate::ui::code_chunks::ParentList(Some(list)));
    let count = computed(move || props.keys.with(Vec::len));
    cx.methods(VirtualListMethods {
        list,
        count,
        keys: props.keys,
    });
    // nsh's list (this module's `virtual_list` is the component's constructor).
    crate::scroll::virtual_list(count, move |at: Position| {
        // A recycled cell shows another item: its content is the renderer's for that key.
        dynamic(move || {
            let index = at.index();
            let key = props
                .keys
                .with(|k| k.get(index).cloned())
                .unwrap_or_default();
            props.render_item.get().map(|r| {
                r.render(
                    key.clone(),
                    VirtualListRow {
                        key,
                        index: index as f64,
                    },
                )
            })
        })
    })
    .keys(move || props.keys.get())
    .estimated_item_size(move || px(props.estimate_size.get() as f32))
    .on_load_more(move || cx.emit(VirtualListEvent::EndReached))
    .element_ref(&list)
    .role(AccessibilityRole::List)
    .optional_label(move || props.label.get())
    .flex_1()
    .min_h_0()
}

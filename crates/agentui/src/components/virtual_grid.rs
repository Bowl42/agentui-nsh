//! VirtualGrid: agentui's `src/components/virtual-grid.tsx`, written by hand
//!: items in as many
//! columns as fit (down to one that divides 12), only those near the view
//! made, in a grid of rows or masonry, wide items on rows of their own.
//! agentui's layout is kept as it is: each item placed at a rect worked out
//! from the heights measured so far (a key's height kept across changes),
//! in a scroll view as tall as all of them. agentui's `ResizeObserver` is
//! each cell's layout; its DOM focus and `querySelector` are the cells'
//! element refs by key; its onKeyDown is the caller's KeyDown event, heard
//! before the arrows move the focus (keymap bindings while a cell has the
//! focus, the raw key from a control in a cell).
// tsx2rs-override: src/components/virtual-grid.tsx#VirtualGrid
// source-sha256: adf5fae95209e0afe7c69c8f430a5ddbdb94dcf1f60cf9c3adeca6419ac366d4
// source-rev: 00d0a93

use std::collections::HashMap;

use crate::scroll::scroll;
use nsh_core::prelude::*;

/// agentui's `layout`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum VirtualGridLayout {
    /// Rows, each as tall as its tallest item.
    #[default]
    Grid,
    /// Each item in the shortest column, as tall as it is.
    Masonry,
}

/// agentui's `align` of `scrollToKey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum VirtualGridAlign {
    /// At the view's start.
    Start,
    /// In its middle.
    Center,
    /// At its end.
    End,
    /// Only as far as brings it into view.
    #[default]
    Auto,
}

/// An item's height before it is measured, at a width: `per_width × width +
/// plus` (agentui's `estimateHeight(item, width)`; an image's aspect ratio
/// and its caption). By default, square.
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct VirtualGridEstimate {
    /// Points of height per point of width.
    pub per_width: f64,
    /// Points added.
    pub plus: f64,
}

/// What a [`VirtualGrid`] asks its renderer for: an item's key and place.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct VirtualGridCell {
    /// The item's key (agentui's `getKey`).
    pub key: SharedString,
    /// Its index among the items.
    pub index: f64,
}

/// The props of [`VirtualGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VirtualGridProps {
    /// The items' keys, in order (agentui's `items` and `getKey`): measured
    /// heights, scrolling and focus follow them.
    #[prop(default = vec![])]
    pub keys: Prop<Vec<SharedString>>,
    /// Renders an item (agentui's `renderItem`).
    pub render_item: Prop<Option<Renderer<VirtualGridCell>>>,
    /// agentui's `layout`.
    #[prop(default)]
    pub layout: Prop<VirtualGridLayout>,
    /// agentui's `minItemWidth` (160).
    #[prop(default = 160.0)]
    pub min_item_width: Prop<f64>,
    /// agentui's `gap` (8).
    #[prop(default = 8.0)]
    pub gap: Prop<f64>,
    /// agentui's `padding` (0).
    #[prop(default = 0.0)]
    pub padding: Prop<f64>,
    /// agentui's `estimateHeight`, by index (none: square).
    #[prop(default = vec![])]
    pub estimates: Prop<Vec<VirtualGridEstimate>>,
    /// agentui's `fullWidth`, by index: as wide as the grid, on a row of its
    /// own; the arrow keys pass it by.
    #[prop(default = vec![])]
    pub full_width: Prop<Vec<bool>>,
    /// agentui's `skip`, by index: the arrow keys pass it by.
    #[prop(default = vec![])]
    pub skip: Prop<Vec<bool>>,
    /// agentui's `overscan` (400 points).
    #[prop(default = 400.0)]
    pub overscan: Prop<f64>,
    /// agentui's `endThreshold` (20 items).
    #[prop(default = 20.0)]
    pub end_threshold: Prop<f64>,
    /// agentui's `endKey`: changed, it asks again near the end.
    pub end_key: Prop<Option<SharedString>>,
    /// agentui's `initialKey`: in view, in the middle, as it first lays out.
    pub initial_key: Prop<Option<SharedString>>,
    /// What screen readers call it.
    pub label: Prop<Option<SharedString>>,
    /// What it is to screen readers (agentui's `role` on its scrolling
    /// element: a listbox of files, say); none, a scroll view.
    pub role: Prop<Option<AccessibilityRole>>,
    /// Its test id; a cell's is `grid-cell:<key>` (the TSX library's,
    /// port-only).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// Context provided to each [`VirtualGrid`] cell's content so interactive
/// descendants (such as [`crate::components::FilesViewer`] grid tiles) can
/// move focus to their owning cell when pressed on native platforms where a
/// child press handler stops mouseDown from reaching the parent cell.
#[derive(Clone, Copy)]
pub(crate) struct GridCellFocus(pub ElementRef);

/// The events of a [`VirtualGrid`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VirtualGridEvent {
    /// Near the end, once per length and `endKey` (`onEndReached`).
    EndReached,
    /// A cell took the focus (port-only, the TSX library's `onFocusKey`).
    #[args(key)]
    FocusKey(SharedString),
    /// The keys in view changed (port-only, the TSX library's
    /// `onViewableItemsChange`).
    #[args(keys)]
    ViewableItemsChange(Vec<SharedString>),
    /// It scrolled: how far down, in points (agentui's `onScroll` on its
    /// scroller; nsh's scroll event is no JS value, so its offset).
    #[args(top)]
    Scroll(f64),
    /// A key went down on a cell or in one (agentui's `onKeyDown`), heard
    /// before the grid moves the focus.
    #[args(event)]
    KeyDown(VirtualGridKey),
}

/// A key that went down in a [`VirtualGrid`]: what nsh's [`KeyEvent`] has
/// of the DOM's `KeyboardEvent`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct VirtualGridKey {
    /// The logical key, as the DOM spells it (`ArrowLeft`, `Home`, `a`).
    pub key: SharedString,
    /// The physical key, as the DOM's `code` spells it.
    pub code: SharedString,
    /// Alt (Option) is held.
    pub alt_key: bool,
    /// Control is held.
    pub ctrl_key: bool,
    /// Command (the Super key elsewhere) is held.
    pub meta_key: bool,
    /// Shift is held.
    pub shift_key: bool,
    /// A key held down repeating.
    pub repeat: bool,
    /// A capture rule decided the key before any native default (the DOM's
    /// `defaultPrevented`, [`KeyEvent::default_prevented`]).
    pub default_prevented: bool,
}

impl From<&KeyEvent> for VirtualGridKey {
    fn from(e: &KeyEvent) -> Self {
        Self {
            key: e.key.clone(),
            code: e.code.clone(),
            alt_key: e.modifiers.alt,
            ctrl_key: e.modifiers.ctrl,
            meta_key: e.modifiers.cmd,
            shift_key: e.modifiers.shift,
            repeat: e.repeat,
            default_prevented: e.default_prevented,
        }
    }
}

/// The keys the grid moves the focus with, as agentui's `onKeyDown` takes
/// them (no modifier held): their DOM names and their keystrokes.
const NAVIGATION: [(&str, &str); 6] = [
    ("ArrowLeft", "left"),
    ("ArrowRight", "right"),
    ("ArrowUp", "up"),
    ("ArrowDown", "down"),
    ("Home", "home"),
    ("End", "end"),
];

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// As many columns as fit, down to one that divides 12 (agentui's
/// `onTwelve`); more than 12, as many as fit.
pub fn on_twelve(fit: usize) -> usize {
    if fit > 12 {
        return fit;
    }
    [12, 6, 4, 3, 2, 1]
        .into_iter()
        .find(|&c| c <= fit)
        .unwrap_or(1)
}

/// The inputs of the layout.
struct Input<'a> {
    keys: &'a [SharedString],
    heights: &'a HashMap<SharedString, f64>,
    estimates: &'a [VirtualGridEstimate],
    full: &'a [bool],
    masonry: bool,
    width: f64,
    min_item_width: f64,
    gap: f64,
    padding: f64,
}

/// agentui's rects and total height (and the tallest item, for the search).
fn lay_out(i: &Input) -> (Vec<Rect>, f64, f64) {
    let (gap, padding) = (i.gap, i.padding);
    let available = (i.width - padding * 2.0).max(0.0);
    let fit = (((available + gap) / (i.min_item_width + gap)).floor() as usize).max(1);
    let columns = on_twelve(fit);
    let item_width = ((available - gap * (columns as f64 - 1.0)) / columns as f64).max(0.0);
    let estimate =
        |index: usize, width: f64| i.estimates.get(index).map(|e| e.per_width * width + e.plus);
    let size_of = |index: usize| {
        i.heights
            .get(&i.keys[index])
            .copied()
            .unwrap_or_else(|| estimate(index, item_width).unwrap_or(item_width))
    };
    let full = |index: usize| i.full.get(index).copied().unwrap_or(false);
    let mut rects = Vec::with_capacity(i.keys.len());
    let mut tallest: f64 = 0.0;
    if i.width <= 0.0 {
        return (rects, padding, 0.0);
    }
    let wide = |rects: &mut Vec<Rect>, index: usize, y: f64, tallest: &mut f64| {
        let height = i
            .heights
            .get(&i.keys[index])
            .copied()
            .or_else(|| estimate(index, available))
            .unwrap_or(32.0);
        rects.push(Rect {
            x: padding,
            y,
            width: available,
            height,
        });
        *tallest = tallest.max(height);
        y + height + gap
    };
    let n = i.keys.len();
    let total = if i.masonry {
        let mut bottoms = vec![padding; columns];
        for index in 0..n {
            if full(index) {
                let top = bottoms.iter().copied().fold(f64::MIN, f64::max);
                let next = wide(&mut rects, index, top, &mut tallest);
                bottoms.fill(next);
                continue;
            }
            let mut column = 0;
            for at in 1..columns {
                if bottoms[at] < bottoms[column] {
                    column = at;
                }
            }
            let height = size_of(index);
            rects.push(Rect {
                x: padding + column as f64 * (item_width + gap),
                y: bottoms[column],
                width: item_width,
                height,
            });
            bottoms[column] += height + gap;
            tallest = tallest.max(height);
        }
        let bottom = bottoms.iter().copied().fold(f64::MIN, f64::max);
        (if n > 0 { bottom - gap } else { padding }) + padding
    } else {
        let mut top = padding;
        let mut index = 0;
        while index < n {
            if full(index) {
                top = wide(&mut rects, index, top, &mut tallest);
                index += 1;
                continue;
            }
            let mut last = index;
            while last < n && last - index < columns && !full(last) {
                last += 1;
            }
            let height = (index..last).map(size_of).fold(0.0, f64::max);
            for at in index..last {
                rects.push(Rect {
                    x: padding + (at - index) as f64 * (item_width + gap),
                    y: top,
                    width: item_width,
                    height,
                });
            }
            top += height + gap;
            tallest = tallest.max(height);
            index = last;
        }
        (if n > 0 { top - gap } else { padding }) + padding
    };
    (rects, total, tallest)
}

/// The indices of the rects between `top` and `bottom` (agentui's search:
/// tops only grow).
fn shown(rects: &[Rect], tallest: f64, top: f64, bottom: f64) -> Vec<usize> {
    let mut first = rects.partition_point(|r| r.y < top - tallest);
    while first < rects.len() && rects[first].y + rects[first].height < top {
        first += 1;
    }
    let mut out = Vec::new();
    for (index, r) in rects.iter().enumerate().skip(first) {
        if r.y > bottom {
            break;
        }
        if r.y + r.height >= top {
            out.push(index);
        }
    }
    out
}

/// The item the key goes to from `index`, by where they are (agentui's
/// `next`); `None` where there is none.
fn next_of(
    rects: &[Rect],
    navigable: &[usize],
    masonry: bool,
    index: usize,
    key: &str,
) -> Option<usize> {
    let rect = rects.get(index)?;
    match key {
        "home" => return navigable.first().copied(),
        "end" => return navigable.last().copied(),
        _ => {}
    }
    let place = navigable.iter().position(|&a| a == index)?;
    match key {
        "right" => return navigable.get(place + 1).copied(),
        "left" => return place.checked_sub(1).and_then(|p| navigable.get(p).copied()),
        _ => {}
    }
    let down = key == "down";
    let order: Vec<usize> = if down {
        navigable[place + 1..].to_vec()
    } else {
        navigable[..place].iter().rev().copied().collect()
    };
    if masonry {
        return order
            .into_iter()
            .find(|&a| (rects[a].x - rect.x).abs() < 0.5);
    }
    let row = *order.iter().find(|&&a| rects[a].y != rect.y)?;
    let y = rects[row].y;
    let mut best = row;
    for &a in &order {
        if rects[a].y == y && (rects[a].x - rect.x).abs() < (rects[best].x - rect.x).abs() {
            best = a;
        }
    }
    Some(best)
}

/// The methods of a [`VirtualGrid`]'s ref (agentui's `actionsRef`).
pub struct VirtualGridMethods {
    scroll_to: std::rc::Rc<dyn Fn(usize, VirtualGridAlign)>,
    focus: std::rc::Rc<dyn Fn(usize)>,
    viewport: ElementRef,
    count: Memo<usize>,
}

#[methods]
impl VirtualGridMethods {
    /// Scrolls to the item at `index`, mounted or not (agentui's
    /// `scrollToKey`; the TSX face finds the key's index).
    pub fn scroll_to_index(&self, index: u32, align: VirtualGridAlign) {
        if (index as usize) < self.count.get_untracked() {
            (self.scroll_to)(index as usize, align);
        }
    }

    /// Scrolls to the item at `index` and focuses it (agentui's `focusKey`).
    pub fn focus_index(&self, index: u32) {
        if (index as usize) < self.count.get_untracked() {
            (self.focus)(index as usize);
        }
    }

    /// Scrolls to `offset` points from the top.
    pub fn scroll_to_offset(&self, offset: f64) {
        self.viewport
            .scroll_to(point(px(0.0), px(offset as f32)), false);
    }
}

/// agentui's `VirtualGrid`: items in columns, too many to render all; the
/// arrow keys move the focus from item to item by where they are.
#[component(methods = VirtualGridMethods)]
pub fn VirtualGrid(props: VirtualGridProps, cx: Scope<VirtualGridEvent>) -> impl IntoElement {
    let viewport = element_ref();
    let view_size = signal((0.0f64, 0.0f64));
    let scroll_top = signal(0.0f64);
    let heights = signal(HashMap::<SharedString, f64>::new());
    let count = computed(move || props.keys.with(Vec::len));

    let layout = computed(move || {
        let (width, _) = view_size.get();
        props.keys.with(|keys| {
            heights.with(|heights| {
                props.estimates.with(|estimates| {
                    props.full_width.with(|full| {
                        lay_out(&Input {
                            keys,
                            heights,
                            estimates,
                            full,
                            masonry: props.layout.get() == VirtualGridLayout::Masonry,
                            width,
                            min_item_width: props.min_item_width.get(),
                            gap: props.gap.get(),
                            padding: props.padding.get(),
                        })
                    })
                })
            })
        })
    });
    let visible = computed(move || {
        let (_, height) = view_size.get();
        let top = scroll_top.get();
        let over = props.overscan.get();
        layout.with(|(rects, _, tallest)| shown(rects, *tallest, top - over, top + height + over))
    });
    // The rows to make: the shown items by key, with their index.
    let rows = computed(move || {
        props.keys.with(|keys| {
            visible.with(|v| {
                v.iter()
                    .filter_map(|&i| keys.get(i).map(|k| (k.clone(), i)))
                    .collect::<Vec<(SharedString, usize)>>()
            })
        })
    });

    // Near the end: once for each length of the items and `endKey`.
    let asked = stored(None::<(usize, Option<SharedString>)>);
    effect(move || {
        let Some(last) = visible.with(|v| v.last().copied()) else {
            return;
        };
        let len = count.get();
        if (len - 1 - last) as f64 > props.end_threshold.get() {
            return;
        }
        let now = (len, props.end_key.get());
        if asked.get().as_ref() == Some(&now) {
            return;
        }
        asked.replace(Some(now));
        cx.emit(VirtualGridEvent::EndReached);
    });

    // The keys in view (port-only).
    let in_view = computed(move || {
        let (_, height) = view_size.get();
        let top = scroll_top.get();
        props.keys.with(|keys| {
            layout.with(|(rects, _, tallest)| {
                shown(rects, *tallest, top, top + height)
                    .into_iter()
                    .filter_map(|i| keys.get(i).cloned())
                    .collect::<Vec<_>>()
            })
        })
    });
    effect(move || {
        let keys = in_view.get();
        untracked(|| cx.emit(VirtualGridEvent::ViewableItemsChange(keys)));
    });

    let scroll_to = std::rc::Rc::new(move |index: usize, align: VirtualGridAlign| {
        let Some(rect) = layout.with_untracked(|(rects, _, _)| rects.get(index).copied()) else {
            return;
        };
        let (_, height) = view_size.get_untracked();
        let padding = props.padding.get_untracked();
        let now = scroll_top.get_untracked();
        let start = rect.y - padding;
        let end = rect.y + rect.height + padding - height;
        let target = match align {
            VirtualGridAlign::Start => start,
            VirtualGridAlign::End => end,
            VirtualGridAlign::Center => rect.y + rect.height / 2.0 - height / 2.0,
            VirtualGridAlign::Auto if now > start => start,
            VirtualGridAlign::Auto if now < end => end,
            VirtualGridAlign::Auto => now,
        }
        .max(0.0);
        viewport.scroll_to(point(px(0.0), px(target as f32)), false);
        scroll_top.set(target);
    });

    // A key to focus once its cell is made; the cells' refs by key.
    let pending = signal(None::<SharedString>);
    let cells = stored(HashMap::<SharedString, ElementRef>::new());
    let focus = {
        let scroll_to = scroll_to.clone();
        std::rc::Rc::new(move |index: usize| {
            let Some(key) = props.keys.with_untracked(|k| k.get(index).cloned()) else {
                return;
            };
            // Its cell, or the cell the scroll makes, once it is placed.
            match cells.with(|c| c.get(&key).copied()) {
                Some(cell) => cell.focus(),
                None => pending.set(Some(key)),
            }
            scroll_to(index, VirtualGridAlign::Auto);
        })
    };
    cx.methods(VirtualGridMethods {
        scroll_to: scroll_to.clone(),
        focus: focus.clone(),
        viewport,
        count,
    });

    // Its first layout, once it has a width: `initialKey` in the middle.
    let laid_out = stored(false);
    {
        let scroll_to = scroll_to.clone();
        effect(move || {
            if laid_out.get() || view_size.get().0 == 0.0 {
                return;
            }
            laid_out.replace(true);
            let key = untracked(|| props.initial_key.get());
            if let Some(index) = key.and_then(|k| {
                props
                    .keys
                    .with_untracked(|keys| keys.iter().position(|x| *x == k))
            }) {
                scroll_to(index, VirtualGridAlign::Center);
            }
        });
    }

    // agentui's onKeyDown on the grid, which finds the cell around the key's
    // target: the caller hears the key first, then the arrows, Home and End
    // with no modifier move the focus from that cell. Two paths, one per
    // key:
    // - The cell itself focused: the six are keymap bindings, which take a
    //   key before the raw KeyDown on the platform (nsh-platform-macos-0.8.1
    //   src/keyboard.rs:14-22) and in the headless one, which sends raw keys
    //   on Linux only (nsh-testing-0.8.1 src/headless/keyboard.rs:159-173,
    //   368-374). The binding tells the caller, then moves.
    // - A control in a cell focused (a button): its raw KeyDown bubbles to
    //   the scroll view, which moves from the cell around it; that cell
    //   captures the six so the scroll view's own do not run as well
    //   (agentui's preventDefault). A field or a hosted view keeps its keys
    //   (keyboard.rs:31-32), as agentui leaves inputs, editable content and
    //   selects alone; a control that binds the keys itself (a slider) takes
    //   them in the keymap first.
    // A key a binding took never comes raw, so nothing moves twice.
    let focused = signal(None::<SharedString>);
    let within = signal(None::<SharedString>);
    let navigation: std::sync::Arc<[nsh_core::keymap::Keystroke]> = NAVIGATION
        .iter()
        .filter_map(|(_, stroke)| nsh_core::keymap::Keystroke::parse_with(stroke, false).ok())
        .collect();
    let navigate = {
        let focus = focus.clone();
        std::rc::Rc::new(move |key: &SharedString, name: &str| {
            let Some(index) = props
                .keys
                .with_untracked(|k| k.iter().position(|x| x == key))
            else {
                return;
            };
            let navigable: Vec<usize> = props.full_width.with_untracked(|full| {
                props.skip.with_untracked(|skip| {
                    (0..count.get_untracked())
                        .filter(|&i| {
                            !full.get(i).copied().unwrap_or(false)
                                && !skip.get(i).copied().unwrap_or(false)
                        })
                        .collect()
                })
            });
            let masonry = props.layout.get_untracked() == VirtualGridLayout::Masonry;
            // agentui's `rtl`: in a right-to-left layout Right goes back
            // and Left on (WAI-ARIA's arrows).
            let name = match name {
                "left" if nsh_core::element::layout_rtl() => "right",
                "right" if nsh_core::element::layout_rtl() => "left",
                other => other,
            };
            let to = layout
                .with_untracked(|(rects, _, _)| next_of(rects, &navigable, masonry, index, name));
            if let Some(to) = to.filter(|&t| t != index) {
                focus(to);
            }
        })
    };
    {
        let navigate = navigate.clone();
        effect(move || {
            let Some(key) = focused.get() else { return };
            let navigate = navigate.clone();
            untracked(move || {
                for (dom, name) in NAVIGATION {
                    let key = key.clone();
                    let navigate = navigate.clone();
                    on_key_with(name, KeyOptions::default(), move |_| {
                        // What the raw event would have said: no modifier,
                        // taken by the grid.
                        cx.emit(VirtualGridEvent::KeyDown(VirtualGridKey {
                            key: dom.into(),
                            code: dom.into(),
                            default_prevented: true,
                            ..VirtualGridKey::default()
                        }));
                        navigate(&key, name);
                    });
                }
            });
        });
    }
    let on_key = move |e: &KeyEvent| {
        cx.emit(VirtualGridEvent::KeyDown(VirtualGridKey::from(e)));
        let m = e.modifiers;
        if m.alt || m.ctrl || m.cmd || m.shift || focused.get_untracked().is_some() {
            return;
        }
        let Some(name) = NAVIGATION
            .iter()
            .find(|(dom, _)| *dom == e.key.as_str())
            .map(|(_, stroke)| *stroke)
        else {
            return;
        };
        if let Some(key) = within.get_untracked() {
            navigate(&key, name);
        }
    };

    let cell = move |row: ReadSignal<(SharedString, usize)>, _| {
        let key = row.with_untracked(|r| r.0.clone());
        let index = move || row.with(|r| r.1);
        let rect =
            move || layout.with(|(rects, _, _)| rects.get(index()).copied().unwrap_or_default());
        let full = move || {
            props
                .full_width
                .with(|f| f.get(index()).copied().unwrap_or(false))
        };
        let me = element_ref();
        cells.with(|c| {
            c.insert(key.clone(), me);
        });
        {
            let key = key.clone();
            // The grid may be gone first (it is unmounted whole).
            cleanup(move || {
                cells.try_with(|c| {
                    if c.get(&key) == Some(&me) {
                        c.remove(&key);
                    }
                });
            });
        }
        {
            let key = key.clone();
            me.on_focus_in(move || within.set(Some(key.clone())));
        }
        {
            let key = key.clone();
            me.on_focus_out(move || {
                if within.with_untracked(|w| w.as_ref() == Some(&key)) {
                    within.set(None);
                }
            });
        }
        let measured = key.clone();
        let focused_key = key.clone();
        let content_key = key.clone();
        let captured = {
            let key = key.clone();
            let navigation = navigation.clone();
            move || {
                if within.with(|f| f.as_ref() == Some(&key))
                    && focused.with(|f| f.as_ref() != Some(&key))
                {
                    KeyCapture::Keys(navigation.clone())
                } else {
                    KeyCapture::None
                }
            }
        };
        view()
            .test_id(&format!("grid-cell:{key}"))
            .element_ref(&me)
            .absolute()
            .outline_none()
            .focusable(move || !full())
            .capture_keys(captured)
            .focus_visible(crate::style::focus_ring_only)
            .style_with(move |s| {
                let r = rect();
                let s = s
                    .left(px(r.x as f32))
                    .top(px(r.y as f32))
                    .w(px(r.width as f32));
                // Its row's height in a grid; its own in masonry.
                if props.layout.get() == VirtualGridLayout::Grid {
                    s.min_h(px(r.height as f32))
                } else {
                    s
                }
            })
            .on_layout(move |b: &Bounds<Points>| {
                // Asked for before it was made: focused once it is placed
                // (a ref focuses only a mounted element).
                if pending.with_untracked(|p| p.as_ref() == Some(&measured)) {
                    pending.set(None);
                    me.focus();
                }
                let h = f64::from(b.size.height.0);
                if h <= 0.0 {
                    return;
                }
                if heights.with_untracked(|m| m.get(&measured).is_none_or(|o| (o - h).abs() > 0.01))
                {
                    heights.update(|m| {
                        m.insert(measured.clone(), h);
                    });
                }
            })
            .on_press(move || me.focus())
            .on_blur({
                let key = key.clone();
                move || {
                    if focused.with_untracked(|f| f.as_ref() == Some(&key)) {
                        focused.set(None);
                    }
                }
            })
            .on_focus(move || {
                focused.set(Some(focused_key.clone()));
                cx.emit(VirtualGridEvent::FocusKey(focused_key.clone()));
            })
            .child(dynamic(move || {
                provide_context(GridCellFocus(me));
                props.render_item.get().map(|r| {
                    r.render(
                        content_key.clone(),
                        VirtualGridCell {
                            key: content_key.clone(),
                            index: index() as f64,
                        },
                    )
                })
            }))
    };

    scroll()
        .element_ref(&viewport)
        .when_some(props.test_id.get_untracked(), |s, id| s.test_id(&id))
        .optional_label(move || props.label.get())
        .when_some(props.role.get_untracked(), |s, role| s.role(role))
        .flex_1()
        .min_h_0()
        // None while hidden: the layout and place are kept.
        .on_layout(move |b: &Bounds<Points>| {
            let (w, h) = (f64::from(b.size.width.0), f64::from(b.size.height.0));
            if w > 0.0 && h > 0.0 && view_size.get_untracked() != (w, h) {
                view_size.set((w, h));
            }
        })
        .on_key_down(on_key)
        .on_scroll(move |e: &ScrollEvent| {
            cx.emit(VirtualGridEvent::Scroll(f64::from(e.offset.y.0)));
            if e.size.height.0 > 0.0 {
                scroll_top.set(f64::from(e.offset.y.0));
            }
        })
        .child(
            view()
                .relative()
                .w_full()
                .style_with(move |s| s.h(px(layout.with(|l| l.1) as f32)))
                .child(each(rows, |r: &(SharedString, usize)| r.0.clone(), cell)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(n: usize) -> Vec<SharedString> {
        (0..n).map(|i| SharedString::from(i.to_string())).collect()
    }

    #[test]
    fn columns_divide_twelve() {
        assert_eq!(
            (1..=13).map(on_twelve).collect::<Vec<_>>(),
            [1, 2, 3, 4, 4, 6, 6, 6, 6, 6, 6, 12, 13]
        );
    }

    #[test]
    fn grid_and_masonry_as_agentui_places_them() {
        let k = keys(5);
        let h = HashMap::from([(k[1].clone(), 50.0), (k[2].clone(), 10.0)]);
        let input = |masonry, full: &'static [bool]| {
            lay_out(&Input {
                keys: &k,
                heights: &h,
                estimates: &[],
                full,
                masonry,
                width: 316.0,
                min_item_width: 100.0,
                gap: 8.0,
                padding: 0.0,
            })
        };
        // 316 fits 3 of 100 with gaps: 3 columns of 100.
        let (rects, total, _) = input(false, &[]);
        assert_eq!(rects[0].width, 100.0);
        assert_eq!(rects[1].x, 108.0);
        assert_eq!(rects[0].height, 100.0); // the row's tallest: 0's square
        assert_eq!(rects[3].y, 108.0);
        assert_eq!(total, 208.0);
        // Masonry: 3 goes under the shortest column (2's, 10 tall).
        let (rects, _, _) = input(true, &[]);
        assert_eq!((rects[3].x, rects[3].y), (216.0, 18.0));
        // A wide item on a row of its own, below all.
        let (rects, _, _) = input(false, &[false, true]);
        assert_eq!((rects[1].y, rects[1].width), (108.0, 316.0));
        assert_eq!(rects[2].y, 166.0);
    }

    #[test]
    fn keys_go_by_place() {
        let r = |x: f64, y: f64| Rect {
            x,
            y,
            width: 10.0,
            height: 10.0,
        };
        let rects = [r(0.0, 0.0), r(20.0, 0.0), r(0.0, 20.0), r(20.0, 20.0)];
        let nav = [0, 1, 2, 3];
        assert_eq!(next_of(&rects, &nav, false, 1, "down"), Some(3));
        assert_eq!(next_of(&rects, &nav, false, 3, "up"), Some(1));
        assert_eq!(next_of(&rects, &nav, false, 0, "up"), None);
        assert_eq!(next_of(&rects, &nav, false, 1, "right"), Some(2));
        assert_eq!(next_of(&rects, &nav, false, 2, "end"), Some(3));
        assert_eq!(shown(&rects, 10.0, 15.0, 40.0), vec![2, 3]);
    }
}

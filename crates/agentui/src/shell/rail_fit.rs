//! agentui's RailBar measuring: a phone's bar of the app's areas, icons
//! over their names, fits them in a row, squeezed, or wrapped (its footer
//! on a row of its own), and shows names only while each has room. agentui
//! reads the bar's and its items' DOM widths in a ResizeObserver; here
//! each item and each other button reports its own width (`on_layout`)
//! into a keyed map, and the fit and the names' room are memos of it: a
//! change of one width touches one entry, never a pass over the DOM.

use std::collections::BTreeMap;

use nsh_core::prelude::*;

/// A bar's area at its narrowest, in rem (`min-w-10`).
pub const NARROWEST: f32 = 2.5;
/// Narrower still (`min-w-7`), rather than the footer's buttons alone, or
/// the areas wrapped.
pub const SQUEEZED: f32 = 1.75;
/// The page's rem, in points.
pub const REM: f32 = 16.0;

/// How the bar's areas fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fit {
    /// In a row, each at least `NARROWEST`.
    #[default]
    Row,
    /// In a row, narrower (`px-1`, `min-w-7`).
    Squeezed,
    /// The footer's buttons on a row of their own.
    Wrapped,
}

/// agentui's fit: the bar's inner width, its areas' count, and the other
/// buttons' widths with their margins.
pub fn fit_of(width: f32, items: usize, buttons: f32) -> Fit {
    let each = |padding: f32| {
        if items > 0 {
            ((width - 2.0 * padding * REM).floor() - buttons) / items as f32
        } else {
            f32::INFINITY
        }
    };
    if buttons == 0.0 || each(0.5) >= NARROWEST * REM {
        Fit::Row
    } else if each(0.25) >= SQUEEZED * REM {
        Fit::Squeezed
    } else {
        Fit::Wrapped
    }
}

/// An area's name's width on one line at `size` points in the sans font.
pub fn name_width(name: &str, size: f32) -> f32 {
    let family = nsh_base::theme()
        .font_sans
        .clone()
        .unwrap_or_else(|| "sans-serif".into());
    nsh_core::element::measure_text(&format!("{size}px {family}"), name).0
}

/// What an item reports: its name's own width and the room it has.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct ItemSize {
    name: f32,
    room: f32,
}

/// A bar's measures: the bar's width, each item's and each other button's.
#[derive(Clone, Copy)]
pub struct RailFit {
    width: Signal<f32>,
    items: Signal<BTreeMap<u32, ItemSize>>,
    others: Signal<BTreeMap<u32, f32>>,
    next: Stored<u32>,
    /// How the areas fit.
    pub fit: Memo<Fit>,
    /// Some name has no room: all are icons only (their names for screen readers).
    pub compact: Memo<bool>,
}

impl Default for RailFit {
    fn default() -> Self {
        Self::new()
    }
}

impl RailFit {
    /// A bar's measures, nothing measured yet.
    pub fn new() -> Self {
        let width = signal(0.0f32);
        let items = signal(BTreeMap::<u32, ItemSize>::new());
        let others = signal(BTreeMap::<u32, f32>::new());
        let fit = computed(move || {
            let buttons: f32 = others.with(|o| o.values().sum());
            fit_of(width.get(), items.with(BTreeMap::len), buttons)
        });
        let compact = computed(move || {
            items.with(|i| i.values().any(|s| s.room > 0.0 && s.name > s.room.ceil()))
        });
        Self {
            width,
            items,
            others,
            next: stored(0),
            fit,
            compact,
        }
    }

    /// An area's width in a row: the bar's inner width less the other
    /// buttons', shared alike (agentui's `flex-1` items).
    pub fn each(&self) -> f32 {
        let all = self.items.with(BTreeMap::len);
        if all == 0 {
            return 0.0;
        }
        let buttons: f32 = self.others.with(|o| o.values().sum());
        ((self.width.get() - buttons) / all as f32).max(0.0)
    }

    /// The bar's inner width (its `on_layout`, less its padding).
    pub fn set_width(&self, width: f32) {
        if self.width.get_untracked() != width {
            self.width.set(width);
        }
    }

    fn key(&self) -> u32 {
        self.next.with(|n| {
            *n += 1;
            *n
        })
    }

    /// An area of the bar: its entry, gone with the caller's owner; the two
    /// setters take its name's own width and its room (its width less its padding).
    pub fn item(&self) -> (impl Fn(f32) + Copy + 'static, impl Fn(f32) + Copy + 'static) {
        let key = self.key();
        let items = self.items;
        items.update(|m| {
            m.insert(key, ItemSize::default());
        });
        cleanup(move || {
            if let Some(mut m) = items.try_get() {
                m.remove(&key);
                let _ = items.try_set(m);
            }
        });
        let set = move |f: fn(&mut ItemSize, f32), v: f32| {
            let same = items.with_untracked(|m| {
                m.get(&key).is_some_and(|s| {
                    let mut t = *s;
                    f(&mut t, v);
                    t == *s
                })
            });
            if !same {
                items.update(|m| {
                    if let Some(s) = m.get_mut(&key) {
                        f(s, v)
                    }
                });
            }
        };
        (
            move |w: f32| set(|s, v| s.name = v, w),
            move |w: f32| set(|s, v| s.room = v, w),
        )
    }

    /// Another button of the bar's footer: its setter takes its width with its margins.
    pub fn other(&self) -> impl Fn(f32) + Copy + 'static {
        let key = self.key();
        let others = self.others;
        cleanup(move || {
            if let Some(mut m) = others.try_get() {
                m.remove(&key);
                let _ = others.try_set(m);
            }
        });
        move |w: f32| {
            if others.with_untracked(|m| m.get(&key) != Some(&w)) {
                others.update(|m| {
                    m.insert(key, w);
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_fit_in_a_row_then_squeeze_then_wrap() {
        // No other buttons: always a row.
        assert_eq!(fit_of(100.0, 8, 0.0), Fit::Row);
        // 288 wide, 5 areas and a 40pt button: (272 - 40) / 5 = 46.4 ≥ 40.
        assert_eq!(fit_of(288.0, 5, 40.0), Fit::Row);
        // 7 areas: 33.1 < 40; (280 - 40) / 7 = 34.3 ≥ 28.
        assert_eq!(fit_of(288.0, 7, 40.0), Fit::Squeezed);
        // 9 areas: (280 - 40) / 9 = 26.7 < 28.
        assert_eq!(fit_of(288.0, 9, 40.0), Fit::Wrapped);
    }
}

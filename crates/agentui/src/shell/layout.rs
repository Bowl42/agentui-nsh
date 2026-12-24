//! agentui's AgentApp layout arithmetic: from the app's width (its root's
//! `on_layout`, never read synchronously) and its props, where the
//! sidebar is (beside, folded to a sheet), how wide it is drawn, and
//! whether a panel of a given narrowest fits beside the main area.

/// The rail's width: shadcn's `--sidebar-width-icon`, 3rem.
pub const RAIL_WIDTH: f64 = 48.0;
/// The sidebar's width at first.
pub const SIDEBAR_WIDTH: f64 = 240.0;
/// On a touch screen 28pt more: rows are larger.
pub const TOUCH_SIDEBAR_WIDTH: f64 = SIDEBAR_WIDTH + 28.0;
/// Round the main area where it is a card on the sidebar's colour.
pub const GUTTER: f64 = 16.0;
/// A card's inset from its screen's edges: `m-2`.
pub const CARD_INSET: f64 = 8.0;

/// A panel's narrowest (or first) width: points, or a share of the area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanelWidth {
    /// Points.
    Points(f64),
    /// A percentage of the area (agentui's `"40"`).
    Share(f64),
}

impl PanelWidth {
    /// agentui's `panelPixels`: in points, in an area this wide.
    pub fn pixels(self, area: f64) -> f64 {
        match self {
            PanelWidth::Points(p) => p,
            PanelWidth::Share(s) => area * s / 100.0,
        }
    }
}

/// A panel of the app's, open or not: the sidebar folds for it first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelNeed {
    /// Whether it is open.
    pub open: bool,
    /// Its narrowest.
    pub min_width: PanelWidth,
}

/// Where a foldable's screens meet: the first's end and the second's
/// start, in points from the window's left (as a book) or top (tabletop).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segments {
    /// End of the first screen (the hinge's start).
    pub hinge: f64,
    /// Start of the second screen (the hinge's end).
    pub start: f64,
}

/// What the layout is computed from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutInput {
    /// A phone's layout (the idiom's phone).
    pub phone: bool,
    /// A finger's screen (`pointer: coarse`).
    pub coarse: bool,
    /// The app's width; `None` before it is laid out.
    pub area: Option<f64>,
    /// The app gives a rail (`rail`).
    pub rail: bool,
    /// `railPlacement="sidebar"`.
    pub rail_in_sidebar: bool,
    /// The sidebar's width as dragged or kept (unclamped).
    pub width: f64,
    /// `minSidebarWidth`.
    pub min_sidebar: f64,
    /// `maxSidebarWidth`.
    pub max_sidebar: f64,
    /// `minMainWidth`.
    pub min_main: f64,
    /// `minTouchMainWidth` (`None`: `false`, fold).
    pub min_touch_main: Option<f64>,
    /// The open panel's need, if any.
    pub panel: Option<PanelNeed>,
    /// A foldable open as a book: two screens side by side (`horizontal-viewport-segments: 2`).
    pub book: Option<Segments>,
    /// The sidebar's variant (`Some(true)` inset, `Some(false)` flat, `None` none reported).
    pub sidebar_inset: Option<bool>,
}

/// What the layout is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Computed {
    /// A list and its page on a touch screen: the main area at its touch narrowest.
    pub compact: bool,
    /// An open panel has room beside the main area.
    pub panel_beside: bool,
    /// The sidebar's width as drawn.
    pub shown_width: f64,
    /// The sidebar is a sheet (on a phone, or folded).
    pub sheet: bool,
    /// From 640pt, folded to the rail for want of room.
    pub folded: bool,
    /// Open as a book with no panel beside: the sidebar pinned as the first screen.
    pub pinned: bool,
    /// The pinned sidebar's width (to the second screen's edge, less any rail column).
    pub pinned_width: Option<f64>,
    /// Padding at the pinned sidebar's end to keep its rows clear of the hinge.
    pub pinned_end: Option<f64>,
    /// Open as a book with a panel beside: main on the first screen, panel on the second.
    pub split: bool,
}

impl LayoutInput {
    /// The sidebar's width, clamped to its range.
    pub fn clamp(&self, pixels: f64) -> f64 {
        pixels.max(self.min_sidebar).min(self.max_sidebar).round()
    }

    fn column_width(&self) -> f64 {
        if !self.rail_in_sidebar && self.rail {
            RAIL_WIDTH
        } else {
            0.0
        }
    }

    /// agentui's `room`: the main area's room beside the sidebar's width
    /// and a panel's, and the rail (the app's, or the folded sidebar's).
    pub fn room(&self, sidebar_width: f64, panel_width: f64) -> f64 {
        let Some(area) = self.area else {
            return f64::INFINITY;
        };
        let rail = if !self.rail_in_sidebar && (self.rail || sidebar_width == 0.0) {
            RAIL_WIDTH
        } else {
            0.0
        };
        area - rail - GUTTER - sidebar_width - panel_width
    }

    /// agentui's `fitsBeside`: an open panel this narrow has room beside the main area.
    pub fn fits_beside(&self, min_width: PanelWidth) -> bool {
        !self.phone
            && (self.book.is_some()
                || self.room(0.0, min_width.pixels(self.area.unwrap_or(0.0)) + 1.0)
                    >= self.min_main)
    }

    /// agentui's `panelRoom`: the widest a panel opens to beside a sidebar this wide.
    pub fn panel_room(&self, sidebar_width: f64) -> f64 {
        self.room(sidebar_width, 0.0) - self.min_main
    }

    /// The layout.
    pub fn compute(&self) -> Computed {
        let book = !self.phone && self.book.is_some();
        let compact = match (self.area, self.min_touch_main) {
            (Some(area), Some(touch)) if !self.phone && !book && self.coarse => {
                let left = area - self.column_width() - GUTTER - self.min_sidebar;
                left < self.min_main && left >= touch
            }
            _ => false,
        };
        let panel_beside = self
            .panel
            .is_some_and(|p| p.open && self.fits_beside(p.min_width));
        let pinned = book && !panel_beside && self.sidebar_inset.is_some();
        let pinned_inset = if self.sidebar_inset == Some(true) {
            CARD_INSET
        } else {
            0.0
        };
        let (pinned_width, pinned_end) = match (pinned, self.book, self.area) {
            (true, Some(screens), Some(_)) => (
                Some((screens.start + pinned_inset - self.column_width()).max(0.0)),
                Some((screens.start - screens.hinge + 2.0 * pinned_inset).max(0.0)),
            ),
            _ => (None, None),
        };
        let beside_panel = match self.panel {
            Some(p) if panel_beside => p.min_width.pixels(self.area.unwrap_or(0.0)) + 1.0,
            _ => 0.0,
        };
        let main_width = if compact {
            self.min_touch_main.unwrap_or(self.min_main)
        } else {
            self.min_main
        };
        let room = self.room(self.min_sidebar, beside_panel);
        let shown_width = self
            .min_sidebar
            .max(
                self.clamp(self.width)
                    .min(self.min_sidebar + room - main_width),
            )
            .round();
        let sheet = !self.phone
            && !pinned
            && ((book && self.panel.is_some_and(|p| p.open)) || room < main_width);
        let folded = !self.phone && sheet;
        Computed {
            compact,
            panel_beside,
            shown_width,
            sheet,
            folded,
            pinned,
            pinned_width,
            pinned_end,
            split: book && panel_beside,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(area: f64) -> LayoutInput {
        LayoutInput {
            phone: false,
            coarse: false,
            area: Some(area),
            rail: false,
            rail_in_sidebar: false,
            width: SIDEBAR_WIDTH,
            min_sidebar: 208.0,
            max_sidebar: 480.0,
            min_main: 600.0,
            min_touch_main: Some(432.0),
            panel: None,
            book: None,
            sidebar_inset: None,
        }
    }

    #[test]
    fn a_wide_window_has_the_sidebar_beside_at_its_width() {
        let c = input(1280.0).compute();
        assert!(!c.folded && !c.sheet);
        assert_eq!(c.shown_width, 240.0);
    }

    #[test]
    fn the_sidebar_narrows_to_its_narrowest_then_folds() {
        // 1280 - 16 - 600 = 664 for the sidebar: its 240.
        // 840: 840 - 16 - 208 = 616 ≥ 600: drawn at 224.
        let c = input(840.0).compute();
        assert!(!c.folded);
        assert_eq!(c.shown_width, 224.0);
        // 800: 576 < 600: folded to a sheet (the rail column takes 48 then).
        let c = input(800.0).compute();
        assert!(c.folded && c.sheet);
    }

    #[test]
    fn a_touch_screen_keeps_a_list_and_its_page_before_folding() {
        let mut i = input(768.0);
        i.coarse = true;
        let c = i.compute();
        // 768 - 16 - 208 = 544: under 600, over 432.
        assert!(c.compact && !c.folded);
        // The main area at its touch narrowest leaves 768 - 16 - 432 = 320: the sidebar at its 240.
        assert_eq!(c.shown_width, 240.0);
    }

    #[test]
    fn a_panel_fits_beside_while_the_main_area_keeps_its_narrowest() {
        let mut i = input(1280.0);
        assert!(i.fits_beside(PanelWidth::Points(280.0)));
        i.panel = Some(PanelNeed {
            open: true,
            min_width: PanelWidth::Points(280.0),
        });
        let c = i.compute();
        assert!(c.panel_beside);
        // Beside the panel's 281 the sidebar has 1280 - 16 - 281 - 600 = 383 (its 240 drawn).
        assert_eq!(c.shown_width, 240.0);
        assert!(!input(800.0).fits_beside(PanelWidth::Points(280.0)));
        assert_eq!(PanelWidth::Share(40.0).pixels(1000.0), 400.0);
    }

    #[test]
    fn a_phone_is_never_folded_and_never_has_a_panel_beside() {
        let mut i = input(390.0);
        i.phone = true;
        let c = i.compute();
        assert!(!c.folded && !c.sheet);
        assert!(!i.fits_beside(PanelWidth::Points(100.0)));
    }

    #[test]
    fn a_book_pins_the_sidebar_to_the_first_screen_and_splits_for_a_panel() {
        // Inset sidebar with rail on a 1102pt book with 22pt hinge at 540.
        let mut i = input(1102.0);
        i.rail = true;
        i.book = Some(Segments {
            hinge: 540.0,
            start: 562.0,
        });
        i.sidebar_inset = Some(true);
        let c = i.compute();
        assert!(c.pinned && !c.folded && !c.split);
        // 562 + 8 - 48 = 522; end = 22 + 16 = 38.
        assert_eq!(c.pinned_width, Some(522.0));
        assert_eq!(c.pinned_end, Some(38.0));

        // Flat (titlebar) sidebar with no rail on a 1114pt book with 34pt hinge at 540.
        let mut flat = input(1114.0);
        flat.book = Some(Segments {
            hinge: 540.0,
            start: 574.0,
        });
        flat.sidebar_inset = Some(false);
        let cf = flat.compute();
        assert!(cf.pinned && !cf.folded);
        assert_eq!(cf.pinned_width, Some(574.0));
        assert_eq!(cf.pinned_end, Some(34.0));

        // Open panel on an 880pt book folds the sidebar and splits main/panel across the hinge.
        let mut p = input(880.0);
        p.rail = true;
        p.book = Some(Segments {
            hinge: 440.0,
            start: 440.0,
        });
        p.sidebar_inset = Some(true);
        p.panel = Some(PanelNeed {
            open: true,
            min_width: PanelWidth::Points(400.0),
        });
        let cp = p.compute();
        assert!(!cp.pinned && cp.folded && cp.sheet && cp.panel_beside && cp.split);
    }
}

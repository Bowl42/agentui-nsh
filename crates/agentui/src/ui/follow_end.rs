//! Follow-end state machine backing `useFollowEnd` (agentui `use-follow-end.ts`).
//!
//! Exposed to JS as a `#[class]` (`FollowEndController`) because `nsh 0.8.1`
//! cannot return a synchronous JS `Signal` from a native module function
//! (`nsh-core-0.8.1/src/element/accessor.rs:144-168`); all anchor selection,
//! drag/wheel/key intent detection, threshold checks, and scroll target math
//! live here in Rust.

use nsh_core::prelude::*;

/// Stateful follow-end controller for a vertical scroll view.
#[class]
#[derive(Debug, Default)]
pub struct FollowEndController {
    at_end: bool,
    y: f64,
    last_y: f64,
    dragging: bool,
    height: f64,
    content_height: f64,
    threshold: f64,
    disposed: bool,
    reading: Option<(String, f64)>,
    frames: Vec<(String, f64, f64)>,
}

impl FollowEndController {
    fn anchor(&self) -> Option<(String, f64)> {
        self.frames
            .iter()
            .find(|(_, top, height)| *top <= self.y && *top + *height > self.y)
            .map(|(id, top, _)| (id.clone(), self.y - *top))
    }
}

#[class]
impl FollowEndController {
    /// Creates a follow-end controller starting at the end with `threshold`
    /// points of slack (default `24`).
    pub fn new(threshold: Option<f64>) -> Self {
        Self {
            at_end: true,
            y: 0.0,
            last_y: 0.0,
            dragging: false,
            height: 0.0,
            content_height: 0.0,
            threshold: threshold.unwrap_or(24.0),
            disposed: false,
            reading: None,
            frames: Vec::new(),
        }
    }

    /// Whether the controller is currently following the end of the scroll view.
    pub fn at_end(&self) -> bool {
        self.at_end
    }

    /// Sets `at_end` directly (e.g. when a caller writes the mirrored signal).
    pub fn set_at_end(&mut self, value: bool) {
        self.at_end = value;
        if value {
            self.reading = None;
        }
    }

    /// Records the scroll viewport height.
    pub fn on_layout(&mut self, height: f64) {
        self.height = height;
    }

    /// Records the inner content height.
    pub fn on_content_layout(&mut self, content_height: f64) {
        self.content_height = content_height;
    }

    /// Records an item's vertical frame for reading-anchor preservation.
    pub fn on_item_layout(&mut self, id: String, top: f64, height: f64) {
        if let Some(slot) = self.frames.iter_mut().find(|(k, _, _)| k == &id) {
            slot.1 = top;
            slot.2 = height;
        } else {
            self.frames.push((id, top, height));
        }
    }

    /// Removes an unmounted item's frame.
    pub fn remove_item(&mut self, id: String) {
        self.frames.retain(|(k, _, _)| k != &id);
    }

    /// Handles a mouse wheel event; upward scroll stops following and captures
    /// the reading anchor. Returns the updated `at_end`.
    pub fn on_wheel(&mut self, delta_y: f64) -> bool {
        if delta_y < 0.0 && self.content_height > self.height {
            self.at_end = false;
            self.reading = self.anchor();
        }
        self.at_end
    }

    /// Marks the start of a pointer/touch scroll drag.
    pub fn on_drag_start(&mut self) {
        self.dragging = true;
    }

    /// Marks the end of a pointer/touch scroll drag.
    pub fn on_drag_end(&mut self) {
        self.dragging = false;
    }

    /// Handles a navigation key; upward keys stop following and capture the
    /// reading anchor. Returns the updated `at_end`.
    pub fn on_key_down(&mut self, key: String) -> bool {
        if matches!(key.as_str(), "ArrowUp" | "PageUp" | "Home")
            && self.content_height > self.height
        {
            self.at_end = false;
            self.reading = self.anchor();
        }
        self.at_end
    }

    /// Handles a native scroll event and returns the updated `at_end`.
    pub fn on_scroll(&mut self, y: f64, height: f64, content_height: f64) -> bool {
        if self.disposed {
            return self.at_end;
        }
        self.y = y;
        self.height = height;
        self.content_height = content_height;
        let down = y >= self.last_y;
        self.last_y = y;
        if content_height - height - y <= self.threshold {
            if down {
                self.at_end = true;
            }
        } else if self.dragging && !down {
            self.at_end = false;
        }
        if !self.at_end {
            self.reading = self.anchor();
        }
        self.at_end
    }

    /// Resumes following the end and clears the reading anchor.
    pub fn scroll_to_end(&mut self) -> bool {
        if !self.disposed {
            self.at_end = true;
            self.reading = None;
        }
        self.at_end
    }

    /// Computes the next scroll offset to settle to (either the end or the
    /// reading anchor's shifted position), returning `Some(y)` when the offset
    /// moved by more than `0.5pt`.
    pub fn settle(&mut self) -> Option<f64> {
        if self.disposed {
            return None;
        }
        let target = if self.at_end {
            self.content_height - self.height
        } else if let Some((ref id, offset)) = self.reading {
            self.frames
                .iter()
                .find(|(k, _, _)| k == id)
                .map_or(self.y, |(_, top, _)| *top + offset)
        } else {
            self.y
        };
        let max_y = (self.content_height - self.height).max(0.0);
        let next = target.clamp(0.0, max_y);
        if (next - self.y).abs() > 0.5 {
            self.y = next;
            self.last_y = next;
            Some(next)
        } else {
            None
        }
    }

    /// Marks the controller closed and clears stored item frames.
    pub fn close(&mut self) {
        self.disposed = true;
        self.frames.clear();
        self.reading = None;
    }
}

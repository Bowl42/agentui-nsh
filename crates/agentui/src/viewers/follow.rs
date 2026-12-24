//! agentui's `useFollowEnd` (`src/hooks/use-follow-end.ts`) on nsh's
//! virtualized list:
//! agentui keeps a scroller at its end by hand (a resize and a mutation
//! observer, its scroll, wheel, keys and pointer); nsh's list does it
//! natively with `follow_end`, which holds the end while the reader is
//! within the threshold and lets go as they scroll up, as the conversation scroller's
//! conversation scroller does. The handle says whether the reader is at
//! the end (agentui's `atEnd`) and takes them there (`scrollToEnd`).

use nsh_core::prelude::*;

/// agentui's threshold: within 24 pixels of the end counts as at the end.
pub const THRESHOLD: f32 = 24.0;

/// A follower, made where agentui calls `useFollowEnd`: its list carries
/// [`FollowEnd::list`] and [`FollowEnd::scrolled`].
#[derive(Clone, Copy)]
pub struct FollowEnd {
    /// The list's element.
    pub list: ElementRef,
    at_end: Signal<bool>,
}

impl FollowEnd {
    /// A follower at the end.
    pub fn new() -> Self {
        Self {
            list: element_ref(),
            at_end: signal(true),
        }
    }

    /// Whether the reader is at the end (agentui's `atEnd`).
    pub fn at_end(&self) -> bool {
        self.at_end.get()
    }

    /// To the end, following it again (agentui's `scrollToEnd`).
    pub fn scroll_to_end(&self) {
        self.at_end.set(true);
        self.list.scroll_to_end(false);
    }

    /// The list scrolled: at the end while within the threshold of it, or
    /// while it does not scroll.
    pub fn scrolled(&self, e: &ScrollEvent) {
        let end = e.content_size.height.0 - e.size.height.0;
        self.at_end
            .set(end <= 0.0 || e.offset.y.0 >= end - THRESHOLD);
    }
}

impl Default for FollowEnd {
    fn default() -> Self {
        Self::new()
    }
}

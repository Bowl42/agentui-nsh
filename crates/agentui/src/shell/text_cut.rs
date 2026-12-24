//! Whether a line of text is cut short (agentui's `scrollWidth >
//! clientWidth` on a one-line, truncated element): the text's width on
//! one line in its font, by the platform's text engine, against the width
//! its element was laid out at. ConnectionTarget's address (tools/tsx2rs
//!, "Connection") calls it from its code's `on_layout`.

use nsh_core::element::measure_text;

/// Whether `text`, in the mono font at `size` points, is wider than
/// `width` (none before the element's first layout).
pub fn mono_cut(text: &str, size: f32, width: f32) -> bool {
    width > 0.0
        && measure_text(
            &format!("{size}px {}", crate::ui::text::mono_family()),
            text,
        )
        .0 > width + 0.5
}

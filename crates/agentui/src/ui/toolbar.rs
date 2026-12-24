//! Toolbar: wraps `nsh_base::Toolbar` with agentui's compact horizontal
//! action spacing and roving keyboard focus.

use nsh_core::{geometry::Axis, prelude::*};

/// The props of [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// Direction items run (default `"horizontal"`).
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// Disables every item in the toolbar.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for the toolbar.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Toolbar actions and groups.
    pub children: Prop<Children>,
}

/// A named action group with arrow-key roving focus and compact spacing.
#[component]
pub fn Toolbar(props: ToolbarProps) -> impl IntoElement {
    nsh_base::toolbar()
        .axis(props.axis)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .items_center()
        .gap_1()
        .child(props.children)
}

//! DialogCloseButton: shared top-right close affordance for dialogs and sheets.

use nsh_core::prelude::*;

use super::{button_extras::icon_button, icon::IconName};

/// The props of [`DialogCloseButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogCloseButtonProps {
    /// Accessible name and tooltip (default `"Close"`).
    pub label: Prop<Option<SharedString>>,
    /// Additional vertical offset added to the 8pt top inset.
    #[prop(default)]
    pub top_inset: Prop<f32>,
    /// Horizontal offset from the right edge (default `8`).
    #[prop(default = 8.0)]
    pub right_inset: Prop<f32>,
}

/// The events of a [`DialogCloseButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogCloseButtonEvent {
    /// The close button was pressed (`onPress`).
    Press,
}

/// Shared close button positioned in the upper-right corner of a dialog or sheet.
#[component]
pub fn DialogCloseButton(
    props: DialogCloseButtonProps,
    cx: Scope<DialogCloseButtonEvent>,
) -> impl IntoElement {
    view()
        .absolute()
        .style_with(move |s| {
            s.top(px(8.0 + props.top_inset.get()))
                .right(px(props.right_inset.get()))
        })
        .child(
            icon_button()
                .icon(IconName::Cancel01)
                .label(move || props.label.get().unwrap_or_else(|| "Close".into()))
                .on_press(move || cx.emit(DialogCloseButtonEvent::Press)),
        )
}

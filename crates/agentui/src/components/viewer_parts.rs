//! ViewerLoading, ViewerError, ViewerOverlayLayout, ViewerEditsLayout and the
//! shared overlay titlebar row geometry context ([`ViewerOverlayRow`]).
//!
//! `ViewerLoading` and `ViewerError` are port-only viewer empty states from
//! `src/components/viewer.tsx`; `ViewerOverlayLayout` and `ViewerEditsLayout`
//! expose the frame's titlebar/edits contexts (`ViewerFrameTitlebar`,
//! `ViewerOverlayRow`, `ViewerEditSlot`, `ViewerEditDocked`) as components.

use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};

use super::viewer::{ViewerEditDocked, ViewerEditSlot, ViewerFrameTitlebar};
use crate::{
    node::Target,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        spinner::spinner,
    },
};

/// Host titlebar row insets shared by [`super::viewer_overlay::ViewerOverlay`]
/// and a [`super::viewer::ViewerFrame`] in titlebar mode (nsh's counterpart to
/// agentui's `--agent-app-titlebar*` CSS variables).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct ViewerOverlaySystemRow {
    /// Total height of the top row, in points (default 44).
    pub height: f64,
    /// Top inset inside the row, in points (default 0).
    pub top: Option<f64>,
    /// Inline-start inset of the row's content, in points.
    pub start: Option<f64>,
    /// Inline-end inset reserved for host controls, in points.
    pub end: Option<f64>,
}

/// Resolved titlebar row metrics provided by [`super::viewer_overlay::ViewerOverlay`]
/// or [`ViewerOverlayLayout`] to [`super::viewer::ViewerFrame`].
#[derive(Clone, Copy)]
pub struct ViewerOverlayRow(pub Memo<Option<ViewerOverlaySystemRow>>);

/// Applies the active [`ViewerOverlayRow`] metrics to a titlebar toolbar's style.
pub(crate) fn apply_titlebar_row(
    s: StyleRefinement,
    row: Option<Memo<Option<ViewerOverlaySystemRow>>>,
) -> StyleRefinement {
    let Some(row) = row.and_then(|m| m.get()) else {
        return s;
    };
    let top = row.top.unwrap_or(0.0).max(0.0) as f32;
    let height = if row.height > 0.0 {
        row.height as f32
    } else {
        44.0 + top
    };
    let s = s.h(px(height)).pt(px(top));
    let s = match row.start {
        Some(start) => s.ps(px(start.max(12.0) as f32)),
        None => s,
    };
    match row.end {
        Some(end) => s.pe(px((end.max(0.0) + 12.0) as f32)),
        None => s,
    }
}

/// Words shown by [`ViewerLoading`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ViewerLoadingLabels {
    /// Status text below the spinner ("Loading…").
    #[prop(default = ViewerLoadingLabels::default().loading)]
    pub loading: SharedString,
}

impl Default for ViewerLoadingLabels {
    fn default() -> Self {
        Self {
            loading: SharedString::from("Loading…"),
        }
    }
}

/// The props of [`ViewerLoading`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ViewerLoadingProps {
    /// Text labels.
    #[prop(default)]
    pub labels: Prop<ViewerLoadingLabels>,
}

/// Centered loading placeholder for a viewer frame.
#[component]
pub fn ViewerLoading(props: ViewerLoadingProps) -> impl IntoElement {
    view()
        .test_id("viewer-loading")
        .flex_1()
        .min_h(px(160.0))
        .items_center()
        .justify_center()
        .gap_3()
        .p_6()
        .child(spinner())
        .child(text(move || props.labels.get().loading).style_with(|s| {
            s.text_color(color::muted_foreground())
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
        }))
}

/// Words shown by [`ViewerError`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ViewerErrorLabels {
    /// Heading ("Could not load preview").
    #[prop(default = ViewerErrorLabels::default().error)]
    pub error: SharedString,
    /// Retry button label ("Try again").
    #[prop(default = ViewerErrorLabels::default().retry)]
    pub retry: SharedString,
}

impl Default for ViewerErrorLabels {
    fn default() -> Self {
        Self {
            error: SharedString::from("Could not load preview"),
            retry: SharedString::from("Try again"),
        }
    }
}

/// The props of [`ViewerError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ViewerErrorProps {
    /// Optional detail message under the heading.
    pub error: Prop<Option<SharedString>>,
    /// Whether the caller listens to `Retry`.
    #[prop(default)]
    pub has_retry: Prop<bool>,
    /// Text labels.
    #[prop(default)]
    pub labels: Prop<ViewerErrorLabels>,
}

/// Events emitted by [`ViewerError`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ViewerErrorEvent {
    /// The retry button was pressed (`onRetry`).
    Retry,
}

/// Centered error alert for a viewer frame with optional retry action.
#[component]
pub fn ViewerError(props: ViewerErrorProps, cx: Scope<ViewerErrorEvent>) -> impl IntoElement {
    view()
        .test_id("viewer-error")
        .role(AccessibilityRole::Alert)
        .flex_1()
        .min_h(px(160.0))
        .items_center()
        .justify_center()
        .gap_3()
        .p_6()
        .child(
            text(move || props.labels.get().error)
                .font_weight(FontWeight::MEDIUM)
                .style_with(|s| {
                    s.text_color(color::foreground())
                        .text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                }),
        )
        .child(when(
            move || {
                props
                    .error
                    .with(|e| e.as_ref().is_some_and(|s| !s.is_empty()))
            },
            move || {
                text(move || props.error.get().unwrap_or_default()).style_with(|s| {
                    s.text_color(color::muted_foreground())
                        .text_size(px(number::text_sm()))
                        .line_height(LineHeight::Points(px(number::leading_sm())))
                })
            },
        ))
        .child(when(
            move || props.has_retry.get(),
            move || {
                button()
                    .variant(ButtonVariant::Default)
                    .size(ButtonSize::Default)
                    .on_press(move || cx.emit(ViewerErrorEvent::Retry))
                    .child(text(move || props.labels.get().retry))
            },
        ))
}

/// The props of [`ViewerOverlayLayout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ViewerOverlayLayoutProps {
    /// Whether descendant `ViewerFrame`s render in titlebar/docked overlay mode.
    #[prop(default = true)]
    pub titlebar: Prop<bool>,
    /// Optional host system-row geometry for the overlay top row.
    pub system_row: Prop<Option<ViewerOverlaySystemRow>>,
    /// Descendant elements.
    pub children: Prop<Children>,
}

/// Provides overlay titlebar layout context (`ViewerFrameTitlebar`,
/// [`ViewerOverlayRow`]) to descendant viewer frames.
#[component]
pub fn ViewerOverlayLayout(props: ViewerOverlayLayoutProps) -> impl IntoElement {
    crate::node::provided(
        move || {
            provide_context(ViewerFrameTitlebar(computed(move || props.titlebar.get())));
            provide_context(ViewerOverlayRow(computed(move || props.system_row.get())));
        },
        move || view().min_h_0().flex_1().child(props.children),
    )
}

/// The props of [`ViewerEditsLayout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ViewerEditsLayoutProps {
    /// Whether descendant edit tools render in docked mode.
    #[prop(default)]
    pub docked: Prop<bool>,
    /// Descendant elements.
    pub children: Prop<Children>,
}

/// Provides viewer edits slot and docked-mode context (`ViewerEditSlot`,
/// `ViewerEditDocked`) to descendant viewers.
#[component]
pub fn ViewerEditsLayout(props: ViewerEditsLayoutProps) -> impl IntoElement {
    let slot = Target::new();
    crate::node::provided(
        move || {
            provide_context(ViewerEditSlot(computed(move || Some(slot))));
            provide_context(ViewerEditDocked(computed(move || props.docked.get())));
        },
        move || view().min_h_0().flex_1().child(props.children),
    )
}

/// Text and rich facts share the same alignment in the titlebar, menu and status bar.
pub(crate) fn frame_facts(
    facts: impl Fn() -> Vec<SharedString> + Copy + 'static,
    slots: Prop<crate::node::Nodes>,
) -> nsh_core::element::View {
    view()
        .test_id("viewer-facts")
        .ms(Length::Auto)
        .truncate()
        .ps_3()
        .tabular_nums()
        .child(dynamic(move || {
            let node = slots.with(|slots| slots.get("facts"));
            if node.is_some() {
                node.place()
            } else {
                text(move || facts().join(" · ")).into_element()
            }
        }))
}

//! SidebarTitleBar: native titlebar hit testing and system-control insets for sidebars.

use nsh_core::prelude::*;

/// The props of [`SidebarTitleBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarTitleBarProps {
    /// Test identifier.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Extra utility classes.
    pub class: Prop<Option<SharedString>>,
    /// Top inset in points (defaults to 0).
    pub top: Prop<Option<f32>>,
    /// Explicit height in points.
    pub height: Prop<Option<f32>>,
    /// Leading (left) inset in points.
    pub start: Prop<Option<f32>>,
    /// Trailing (right) inset in points.
    pub end: Prop<Option<f32>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// Native titlebar wrapper for sidebar headers.
#[component]
pub fn SidebarTitleBar(props: SidebarTitleBarProps) -> impl IntoElement {
    nsh_base::title_bar()
        .when_some(untracked(|| props.test_id.get()), |el, id| el.test_id(&id))
        .flex_row()
        .items_center()
        .gap_1()
        .style_with(move |s| {
            // The TSX library's `min-h-10 items-center gap-1 bg-frame`.
            let s = s.min_h_10().bg(crate::theme::color::frame());
            let s = s.pt(px(props.top.get().unwrap_or(0.0)));
            let s = match props.height.get() {
                Some(h) => s.h(px(h)),
                None => s,
            };
            let s = match props.start.get() {
                Some(v) => s.pl(px(v)),
                None => s,
            };
            match props.end.get() {
                Some(v) => s.pr(px(v)),
                None => s,
            }
        })
        .app_class(props.class)
        .child(props.children)
}

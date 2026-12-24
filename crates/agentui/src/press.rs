//! The root of agentui's Button: nsh-base's button, or nsh-base's toggle where
//! the Button is given `aria-pressed` (`pressed: Some(..)`). agentui sets
//! `aria-pressed` only on a toggle (ViewerTool's `pressed !== undefined`),
//! and a screen reader says a toggle on or off; nsh-base's button states
//! `selected`, `busy` and `expanded` but takes no `pressed`, which its
//! toggle states. The pressed state is also what nsh's `aria_pressed:`
//! styles follow, so a pressed tool shows agentui's look. Which one is
//! chosen when the Button is made: a Button does not turn into a toggle
//! later, as agentui's do not.

use nsh_core::prelude::*;

/// The props of [`PressButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PressButtonProps {
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Selected (`aria-current`, the current one of a set).
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Expanded or collapsed (`aria-expanded`); a toggle states none.
    pub expanded: Prop<Option<bool>>,
    /// Opens a popup (`aria-haspopup`) on a plain button.
    #[prop(default)]
    pub has_popup: Prop<bool>,
    /// Busy (`aria-busy`): what it starts is under way.
    #[prop(default)]
    pub busy: Prop<bool>,
    /// On or off (`aria-pressed`): a toggle; `None`, a plain button.
    pub pressed: Prop<Option<bool>>,
    /// Extra press area on each side, in points (`hit_slop`, 0 for none).
    #[prop(default)]
    pub hit_slop: Prop<f32>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`PressButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PressButtonEvent {
    /// It was pressed (a toggle reports the press; the app keeps its value).
    Press,
}

/// nsh-base's button, or its toggle while `pressed` is given.
#[component]
pub fn PressButton(props: PressButtonProps, cx: Scope<PressButtonEvent>) -> impl IntoElement {
    let slop = untracked(|| props.hit_slop.get());
    if untracked(|| props.pressed.get()).is_some() {
        nsh_base::toggle()
            .pressed(move || props.pressed.get().unwrap_or(false))
            .disabled(props.disabled)
            .accessibility_label(props.accessibility_label)
            .when(slop > 0.0, |e| e.hit_slop(EdgeInsets::all(px(slop))))
            .on_change(move |_: &bool| cx.emit(PressButtonEvent::Press))
            .child(props.children)
            .into_element()
    } else {
        nsh_base::button()
            .disabled(props.disabled)
            .accessibility_label(props.accessibility_label)
            .selected(props.selected)
            .expanded(props.expanded)
            .has_popup(props.has_popup)
            .busy(props.busy)
            .when(slop > 0.0, |e| e.hit_slop(EdgeInsets::all(px(slop))))
            .on_press(move || cx.emit(PressButtonEvent::Press))
            .child(props.children)
            .into_element()
    }
}

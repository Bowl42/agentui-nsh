//! NumberInput: wraps `nsh_base::NumberInput` with agentui's field look,
//! label association, compact sizing, and stepper icons.

use nsh_core::{element::ElementTarget, prelude::*};

use super::{
    icon::{IconName, IconSize, icon},
    input::InputSize,
};
use crate::theme::{color, number};

/// The props of [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberInputProps {
    /// Controlled numeric value (`None` for empty).
    pub value: Prop<Option<f64>>,
    /// Initial uncontrolled numeric value.
    pub default_value: Prop<Option<f64>>,
    /// Minimum allowed value.
    pub min: Prop<Option<f64>>,
    /// Maximum allowed value.
    pub max: Prop<Option<f64>>,
    /// Step increment (default `1`).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// No typing, stepping, or focus.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Read-only text; stepper buttons disabled.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Placeholder text when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Accessible name when no visible label names it.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Element describing the field for screen readers (in a Field, by
    /// default its FieldError while one shows, else its FieldDescription).
    pub accessibility_described_by: Prop<Option<ElementTarget>>,
    /// Visual size (`"default"` 32pt or `"sm"` 28pt).
    #[prop(default)]
    pub size: Prop<InputSize>,
    /// Invalid state styling.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Content before the field (e.g. currency sign).
    pub prefix: Prop<Option<Slot>>,
    /// Content after the field, before the stepper controls (e.g. unit).
    pub suffix: Prop<Option<Slot>>,
    /// Associated label `htmlFor` identifier.
    pub id: Prop<Option<SharedString>>,
}

/// The events of a [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberInputEvent {
    /// The parsed numeric value changed (`onChange`).
    #[args(value)]
    Change(Option<f64>),
    /// Return / Enter pressed in the field (`onSubmit`).
    #[args(value)]
    Submit(Option<f64>),
    /// Field took keyboard focus (`onFocus`).
    Focus,
    /// Field lost keyboard focus (`onBlur`).
    Blur,
}

/// Methods exposed via a ref to [`NumberInput`].
pub struct NumberInputMethods {
    inner: ComponentRef<nsh_base::NumberInput>,
}

#[methods]
impl NumberInputMethods {
    /// Moves keyboard focus into the numeric field.
    pub fn focus(&self) {
        if let Some(api) = self.inner.api::<nsh_base::NumberInputApi>() {
            api.focus();
        }
    }
}

/// Numeric input with agentui field styling, label association, and stepper controls.
#[component(methods = NumberInputMethods)]
pub fn NumberInput(props: NumberInputProps, cx: Scope<NumberInputEvent>) -> impl IntoElement {
    let inner = component_ref::<nsh_base::NumberInput>();
    cx.methods(NumberInputMethods { inner });
    let labelled = crate::label::control(
        move || props.id.get(),
        move || props.disabled.get(),
        move || {
            if let Some(api) = inner.api::<nsh_base::NumberInputApi>() {
                api.focus();
            }
        },
    );
    // Its own description, else its Field's error, else its description.
    let described = crate::label::described_by(move || props.accessibility_described_by.get());
    let place = crate::places::take::<super::field::FieldPlaces>(None, || 0, false);
    let place_node = place.as_ref().map(|(p, _)| p.node());
    let step_btn_class: SharedString =
        "flex-1 items-center justify-center px-1 rounded-(--radius-xs) hover:bg-muted active:bg-secondary disabled:opacity-50"
            .into();
    nsh_base::number_input()
        .component_ref(&inner)
        .value(props.value)
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .disabled(props.disabled)
        .readonly(props.readonly)
        .placeholder(props.placeholder)
        .accessibility_label(move || props.accessibility_label.get().or_else(|| labelled.get()))
        .accessibility_described_by(move || described.get())
        .controls_right(true)
        .when(untracked(|| props.prefix.with(Option::is_some)), |e| {
            e.prefix(props.prefix.place(|c| c))
        })
        .when(untracked(|| props.suffix.with(Option::is_some)), |e| {
            e.suffix(props.suffix.place(|c| c))
        })
        .input_class(move || {
            let size = match props.size.get() {
                InputSize::Sm => "text-(length:--text-2sm) leading-(--leading-2sm)",
                InputSize::Default => "text-(length:--text-sm) leading-(--leading-sm)",
            };
            Some(SharedString::from(format!(
                "flex-1 min-w-0 px-3 text-left text-foreground placeholder:text-muted-foreground {size}"
            )))
        })
        .controls_class("self-stretch justify-center pr-1")
        .increment_button_class(step_btn_class.clone())
        .decrement_button_class(step_btn_class)
        .increment_button(icon().name(IconName::ArrowUp01).size(IconSize::Xs))
        .decrement_button(icon().name(IconName::ArrowDown01).size(IconSize::Xs))
        .on_change(move |v: &Option<f64>| cx.emit(NumberInputEvent::Change(*v)))
        .on_submit(move |v: &Option<f64>| cx.emit(NumberInputEvent::Submit(*v)))
        .on_focus(move || cx.emit(NumberInputEvent::Focus))
        .on_blur(move || cx.emit(NumberInputEvent::Blur))
        .style_with(move |s| {
            let s = s
                .flex_row()
                .items_center()
                .border_1()
                .border_color(color::field())
                .rounded(px(number::radius_lg()))
                .bg(AdaptiveColor::TRANSPARENT);
            let s = match props.size.get() {
                InputSize::Sm => s.h_7(),
                InputSize::Default => s.h_8(),
            };
            if props.invalid.get() {
                s.border_color(color::destructive())
                    .ring(px(3.0))
                    .ring_color(color::destructive().opacity(0.2))
            } else {
                s
            }
        })
        .focus_within(|s| {
            s.ring(px(3.0)).style_with(move |s| {
                s.border_color(color::ring())
                    .ring_color(color::ring().opacity(0.5))
            })
        })
        .disabled_style(|s| {
            s.opacity(0.5)
                .style_with(move |s| s.bg(color::input().opacity(0.5)))
        })
        .when_some(place_node, |e, n| e.element_ref(&n))
        .when_some(place, |e, place| {
            e.style_with(move |s| crate::places::style(&place, s))
        })
}

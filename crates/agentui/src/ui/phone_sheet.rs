//! PhoneSheet: bottom sheet wrapper over [`super::drawer::Drawer`] with
//! agentui's phone adaptation (`title` dialog naming and `detents` snap points).

use nsh_core::prelude::*;

use super::drawer::{DrawerSize, DrawerSwipeDirection, drawer};

/// The props of [`PhoneSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhoneSheetProps {
    /// agentui's `size` (default `"default"`).
    #[prop(default)]
    pub size: Prop<DrawerSize>,
    /// The element that opens it.
    pub trigger: Prop<Option<Slot>>,
    /// Open (controlled; `defaultOpen` without it).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Accessible dialog title (optional; names the dialog when provided).
    pub title: Prop<Option<SharedString>>,
    /// Named detents (`"medium"`, `"large"`, or numeric fractions/points).
    #[prop(default)]
    pub detents: Prop<Vec<SharedString>>,
    /// The way a swipe closes it (default `"down"`).
    #[prop(default)]
    pub swipe_direction: Prop<DrawerSwipeDirection>,
    /// Explicit snap points (takes precedence over `detents` when non-empty).
    #[prop(default)]
    pub snap_points: Prop<Vec<f32>>,
    /// Shows the swipe handle at the top of a bottom sheet.
    #[prop(default)]
    pub show_swipe_handle: Prop<bool>,
    /// Over a backdrop that takes presses outside it.
    #[prop(default = true)]
    pub modal: Prop<bool>,
    /// Its test id, on its panel's content.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Classes for its panel.
    pub class: Prop<Option<SharedString>>,
    /// Its content, made each time it opens.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`PhoneSheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneSheetEvent {
    /// It opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// It is shown, its content made.
    Open,
}

#[derive(Debug, Clone, PartialEq, Props)]
struct PhoneSheetTitleNameProps {
    title: Prop<Option<SharedString>>,
}

#[component]
fn PhoneSheetTitleName(props: PhoneSheetTitleNameProps) -> impl IntoElement {
    crate::popup::naming(crate::popup::Naming::Title, move || props.title.get());
    view().hidden()
}

fn detents_to_snaps(detents: &[SharedString]) -> Vec<f32> {
    detents
        .iter()
        .filter_map(|d| match d.as_ref() {
            "medium" => Some(0.5),
            "large" => Some(0.9),
            other => other.parse::<f32>().ok(),
        })
        .collect()
}

/// Bottom sheet pattern wrapping [`Drawer`](super::drawer::Drawer).
#[component]
pub fn PhoneSheet(props: PhoneSheetProps, cx: Scope<PhoneSheetEvent>) -> impl IntoElement {
    let title = props.title;
    let snaps = move || {
        let explicit = props.snap_points.get();
        if !explicit.is_empty() {
            explicit
        } else {
            detents_to_snaps(&props.detents.get())
        }
    };
    let has_trigger = untracked(|| props.trigger.with(Option::is_some));
    let d = drawer()
        .size(props.size)
        .open(props.open)
        .default_open(props.default_open)
        .swipe_direction(props.swipe_direction)
        .snap_points(snaps)
        .show_swipe_handle(props.show_swipe_handle)
        .modal(props.modal)
        .test_id(props.test_id)
        .class(props.class)
        .on_open_change(move |open: &bool| cx.emit(PhoneSheetEvent::OpenChange(*open)))
        .on_open(move || cx.emit(PhoneSheetEvent::Open))
        .child(phone_sheet_title_name().title(title))
        .child(props.children);
    if has_trigger {
        d.trigger(props.trigger.place(|t| t))
    } else {
        d
    }
}

//! The text color an element gives the icons a caller places in it: CSS's
//! `currentColor`, which an icon of agentui follows (`<Button
//! variant="destructive"><Icon />Delete</Button>` draws a red icon). nsh
//! tints an icon by its own tone and cascades no color to images, so an
//! element whose classes set a text color and that holds a caller's
//! children provides it here (one memo per instance), and an icon given no
//! tone of its own reads it once where it is made (tools/tsx2rs/rules.md,
//! "Icon colour").

use nsh_core::prelude::*;

use crate::ui::IconTone;

/// The tone the icons inside an element take when they have none: fixed,
/// or following the element's props.
#[derive(Clone, Copy)]
pub enum Ink {
    /// A tone that does not change (a part's one text color): no memo.
    Fixed(IconTone),
    /// A tone that follows the element's props (a variant's text color).
    Bound(Memo<IconTone>),
}

impl Ink {
    /// The tone (bound when it follows props).
    pub fn get(self) -> IconTone {
        match self {
            Ink::Fixed(tone) => tone,
            Ink::Bound(tone) => tone.get(),
        }
    }
}

/// Gives the icons the caller places inside this component `tone`.
pub fn provide(tone: impl Fn() -> IconTone + 'static) {
    provide_context(Ink::Bound(computed(tone)));
}

/// Gives the icons the caller places inside this component a tone that
/// does not change: a context, no memo.
pub fn provide_fixed(tone: IconTone) {
    provide_context(Ink::Fixed(tone));
}

/// The tone of the element around this one, if it gives one.
pub fn current() -> Option<Ink> {
    use_context::<Ink>()
}

/// The side an element gives the icons a caller places in it that have no
/// size of their own (`[&_svg:not([class*='size-'])]:size-4`, a Button's;
/// `*:[svg:not([class*='size-'])]:size-6`, an alert dialog's media).
#[derive(Clone, Copy)]
pub(crate) enum IconBox {
    Fixed(f32),
    Bound(Memo<f32>),
    Addon(Prop<crate::ui::InputGroupSize>),
}

impl IconBox {
    pub(crate) fn points(self) -> f32 {
        match self {
            Self::Fixed(points) => points,
            Self::Bound(points) => points.get(),
            Self::Addon(size) if size.get() == crate::ui::InputGroupSize::Lg => 20.0,
            Self::Addon(_) => 16.0,
        }
    }
}

pub(crate) fn provide_bound_size(points: impl Fn() -> f32 + 'static) {
    provide_context(IconBox::Bound(computed(points)));
}

pub(crate) fn provide_addon_size() {
    provide_context(
        use_context::<Prop<crate::ui::InputGroupSize>>()
            .map_or(IconBox::Fixed(16.0), IconBox::Addon),
    );
}

/// Gives the icons the caller places inside this component without a size
/// a side of `points`.
pub fn provide_size(points: f32) {
    provide_context(IconBox::Fixed(points));
}

/// The side the element around this one gives its icons, if it gives one.
pub(crate) fn current_size() -> Option<IconBox> {
    use_context::<IconBox>()
}

//! agentui's size motion (`motion-size`: `--motion-size` over `--ease-ui`,
//! none where less motion is asked for) as nsh's native layout animation
//! of the next commit (React Native's `LayoutAnimation.configureNext`):
//! the platform moves the frames the commit changes, a list's rows sliding
//! to their places and those that come in or go fading.

use nsh_core::{LayoutAnimation, LayoutCurve, LayoutProperty, LayoutTransition, prelude::*};

use crate::theme::{ease, motion};

/// `motion-size`: frames move over `--motion-size` with `--ease-ui`.
pub fn size_transition() -> LayoutTransition {
    LayoutTransition::new(LayoutCurve::Bezier(ease::UI), motion::SIZE)
}

/// The frames of the next commit move as `motion-size` (a panel widening
/// from nothing, the main area giving way); views it adds or removes come
/// and go at once. Nothing where motion is reduced (agentui's
/// `prefers-reduced-motion`, `--motion-size: 0s`). Whether it animates.
pub fn animate_size() -> bool {
    if reduce_motion() {
        return false;
    }
    animate_layout(LayoutAnimation {
        update: Some(size_transition()),
        ..LayoutAnimation::default()
    });
    true
}

/// A fold opening or closing as `motion-size` (agentui's Collapsible: its
/// content's height from nothing, what is under it moving down): the rows
/// already shown slide to their places, those it shows or hides fade in or
/// out over the same time. Nothing where motion is reduced.
pub fn animate_fold() -> bool {
    if reduce_motion() {
        return false;
    }
    let fade = LayoutTransition {
        property: LayoutProperty::Opacity,
        ..size_transition()
    };
    animate_layout(LayoutAnimation {
        create: Some(fade),
        update: Some(size_transition()),
        delete: Some(fade),
    });
    true
}

pub(crate) fn hint(open: impl Fn() -> bool + 'static) -> (Signal<bool>, AnimatedValue) {
    let mounted = signal(false);
    let progress = animated_value(0.0);
    let generation = stored(0u64);
    effect(move || {
        let show = open();
        let revision = generation.get().wrapping_add(1);
        generation.replace(revision);
        if reduce_motion() {
            progress.set(if show { 1.0 } else { 0.0 });
            mounted.set(show);
        } else if show {
            mounted.set(true);
            let [x1, y1, x2, y2] = ease::ENTER;
            let _ = progress.timing(1.0, motion::FADE, Easing::Bezier(x1, y1, x2, y2));
        } else if mounted.get_untracked() {
            let [x1, y1, x2, y2] = ease::EXIT;
            let _ = progress.timing(0.0, motion::HOVER, Easing::Bezier(x1, y1, x2, y2));
            set_timeout(
                std::time::Duration::from_millis(motion::HOVER as u64),
                move || {
                    if generation.get() == revision {
                        mounted.set(false);
                    }
                },
            );
        }
    });
    (mounted, progress)
}

pub(crate) fn floating(button: impl Element, visible: Prop<Option<bool>>) -> AnyElement {
    // The entrance is optional, but visibility can become controlled after mount.
    let enter = untracked(|| visible.get().is_none() && !reduce_motion());
    let progress = enter.then(|| animated_value(0.0));
    let hidden = move || visible.get() == Some(false);
    let gone = signal(untracked(hidden));
    let generation = stored(0u64);
    effect(move || {
        let revision = generation.get().wrapping_add(1);
        generation.replace(revision);
        let hide = hidden();
        if let Some(progress) = progress {
            // Native opacity and scale bindings stay attached after the entrance.
            let target = if hide { 0.0 } else { 1.0 };
            if reduce_motion() {
                progress.set(target);
            } else {
                after_answer(move || {
                    if generation.get() == revision {
                        let [x1, y1, x2, y2] = ease::UI;
                        let curve = Easing::Bezier(x1, y1, x2, y2);
                        let _ = progress.timing(target, motion::FADE, curve);
                    }
                });
            }
        }
        if hide && !reduce_motion() && !gone.get_untracked() {
            set_timeout(
                std::time::Duration::from_millis(motion::FADE as u64),
                move || {
                    if generation.get() == revision && untracked(hidden) {
                        gone.set(true);
                    }
                },
            );
        } else {
            gone.set(hide);
        }
    });
    button
        .when_some(progress, |button, progress| {
            let scale = progress.interpolate(&[0.0, 1.0], &[0.95, 1.0]);
            button.bind_opacity(&progress).bind_scale(&scale)
        })
        .style_when(move || gone.get(), |style| style.invisible().opacity(0.0))
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_motion_is_agentuis_motion_size_on_its_ui_curve() {
        let t = size_transition();
        assert_eq!(t.duration_ms, 200.0);
        assert_eq!(t.curve, LayoutCurve::Bezier([0.2, 0.0, 0.0, 1.0]));
        assert_eq!(t.delay_ms, 0.0);
    }
}

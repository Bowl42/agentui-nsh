use std::{cell::RefCell, rc::Rc};

use nsh_core::{
    element::ComponentBuilder,
    geometry::{Along, Axis},
    prelude::*,
};

use crate::ui::resizable::{
    ResizablePanelEvent, ResizablePanelGroupEvent, ResizablePanelGroupOrientation,
    ResizablePanelGroupProps, ResizablePanelProps,
};

#[derive(Clone, Copy)]
struct Pane {
    frame: Stored<Bounds<Points>>,
    requested: Signal<Option<Points>>,
    minimum: Memo<Points>,
    maximum: Memo<Option<Points>>,
    events: Scope<ResizablePanelEvent>,
}

#[derive(Clone)]
struct Group {
    axis: Memo<Axis>,
    size: Signal<Option<Size<Points>>>,
    panes: Rc<RefCell<Vec<Pane>>>,
    disabled: Prop<bool>,
    events: Scope<ResizablePanelGroupEvent>,
}

impl Group {
    fn adjust(&self, index: usize, step: f32) {
        if self.disabled.get_untracked() {
            return;
        }
        let axis = self.axis.get_untracked();
        let mut panes = self.panes.borrow().clone();
        panes.sort_by(|left, right| {
            let at = |pane: &Pane| match axis {
                Axis::Horizontal => pane.frame.get().origin.x.0,
                Axis::Vertical => pane.frame.get().origin.y.0,
            };
            at(left).total_cmp(&at(right))
        });
        let Some(&[before, after]) = panes.get(index..index + 2) else {
            return;
        };
        let mut sizes: Vec<_> = panes
            .iter()
            .map(|pane| pane.frame.get().size.along(axis))
            .collect();
        let room = |pane: Pane, size: Points| {
            let maximum = pane.maximum.get_untracked().unwrap_or(px(f32::MAX));
            (
                (size - pane.minimum.get_untracked()).0.max(0.0),
                (maximum - size).0.max(0.0),
            )
        };
        let (shrink, grow) = room(before, sizes[index]);
        let (other_shrink, other_grow) = room(after, sizes[index + 1]);
        let delta = step.clamp(-shrink.min(other_grow), grow.min(other_shrink));
        if delta == 0.0 {
            return;
        }
        sizes[index] += px(delta);
        sizes[index + 1] -= px(delta);
        for position in [index, index + 1] {
            panes[position].requested.set(Some(sizes[position]));
            panes[position]
                .events
                .emit(ResizablePanelEvent::Resize(sizes[position]));
        }
        self.events.emit(ResizablePanelGroupEvent::Resize(sizes));
    }

    fn handle(&self, index: usize) -> View {
        let focused = signal(false);
        let group = self.clone();
        let disabled = self.disabled;
        effect(move || {
            if !focused.get() || disabled.get() {
                return;
            }
            let axis = group.axis.get();
            let keys = match axis {
                Axis::Horizontal => ["left", "right"],
                Axis::Vertical => ["up", "down"],
            };
            let rtl =
                axis == Axis::Horizontal && crate::ui::use_direction() == crate::ui::Direction::Rtl;
            let limit = if rtl { -f32::MAX } else { f32::MAX };
            for (key, step) in [
                (keys[0], -10.0),
                (keys[1], 10.0),
                ("home", -limit),
                ("end", limit),
            ] {
                let group = group.clone();
                crate::ui::direction::focused_key(key, true, move || group.adjust(index, step));
            }
        });
        // Renderer::render wraps this child in a view. Give that wrapper
        // an in-flow size so the keyboard stop spans the native hairline.
        let size = self.size;
        let axis = self.axis;
        view()
            .style_with(move |style| {
                let bounds = size.get().unwrap_or_default();
                match axis.get() {
                    Axis::Horizontal => style.w(px(1.0)).h(bounds.height),
                    Axis::Vertical => style.w(bounds.width).h(px(1.0)),
                }
            })
            .focusable(move || !disabled.get())
            // The native band owns the label, value and adjustment actions.
            // This child only supplies the keyboard stop and focus ring.
            .accessible(false)
            .disabled(disabled)
            .focus_visible(|style| {
                style
                    .ring(px(1.0))
                    .style_with(|s| s.ring_color(crate::theme::color::ring()))
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
    }
}

pub(crate) fn group(
    props: &ResizablePanelGroupProps,
    events: Scope<ResizablePanelGroupEvent>,
) -> nsh_base::ResizablePanelGroupElement {
    let orientation = props.orientation;
    let axis = computed(move || match orientation.get() {
        ResizablePanelGroupOrientation::Horizontal => Axis::Horizontal,
        ResizablePanelGroupOrientation::Vertical => Axis::Vertical,
    });
    let size = signal(None);
    let group = Group {
        axis,
        size,
        panes: Rc::default(),
        disabled: props.disabled,
        events,
    };
    provide_context(group.clone());
    nsh_base::resizable_panel_group()
        .axis(move || axis.get())
        .on_layout(move |frame: &Bounds<Points>| size.set(Some(frame.size)))
        .when(crate::platform::is_desktop(), |root| {
            root.render_handle(move |handle: &nsh_base::ResizeHandleContext| {
                group.handle(handle.index as usize)
            })
        })
}

pub(crate) fn panel(
    props: ResizablePanelProps,
    events: Scope<ResizablePanelEvent>,
) -> impl IntoElement {
    let group = use_context::<Group>();
    let dimensions = group.as_ref().map(|owner| (owner.size, owner.axis));
    let percent = move |value: Option<f32>| {
        let fraction = value?.clamp(0.0, 100.0) / 100.0;
        let (size, axis) = dimensions?;
        Some(px(size.get()?.along(axis.get()).0 * fraction))
    };
    let start = untracked(|| props.default_size.get().map(px));
    let requested = signal(None);
    let minimum = computed(move || {
        percent(props.min_size_percent.get()).unwrap_or_else(|| px(props.min_size.get()))
    });
    let maximum = computed(move || {
        percent(props.max_size_percent.get()).or_else(|| props.max_size.get().map(px))
    });
    let frame = stored(Bounds::<Points>::default());
    if let Some(owner) = group {
        owner.panes.borrow_mut().push(Pane {
            frame,
            requested,
            minimum,
            maximum,
            events,
        });
        cleanup(move || {
            owner
                .panes
                .borrow_mut()
                .retain(|pane| pane.requested != requested)
        });
    }
    nsh_base::resizable_panel()
        .size(move || {
            requested
                .get()
                .or_else(|| percent(props.default_size_percent.get()))
                .or(start)
        })
        .min_size(move || minimum.get())
        .max_size(move || maximum.get())
        .on_layout(move |bounds: &Bounds<Points>| {
            frame.replace(*bounds);
        })
        .on_resize(move |size: &Points| {
            requested.set(Some(*size));
            events.emit(ResizablePanelEvent::Resize(*size));
        })
        .child(props.children)
}

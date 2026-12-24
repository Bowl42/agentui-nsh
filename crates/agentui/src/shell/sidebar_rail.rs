//! A [`crate::ui::SidebarRail`]'s press target hosted by its
//! [`crate::ui::SidebarProvider`] after the provider's children (above
//! [`crate::ui::SidebarInset`] in hit-testing without lowering the inset's
//! `z_index`, which would put the inset ahead of the sidebar in Tab order).

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::{style::PartTestId, theme::color};

/// The rail's live press target, registered by [`bridge`] and rendered by
/// [`host_view`].
#[derive(Clone)]
struct Entry {
    bounds: Signal<Option<Bounds<Points>>>,
    test_id: Prop<Option<SharedString>>,
    label: Prop<SharedString>,
    disabled: Prop<bool>,
    offcanvas: Memo<bool>,
    on_press: Rc<dyn Fn()>,
}

/// Context provided by `SidebarProvider` so its `SidebarRail` can place its
/// non-focusable button over `SidebarInset` at the rail's exact bounds.
#[derive(Clone, Copy)]
pub struct RailHost {
    origin: Signal<Point<Points>>,
    entry: Signal<Option<Entry>>,
}

/// Provides a [`RailHost`] in the current `SidebarProvider` and returns it for
/// [`host_view`].
pub fn provide() -> RailHost {
    let host = RailHost {
        origin: signal(Point::default()),
        entry: signal_with(None, SignalEquals::Never),
    };
    provide_context(host);
    host
}

/// Placed as the last child of `SidebarProvider` (after `SidebarInset`):
/// measures the provider's origin and renders the rail's non-focusable button
/// at the rail's exact screen coordinates.
pub fn host_view(host: RailHost) -> AnyElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .accessible(false)
        .on_layout(move |b: &Bounds<Points>| {
            if host.origin.get_untracked() != b.origin {
                host.origin.set(b.origin);
            }
        })
        .child(when(
            move || host.entry.with(Option::is_some),
            move || {
                let entry = host
                    .entry
                    .with_untracked(|e| e.clone())
                    .expect("checked some");
                let on_press = entry.on_press.clone();
                view()
                    .part_test_id(entry.test_id)
                    .pointer_events(PointerEvents::BoxNone)
                    .absolute()
                    .style_with(move |s| {
                        let Some(b) = entry.bounds.get() else {
                            return s.hidden();
                        };
                        let o = host.origin.get();
                        s.left(px(b.origin.x.0 - o.x.0))
                            .top(px(b.origin.y.0 - o.y.0))
                            .w(px(b.size.width.0))
                            .h(px(b.size.height.0))
                    })
                    .child(
                        nsh_base::button()
                            .size_full()
                            .focusable(false)
                            .pointer_events(PointerEvents::Auto)
                            .disabled(entry.disabled)
                            .accessibility_label(move || Some(entry.label.get()))
                            .tooltip(
                                crate::ui::tooltip::tooltip()
                                    .child(nsh_core::prelude::text(move || entry.label.get())),
                            )
                            .on_press(move || on_press())
                            .hover(move |s| {
                                s.style_with(move |s| {
                                    if entry.offcanvas.get() {
                                        s.bg(color::sidebar())
                                    } else {
                                        s
                                    }
                                })
                            }),
                    )
            },
        ))
        .into_element()
}

/// Placed inside `SidebarRail`'s layout probe: measures its exact bounds and
/// registers the rail's button on the enclosing [`RailHost`].
pub fn bridge(
    test_id: Prop<Option<SharedString>>,
    label: Prop<SharedString>,
    disabled: Prop<bool>,
    offcanvas: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    let bounds = signal(None::<Bounds<Points>>);
    let offcanvas = computed(offcanvas);
    if let Some(host) = use_context::<RailHost>() {
        host.entry.set(Some(Entry {
            bounds,
            test_id,
            label,
            disabled,
            offcanvas,
            on_press: Rc::new(on_press),
        }));
        cleanup(move || {
            let _ = host.entry.try_set(None);
        });
    }
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .on_layout(move |b: &Bounds<Points>| {
            if bounds.get_untracked() != Some(*b) {
                bounds.set(Some(*b));
            }
        })
        .into_element()
}

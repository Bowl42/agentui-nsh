//! CoverPage and its parts: agentui's `src/components/cover-page.tsx`,
//! written by hand: base-ui's Dialog as a page over the window on a touch-first
//! screen, held by its trigger as the crate's Dialog is (crate::popup's
//! `modal`, `ModalPlace::Cover`): its content clear of the notch and the
//! home indicator, no backdrop, Escape and Back close it. agentui's
//! `useCoverPlace` measures the pane it covers and the visual viewport;
//! here nsh's dialog layer is the window's, and a `CoverPageContainer`
//! (AgentApp's main area) places the page over its box, measured in the
//! window as it is laid out (or a `container` box given). Registered for
//! TSX through a face over these parts (gallery/cover-page-face.tsx).
// tsx2rs-override: src/components/cover-page.tsx#CoverPage
// source-sha256: 7ab83a8e251b6caa8e090ff69a5e8a5d4ca750c49b734bb40c60e1ff68e7fdd4
// source-rev: 00d0a93

use nsh_core::{LineHeight, prelude::*};

use crate::popup::PopupParts;
use crate::scroll::scroll;

use crate::{
    style::PartTestId,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant},
        icon::{IconName, glyph_stroked},
    },
};

/// What the CoverPages opened inside it cover (agentui's
/// `CoverPageContainerContext`): a pane's box in the window, measured as
/// it is laid out; `None` until then (the window).
#[derive(Clone, Copy)]
pub struct CoverContainer {
    /// The pane's box in the window.
    pub area: Signal<Option<Bounds<Points>>>,
    /// Its corners' radius, a card's: the page's too (agentui's
    /// `useBox`'s `radius`); its provider sets it.
    pub radius: Signal<f32>,
    element: ElementRef,
}

impl CoverContainer {
    /// A container for the element `element` will be put on; provided to
    /// what is made after it in this owner.
    pub fn provide(element: ElementRef) -> Self {
        let c = Self {
            area: signal(None),
            radius: signal(0.0),
            element,
        };
        provide_context(c);
        c
    }

    /// Measures the element again: give it to its `on_layout`.
    pub fn measure(self) {
        spawn(async move {
            if let Some(m) = self.element.measure().await {
                let at = Bounds {
                    origin: m.page,
                    size: m.frame.size,
                };
                if self.area.get_untracked() != Some(at) {
                    self.area.set(Some(at));
                }
            }
        });
    }
}

/// The props of [`CoverPageContainer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageContainerProps {
    /// The pane: what its CoverPages cover.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageContainer`: the CoverPages opened inside it cover
/// it (a pane: on a wide screen the rest stays in sight), not the window.
/// agentui's takes the element; here it is the view holding its children
/// (`flex-1`, as a pane).
#[component]
pub fn CoverPageContainer(props: CoverPageContainerProps) -> impl IntoElement {
    let element = element_ref();
    let container = CoverContainer::provide(element);
    view()
        .flex_1()
        .min_h_0()
        .element_ref(&element)
        .on_layout(move |_: &Bounds<Points>| container.measure())
        .child(props.children)
}

/// The props of [`CoverPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageProps {
    /// Open (controlled; `defaultOpen` without it).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The element that opens it (agentui's `CoverPageTrigger`).
    pub trigger: Prop<Option<Slot>>,
    /// Its test id; its content is `<testID>:content` (default `cover-page`).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// The pane it covers, in the window's points (agentui's
    /// `CoverPageContainer`, whose box it measures; port-only: the box
    /// given); none, the window.
    pub container: Prop<Option<CoverPageBox>>,
    /// The app shell's insets (agentui's `--agent-app-titlebar-top`,
    /// `--agent-app-titlebar-end` and `--agent-app-inset-bottom`): the
    /// system row its header clears at the window's top, the room at the
    /// row's end, and the shell's chrome at the bottom.
    #[prop(default)]
    pub system_insets: Prop<CoverPageInsets>,
    /// The on-screen keyboard's height in points (port-only; unset, nsh's
    /// `keyboard_height()`): what scrolls ends at its top.
    pub keyboard: Prop<Option<f32>>,
    /// Its content (agentui's `CoverPageContent`'s), made each time it opens.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// A pane's box in the window, in points.
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct CoverPageBox {
    /// Its left edge.
    pub x: f32,
    /// Its top edge.
    pub y: f32,
    /// Its width.
    pub width: f32,
    /// Its height.
    pub height: f32,
    /// Its corners' radius, a card's: the page's too.
    #[prop(skip_none)]
    pub radius: Option<f32>,
}

/// The app shell's insets a page keeps clear of (each unset: none, the top
/// the safe area's).
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct CoverPageInsets {
    /// The system row's content top (`--agent-app-titlebar-top`).
    pub top: Option<f32>,
    /// The room the row's end leaves for the system's items
    /// (`--agent-app-titlebar-end`).
    pub end: Option<f32>,
    /// The shell's chrome at the bottom (`--agent-app-inset-bottom`).
    pub bottom: Option<f32>,
}

/// The room a page's header leaves at its end (agentui's
/// `--cover-page-end`), for its parts.
#[derive(Clone, Copy)]
struct CoverEnd(Memo<f32>);

/// The events of a [`CoverPage`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CoverPageEvent {
    /// It opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
    /// It is shown, its content made (base-ui's `initialFocus`).
    Open,
}

/// agentui's `CoverPage` with its `CoverPageContent`: a page over the
/// window, a modal dialog, `bg-popover`, its header, search, body and
/// footer stacked.
#[component]
pub fn CoverPage(props: CoverPageProps, cx: Scope<CoverPageEvent>) -> impl IntoElement {
    let popup = crate::popup::Popup::held(
        move || props.open.get(),
        untracked(|| props.default_open.get()),
        move |open| cx.emit(CoverPageEvent::OpenChange(open)),
        false,
    );
    let id = untracked(|| props.test_id.get()).unwrap_or_else(|| "cover-page".into());
    let given = use_context::<crate::popup::KeyboardInset>();
    let container = use_context::<CoverContainer>();
    let keyboard = move || {
        props
            .keyboard
            .get()
            .or_else(|| given.map(|k| k.0.get()))
            .unwrap_or_else(|| keyboard_height().0)
    };
    // agentui's `useCoverPlace`: the pane's box (else the window's), cut to
    // what the keyboard leaves, clear of the system row and the home
    // indicator where it reaches them.
    let place = computed(move || {
        let win = window();
        let (w, h) = (win.width.0, win.height.0);
        let pane = props
            .container
            .get()
            .or_else(|| {
                container.and_then(|c| {
                    c.area.get().map(|a| CoverPageBox {
                        x: a.origin.x.0,
                        y: a.origin.y.0,
                        width: a.size.width.0,
                        height: a.size.height.0,
                        radius: Some(c.radius.get()),
                    })
                })
            })
            .unwrap_or(CoverPageBox {
                x: 0.0,
                y: 0.0,
                width: w,
                height: h,
                radius: None,
            });
        let shell = use_context::<super::agent_app::Layout>().and_then(|l| l.titlebar_insets.get());
        let insets = props.system_insets.get();
        let top_in = insets
            .top
            .or_else(|| shell.and_then(|i| i.top.map(|v| v as f32)));
        let bottom_in = insets
            .bottom
            .or_else(|| shell.and_then(|i| i.bottom.map(|v| v as f32)));
        let end_in = insets
            .end
            .or_else(|| shell.and_then(|i| i.end.map(|v| v as f32)));
        let safe = safe_area();
        let top = pane.y.max(0.0);
        let bottom = (pane.y + pane.height).min(h - keyboard());
        let at_end = top <= 0.0 && pane.x + pane.width >= w - 1.0;
        (
            CoverPageBox {
                x: pane.x,
                y: top,
                width: pane.width,
                height: (bottom - top).max(0.0),
                // A card's corners, as the pane's.
                radius: pane.radius,
            },
            (top_in.unwrap_or(safe.top.0) - top).max(0.0),
            (bottom_in.unwrap_or(0.0).max(safe.bottom.0) - (h - bottom)).max(0.0),
            if at_end { end_in.unwrap_or(0.0) } else { 0.0 },
        )
    });
    let end = CoverEnd(computed(move || place.get().3));
    view()
        .child(crate::popup::held_trigger(popup, props.trigger, false))
        .child(crate::popup::modal(
            Some(popup),
            crate::popup::ModalLook {
                alert: false,
                backdrop: "",
                backdrop_id: props.test_id,
            },
            || crate::popup::ModalPlace::Cover,
            move || cx.emit(CoverPageEvent::Open),
            move |_| {
                provide_context(end);
                view()
                    .popup_modal()
                    .absolute()
                    .style_with(move |s| {
                        let (b, top, bottom, _) = place.get();
                        s.rounded(px(b.radius.unwrap_or(0.0)))
                            .overflow_hidden()
                            .left(px(b.x))
                            .top(px(b.y))
                            .w(px(b.width))
                            .h(px(b.height))
                            .pt(px(top))
                            .pb(px(bottom))
                            .bg(color::popover())
                            .text_size(px(number::text_sm()))
                            .line_height(LineHeight::Points(px(number::leading_sm())))
                            .text_color(color::popover_foreground())
                    })
                    .child(
                        view()
                            .test_id(&format!("{id}:content"))
                            .flex_1()
                            .min_h_0()
                            .flex_col()
                            .overflow_hidden()
                            .child(props.children),
                    )
                    .into_element()
            },
        ))
}

/// The props of [`CoverPageHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageHeaderProps {
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Its content: Back or a start action, the title, an end action.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageHeader`: 56 points that stay, its start, its title
/// in the middle whatever is either side, its end (a grid of
/// `minmax(max-content,1fr) minmax(0,auto) minmax(max-content,1fr)`: here
/// the title's sides each take an equal share, `CoverPageAction`'s place).
#[component]
pub fn CoverPageHeader(props: CoverPageHeaderProps) -> impl IntoElement {
    let end = use_context::<CoverEnd>();
    view()
        .part_test_id(props.test_id)
        .flex_row()
        .h_14()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .border_b_1()
        .pl_2()
        .style_with(move |s| {
            s.pr(px(8.0 + end.map_or(0.0, |e| e.0.get())))
                .border_color(color::border())
        })
        .child(props.children)
}

/// The props of [`CoverPageAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageActionProps {
    /// At the header's start, in place of `CoverPageBack`.
    #[prop(default)]
    pub start: Prop<bool>,
    /// Its buttons.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageAction`: at the header's end (or its start), a
/// button or two.
#[component]
pub fn CoverPageAction(props: CoverPageActionProps) -> impl IntoElement {
    view()
        .flex_row()
        .flex_1()
        .items_center()
        .gap_1()
        .style_with(move |s| {
            if props.start.get() {
                s.justify_start()
            } else {
                s.justify_end()
            }
        })
        .child(props.children)
}

/// The props of [`CoverPageTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageTitleProps {
    /// Its words, the page's dialog's name.
    pub text: Prop<SharedString>,
}

/// agentui's `CoverPageTitle`: in the header's middle, cut short where it
/// is long; the page's name.
#[component]
pub fn CoverPageTitle(props: CoverPageTitleProps) -> impl IntoElement {
    crate::popup::naming(crate::popup::Naming::Title, move || Some(props.text.get()));
    nsh_core::prelude::text(move || props.text.get())
        .role(AccessibilityRole::Header)
        .flex_shrink(1.0)
        .min_w_0()
        .truncate()
        .text_center()
        .font_weight(FontWeight::MEDIUM)
        .style_with(|s| {
            s.text_size(px(number::text_base()))
                .line_height(LineHeight::Points(px(number::leading_base())))
                .text_color(color::foreground())
        })
}

/// The props of [`CoverPageBack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageBackProps {
    /// Its name: "Back", or "Close".
    #[prop(default = "Back".into())]
    pub label: Prop<SharedString>,
}

/// agentui's `CoverPageBack`: an arrow at the header's start, named; it
/// closes the page.
#[component]
pub fn CoverPageBack(props: CoverPageBackProps) -> impl IntoElement {
    let popup = crate::popup::Popup::current();
    view().flex_row().flex_1().child(
        crate::ui::button::button()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .accessibility_label(move || Some(props.label.get()))
            .on_press(move || {
                if let Some(p) = popup {
                    p.set_open(false)
                }
            })
            .child(glyph_stroked(|| IconName::ArrowLeft01, None, "2").size(px(16.0))),
    )
}

/// The props of [`CoverPageClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageCloseProps {
    /// The element it renders as (base-ui's `render`), a press on which
    /// closes the page; without one, a button holding its children.
    pub render: Prop<Option<Slot>>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageClose`.
#[component]
pub fn CoverPageClose(props: CoverPageCloseProps) -> impl IntoElement {
    crate::popup::close(crate::popup::Popup::current(), props.render, props.children)
}

/// The props of [`CoverPageBody`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageBodyProps {
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// What scrolls.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageBody`: what scrolls, to the page's foot.
#[component]
pub fn CoverPageBody(props: CoverPageBodyProps) -> impl IntoElement {
    scroll()
        .part_test_id(props.test_id)
        .min_h_0()
        .flex_1()
        .outline_none()
        .child(props.children)
}

/// The props of [`CoverPageSearch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageSearchProps {
    /// A search field.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageSearch`: a search field's place under the header.
#[component]
pub fn CoverPageSearch(props: CoverPageSearchProps) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .border_b_1()
        .p_2()
        .style_with(|s| s.border_color(color::border()))
        .child(props.children)
}

/// The props of [`CoverPageFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoverPageFooterProps {
    /// A line about what scrolls, or its buttons.
    pub children: Prop<Children>,
}

/// agentui's `CoverPageFooter`: under what scrolls, kept in sight.
#[component]
pub fn CoverPageFooter(props: CoverPageFooterProps) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .border_t_1()
        .px_4()
        .py_3()
        .style_with(|s| s.border_color(color::border()))
        .child(props.children)
}

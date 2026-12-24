//! ComposerSelect and its parts: agentui's `src/components/composer-select.tsx`,
//! written by hand: a
//! choice of one from a composer's toolbar. Its list opens 8 points above
//! the composer (crate::popup's anchored overlay, by the trigger outside
//! a composer), as a sheet from the bottom on a phone or any touch-first
//! screen (crate::popup's drawer), or, with `page` on a touch-first
//! screen, as a page over the window (crate::popup's cover modal).
//! agentui finds its items in the DOM (`querySelectorAll`) to count them,
//! filter them, move the focus among them and choose the first; here each
//! item tells its list it is there, with its words, as it is made.
// tsx2rs-override: src/components/composer-select.tsx#ComposerSelect
// source-sha256: 0a16ba21d44621e1958fc5bdf67d77cc2b3eab55971222133d34d9764b7e5c08
// source-rev: 00d0a93

use std::rc::Rc;

use nsh_core::{
    LineHeight, LiveRegion,
    element::{Idiom, StyleRefinement},
    keymap::When,
    prelude::*,
};

use crate::scroll::scroll;
use crate::{
    platform::{idiom, is_desktop},
    popup::{Popup, PopupParts},
    style::PartTestId,
    theme::{color, number},
    ui::{
        button::ButtonSize,
        icon::{IconName, IconTone, glyph_stroked},
    },
};

/// Why a select opened or closed, as base-ui tells it.
pub mod reason {
    /// Its trigger was pressed (or a folded composer's row).
    pub const TRIGGER_PRESS: &str = "trigger-press";
    /// An item was chosen.
    pub const ITEM_PRESS: &str = "item-press";
    /// Escape, or a sheet's Done.
    pub const ESCAPE_KEY: &str = "escape-key";
    /// A press outside it.
    pub const OUTSIDE_PRESS: &str = "outside-press";
    /// A sheet's or page's own close (Done, Back, a swipe).
    pub const CLOSE_PRESS: &str = "close-press";
}

/// What a ComposerSelect's parts share (agentui's
/// `ComposerSelectContextValue`).
#[derive(Clone, Copy)]
pub struct ComposerSelectCx {
    /// A sheet from the bottom: on a phone, or any touch-first screen.
    pub phone: bool,
    /// A touch-first screen: no text field takes the focus as it opens.
    pub touch: bool,
    /// A page over the window, on a touch-first screen, for `page`.
    pub page: bool,
    /// The popup: its anchor is the trigger.
    pub popup: Popup,
    value: Memo<Option<SharedString>>,
    choose: Stored<Rc<dyn Fn(SharedString)>>,
    reason: Stored<Option<&'static str>>,
    title: Signal<SharedString>,
    /// The content's ask to focus its list's pick once one is made.
    want: Stored<Option<Signal<bool>>>,
    /// Escape stays in the content (it goes back a page): the trigger does
    /// not take the focus.
    stays: Stored<Option<Rc<dyn Fn() -> bool>>>,
}

impl ComposerSelectCx {
    /// The select around the caller, if any.
    pub fn current() -> Option<Self> {
        use_context::<Self>()
    }

    /// The item chosen, by its value.
    pub fn value(self) -> Option<SharedString> {
        self.value.get()
    }

    /// Chooses `value` and closes.
    pub fn choose(self, value: SharedString) {
        let choose = self.choose.with(|c| c.clone());
        choose(value);
    }

    /// Opens or closes it, saying why.
    pub fn set_open(self, open: bool, why: &'static str) {
        self.reason.replace(Some(why));
        self.popup.set_open(open);
        self.reason.replace(None);
    }

    /// Escape, while `stays` says so, is the content's (a page going back):
    /// the focus is not given back to the trigger.
    pub fn escape_stays(self, stays: impl Fn() -> bool + 'static) {
        self.stays.replace(Some(Rc::new(stays)));
    }

    /// The next list made in its content takes the keyboard focus (its
    /// search, or its chosen item), as it does when the content opens: a
    /// page turned in it (agentui's ModelPicker's `go`).
    pub fn focus_list(self) {
        if let Some(w) = self.want.with(|w| *w) {
            w.set(true);
        }
    }

    /// Its content's title (its row's words in a folded composer's sheet).
    pub fn title(self) -> SharedString {
        self.title.get()
    }
}

fn select_cx() -> ComposerSelectCx {
    ComposerSelectCx::current().expect("ComposerSelect parts must be used within a ComposerSelect.")
}

/// The props of [`ComposerSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectProps {
    /// The item chosen, by its `value`.
    pub value: Prop<Option<SharedString>>,
    /// Open (controlled; `defaultOpen` without it).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// On a touch-first screen, a page over the window (`CoverPage`), its
    /// search under its header, rather than a sheet: for a list with a
    /// search, or a long one.
    #[prop(default)]
    pub page: Prop<bool>,
    /// Its trigger and its content.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerSelect`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerSelectEvent {
    /// An item was chosen (`onValueChange`).
    #[args(value)]
    ValueChange(SharedString),
    /// It opened or closed, and why (`onOpenChange`): `"trigger-press"`,
    /// `"item-press"`, `"escape-key"`, `"outside-press"`, `"close-press"`.
    #[args(open, reason)]
    OpenChange(bool, SharedString),
}

/// agentui's `ComposerSelect`: a choice of one from a composer's toolbar,
/// a mode, an agent, a model. Its trigger says the choice; its list opens
/// over the composer, or as a sheet from the bottom on a phone (or any
/// touch-first screen), with a title and Done; choosing an item closes it.
/// With `page` on a touch-first screen, a page over the window instead.
#[component]
pub fn ComposerSelect(
    props: ComposerSelectProps,
    cx: Scope<ComposerSelectEvent>,
) -> impl IntoElement {
    let touch = !is_desktop();
    let phone = matches!(idiom(), Idiom::Phone) || touch;
    let page = touch && untracked(|| props.page.get());
    let reason: Stored<Option<&'static str>> = stored(None);
    let held: Stored<Option<Popup>> = stored(None);
    let stays: Stored<Option<Rc<dyn Fn() -> bool>>> = stored(None);
    let popup = Popup::root(
        move || props.open.get(),
        untracked(|| props.default_open.get()),
        move |open| {
            let why = reason.with(|r| *r).unwrap_or_else(|| {
                if open {
                    reason::TRIGGER_PRESS
                } else if held.with(|p| p.is_some_and(|p| p.closed_outside())) {
                    reason::OUTSIDE_PRESS
                } else {
                    reason::ESCAPE_KEY
                }
            });
            // Escape gives the keyboard focus back to the trigger too, at once
            // (an overlay's cancel is answered with its close), but where the
            // content keeps it (ModelPicker's Escape going back a page).
            if !open
                && why == reason::ESCAPE_KEY
                && !touch
                && !stays.with(|s| s.as_ref().is_some_and(|f| f()))
                && let Some(p) = held.with(|p| *p)
            {
                p.anchor.focus();
            }
            cx.emit(ComposerSelectEvent::OpenChange(
                open,
                SharedString::from(why),
            ));
        },
    );
    held.replace(Some(popup));
    // A choice from the keyboard or a press gives the keyboard focus back to
    // the trigger (base-ui's `finalFocus`), so Space opens it again.
    let choose: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        cx.emit(ComposerSelectEvent::ValueChange(next));
        reason.replace(Some(reason::ITEM_PRESS));
        popup.set_open(false);
        reason.replace(None);
        // In the commit that closes it: a focus asked for there outranks the
        // popup's own giving back (to where a pointer found it).
        if !touch {
            popup.anchor.focus();
        }
    });
    provide_context(ComposerSelectCx {
        phone,
        touch,
        page,
        popup,
        value: computed(move || props.value.get()),
        choose: stored(choose),
        reason,
        title: signal(SharedString::default()),
        want: stored(None),
        stays,
    });
    view().min_w_0().flex_shrink(1.0).child(props.children)
}

/// The props of [`ComposerSelectTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectTriggerProps {
    /// Whether a chevron follows the choice (default true).
    #[prop(default = true)]
    pub chevron: Prop<bool>,
    /// Icon beside the title of the folded toolbar row.
    pub row_icon: Prop<Option<IconName>>,
    /// A form's field, as a `Select`'s trigger (outlined, 32 points, the
    /// choice in the text's colour, the up-and-down chevron at its end).
    #[prop(default)]
    pub field: Prop<bool>,
    /// A tooltip over it where a pointer rests; none on a touch screen.
    pub tooltip: Prop<Option<SharedString>>,
    /// Unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it: the choice too ("Mode: Plan").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// In the destructive colour (agentui's `data-tone=destructive` on a
    /// mode picker's trigger), its icons too.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Classes after its own.
    pub class: Prop<Option<SharedString>>,
    /// The choice: an icon, a `ComposerSelectValue`.
    pub children: Prop<Children>,
}

/// agentui's Button, ghost, as nsh-base's button (the crate's Button's
/// look: ui::button's `Ghost` and its size `sm` or default): the base the
/// triggers' looks go over.
/// [`ghost_button`]'s look on a pressable builder (nsh-base's button, or
/// crate::press's, a toggle where it is given `pressed`): a macro, as the
/// two builders share no trait for their states' styles.
macro_rules! ghost_look {
    ($e:expr, $small:expr) => {{
        let small: bool = $small;
        $e
        .style_with(move |s| {
            let s = s
                .text_color(color::foreground())
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(px(number::radius_lg()))
                .border_1()
                .border_color(AdaptiveColor::TRANSPARENT)
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .outline_none()
                .expanded(|s| s.bg(color::muted()).text_color(color::foreground()));
            if small {
                s.h_7()
                    .gap_1()
                    .rounded(px(number::radius_md()))
                    .px_2()
                    .text_size(px(number::text_2sm()))
                    .line_height(LineHeight::Points(px(number::leading_2sm())))
            } else {
                s.h_8().gap_2().px_3()
            }
        })
        .focus_visible(|s| {
            s.ring(px(3.0)).style_with(|s| {
                s.border_color(color::ring())
                    .ring_color(color::ring().opacity(0.5))
            })
        })
        .disabled_style(|s| s.pointer_events(PointerEvents::None).opacity(0.5))
    }};
}

fn ghost_button(small: bool) -> nsh_base::ButtonElement {
    ghost_look!(nsh_base::button(), small)
}

/// ui::button's `Ghost` under the pointer.
fn ghost_hover(s: StyleRefinement) -> StyleRefinement {
    s.bg(color::muted())
        .text_color(color::foreground())
        .dark(|s| s.bg(color::muted().opacity(0.5)))
}

/// agentui's `quietPill`: a trigger's look, a quiet pill, 28 points, 13
/// points, grey, darker under the pointer and while open; 36 on a phone.
/// [`quiet_pill`]'s look on a pressable builder (see [`ghost_look`]).
macro_rules! quiet_look {
    ($e:expr, $destructive:expr) => {{
        let destructive = $destructive;
    let phone = matches!(idiom(), Idiom::Phone);
    let ink = move |on: bool| {
        if destructive() {
            color::destructive()
        } else if on {
            color::foreground()
        } else {
            color::muted_foreground()
        }
    };
    ghost_look!($e, true)
        .style_with(move |s| {
            let s = s
                .min_w_0()
                .flex_shrink(1.0)
                .gap_1()
                .px_2()
                .rounded(px(number::radius_md()))
                .font_weight(FontWeight::NORMAL)
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
                .text_color(ink(false))
                .expanded(move |s| s.text_color(ink(true)));
            if phone {
                s.h_9()
                    .px_3()
                    .text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())))
            } else {
                s
            }
        })
        .hover(move |s| s.style_with(move |s| ghost_hover(s).text_color(ink(true))))
    }};
}

fn quiet_pill(destructive: impl Fn() -> bool + Copy + 'static) -> nsh_base::ButtonElement {
    quiet_look!(nsh_base::button(), destructive)
}

/// agentui's `fieldTrigger`: a `Select`'s trigger's look, the choice cut
/// short.
fn field_trigger() -> nsh_base::ButtonElement {
    ghost_button(false)
        .style_with(|s| {
            s.flex_row()
                .h_8()
                .min_w_0()
                .flex_shrink(1.0)
                .justify_start()
                .gap_2()
                .py_2()
                .pr_2()
                .pl_3()
                .rounded(px(number::radius_lg()))
                .border_color(color::field())
                .bg(AdaptiveColor::TRANSPARENT)
                .font_weight(FontWeight::NORMAL)
                .text_size(px(number::text_sm()))
                .line_height(LineHeight::Points(px(number::leading_sm())))
                .text_color(color::foreground())
                .expanded(|s| s.bg(AdaptiveColor::TRANSPARENT))
        })
        .hover(|s| {
            s.style_with(|s| {
                s.bg(AdaptiveColor::TRANSPARENT)
                    .dark(|s| s.bg(color::input().opacity(0.3)))
            })
        })
}

/// Children a button holds, a bare string wrapped in a text (nsh-base's
/// button lays out views).
fn text_children(
    children: Prop<Children>,
) -> impl Fn(nsh_base::ButtonElement) -> nsh_base::ButtonElement {
    move |e| {
        e.children_each(children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .truncate()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
    }
}

/// agentui's `ComposerSelectTrigger`: a button of the composer's toolbar,
/// the choice, then a chevron. Name it with the choice too: "Mode: Plan".
#[component]
pub fn ComposerSelectTrigger(props: ComposerSelectTriggerProps) -> impl IntoElement {
    let select = select_cx();
    let popup = select.popup;
    let destructive = move || props.destructive.get();
    let ink = move || {
        if destructive() {
            IconTone::Destructive
        } else {
            IconTone::Subtle
        }
    };
    crate::ink::provide(ink);
    crate::ink::provide_size(14.0);
    let field = untracked(|| props.field.get());
    if !field && let Some(toolbar) = use_context::<super::composer::Toolbar>() {
        let entry = super::composer::SelectRow {
            select,
            disabled: props.disabled,
            icon: props.row_icon,
            value_icon: use_context::<ModeIcon>().map(|icon| icon.0),
            value: signal(None),
        };
        provide_context(entry);
        let pinned = use_context::<super::composer::Pinned>();
        effect(move || {
            if pinned.is_some_and(|line| !line.0.get()) {
                return;
            }
            toolbar.rows.update(|rows| rows.push(entry));
            cleanup(move || {
                if let Some(mut rows) = toolbar.rows.try_get() {
                    rows.retain(|row| *row != entry);
                    toolbar.rows.try_set(rows);
                }
            });
        });
    }
    let button = if field {
        field_trigger()
    } else {
        quiet_pill(destructive)
    }
    .disabled(props.disabled)
    .accessibility_label(props.accessibility_label)
    .on_press(move || {
        let open = !popup.is_open();
        select.set_open(open, reason::TRIGGER_PRESS);
    });
    let tooltip = (!select.phone)
        .then(|| untracked(|| props.tooltip.get()))
        .flatten();
    let button = match tooltip {
        Some(words) => button.tooltip(crate::ui::tooltip::tooltip().child(text(words))),
        None => button,
    };
    text_children(props.children)(
        button
            .element_ref(&popup.anchor)
            .expanded(move || Some(popup.is_open()))
            .has_popup(true)
            .part_test_id(props.test_id)
            .app_class(props.class),
    )
    .child(when(
        move || props.field.get(),
        move || {
            glyph_stroked(|| IconName::UnfoldMore, Some(IconTone::Muted), "2")
                .size_4()
                .ms(Length::Auto)
        },
    ))
    .child(when(
        move || !props.field.get() && props.chevron.get(),
        move || glyph_stroked(|| IconName::ArrowDown01, None, "2").size_3(),
    ))
}

/// The props of [`ComposerSelectValue`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectValueProps {
    /// Its words (TSX: string children, through the face).
    pub text: Prop<Option<SharedString>>,
    /// Hidden (agentui's `@max-lg/composer-toolbar:hidden`, where the
    /// toolbar is narrow).
    #[prop(default)]
    pub hidden: Prop<bool>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `ComposerSelectValue`: its words for a value, in the
/// trigger, cut short where there is no room.
#[component]
pub fn ComposerSelectValue(props: ComposerSelectValueProps) -> impl IntoElement {
    let row = use_context::<super::composer::SelectRow>();
    if let Some(entry) = row {
        effect(move || entry.value.set(props.text.get()));
    }
    text(move || props.text.get().unwrap_or_default())
        .min_w_0()
        .flex_shrink(1.0)
        .truncate()
        .style_when(move || props.hidden.get(), |s| s.hidden())
        .child(props.children)
}

/// The props of [`ComposerSelectContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectContentProps {
    /// Its name; the sheet's title on a phone.
    pub title: Prop<SharedString>,
    /// The sheet's button that closes it, on a phone.
    #[prop(default = "Done".into())]
    pub done_label: Prop<SharedString>,
    /// The page's button that closes it, its arrow's name (`page`).
    #[prop(default = "Back".into())]
    pub back_label: Prop<SharedString>,
    /// The page's own header (`page`), a `CoverPageHeader`, in place of
    /// its back arrow and title.
    pub page_header: Prop<Option<Slot>>,
    /// Under the list, past a hairline, kept in sight while the list
    /// scrolls: a line of small grey text about the choice.
    pub footer: Prop<Option<Slot>>,
    /// The popup's width class (`w-84`), say; not the sheet's.
    pub class: Prop<Option<SharedString>>,
    /// Its test id, on the popup (the sheet's or page's content).
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// The list, and what goes with it; made each time it opens.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`ComposerSelectContent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerSelectContentEvent {
    /// It is shown, its content made: focusing a ref in it here moves the
    /// keyboard focus in (agentui's `initialFocus`), else the list's chosen
    /// item or search has it.
    Open,
}

/// The list's focus as the content opens: what the list registers, and
/// whether the content's caller took it.
#[derive(Clone, Copy)]
struct OpenFocus {
    /// The list's own pick (its search, or its tabbable item).
    target: Signal<Option<ElementRef>>,
}

/// agentui's `ComposerSelectContent`: what opens, 8 points above the
/// composer (not over its text) and its start at the trigger's, or a sheet
/// from the bottom on a phone with its title and a Done button, or a page
/// with Back and its title.
#[component]
pub fn ComposerSelectContent(
    props: ComposerSelectContentProps,
    cx: Scope<ComposerSelectContentEvent>,
) -> impl IntoElement {
    let select = select_cx();
    let popup = select.popup;
    effect(move || select.title.set(props.title.get()));
    let focus = OpenFocus {
        target: signal(None),
    };
    // As it opens, the list's pick takes the focus once the list made it
    // (agentui's `initialFocus`), unless the app's `Open` moved it in.
    let want = signal(false);
    select.want.replace(Some(want));
    effect(move || {
        if !want.get() || focus.target.with(Option::is_none) {
            return;
        }
        want.set(false);
        // By the answer every item has told the list it is there.
        after_answer(move || {
            if let Some(t) = focus.target.try_get().flatten() {
                t.focus();
            }
        });
    });
    let opened = move || {
        cx.emit(ComposerSelectContentEvent::Open);
        want.set(true);
    };
    let body = move || {
        provide_context(focus);
        view()
            .flex_col()
            .min_h_0()
            .flex_shrink(1.0)
            .outline_none()
            .child(props.children)
    };
    let footer = move |pad: fn(StyleRefinement) -> StyleRefinement| {
        when(
            move || props.footer.with(Option::is_some),
            move || composer_select_footer_box(pad).child(props.footer.place(|e| e)),
        )
    };
    if select.page {
        // A keyboard height the caller gives (a face's JS one), over nsh's.
        let given = use_context::<crate::popup::KeyboardInset>();
        return crate::popup::modal(
            Some(popup),
            crate::popup::ModalLook {
                alert: false,
                backdrop: "",
                backdrop_id: props.test_id,
            },
            || crate::popup::ModalPlace::Cover,
            opened,
            move |place| {
                view()
                    .popup_modal()
                    .style_with(move |s| {
                        let s = crate::popup::place_popup(s, place.get());
                        let s = match given.map(|k| k.0.get()).filter(|k| *k > 0.0) {
                            Some(k) => s.pb(px(k)),
                            None => s,
                        };
                        s.bg(color::popover())
                            .text_size(px(number::text_sm()))
                            .line_height(LineHeight::Points(px(number::leading_sm())))
                            .text_color(color::popover_foreground())
                    })
                    .child(
                        view()
                            .part_test_id(props.test_id)
                            .flex_1()
                            .min_h_0()
                            .flex_col()
                            .overflow_hidden()
                            .child(
                                when(
                                    move || props.page_header.with(Option::is_some),
                                    move || props.page_header.place(|e| e),
                                )
                                .otherwise(move || {
                                    super::cover_page::cover_page_header()
                                        .child(
                                            super::cover_page::cover_page_back()
                                                .label(props.back_label),
                                        )
                                        .child(
                                            super::cover_page::cover_page_title().text(props.title),
                                        )
                                        .child(view().flex_1())
                                }),
                            )
                            .child(body().flex_1())
                            .child(footer(|s| s.px_4().py_3())),
                    )
                    .into_element()
            },
        );
    }
    if select.phone {
        return crate::popup::drawer_modal(
            Some(popup),
            drawer_look(),
            || Placement::Bottom,
            || crate::popup::DrawerHeight::Content,
            Vec::new,
            || true,
            Prop::new(None),
            opened,
            move || {
                view()
                    .popup_modal()
                    .part_test_id(props.test_id)
                    .flex_1()
                    .min_h_0()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        crate::ui::drawer::drawer_header()
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        crate::ui::drawer::drawer_title()
                                            .text(move || Some(props.title.get())),
                                    )
                                    .child(
                                        crate::ui::button()
                                            .size(ButtonSize::Sm)
                                            .on_press(move || {
                                                select.set_open(false, reason::CLOSE_PRESS)
                                            })
                                            .child(text(move || props.done_label.get())),
                                    ),
                            )
                            .px_4()
                            .pt_1()
                            .pb_1(),
                    )
                    .child(body().flex_1())
                    .child(footer(|s| {
                        s.px_4().py_3().pb(crate::style::pb_safe_or(12.0))
                    }))
                    .into_element()
            },
        );
    }
    let crate::popup::ToolbarPlace { side, offset, .. } =
        crate::popup::toolbar_place(popup.anchor, 4.0, false, move || popup.is_open());
    crate::popup::positioner(Some(popup), None, opened, move |o| {
        o.align(Align::Start)
            .placement(move || side.get())
            .offset(move || px(offset.get()))
            .z_index(50)
            .child(
                view()
                    .popup_dialog()
                    .optional_label(move || Some(props.title.get()))
                    .part_test_id(props.test_id)
                    .relative()
                    .flex_col()
                    .w_72()
                    .overflow_hidden()
                    .max_h(crate::popup::available_height())
                    .style_with(move |s| {
                        s.max_w(px(window().width.0 - 16.0))
                            .shadow(crate::theme::shadow::FLOAT.layers())
                            .rounded(px(number::radius_lg()))
                            .bg(color::popover())
                            .text_size(px(number::text_sm()))
                            .line_height(LineHeight::Points(px(number::leading_sm())))
                            .text_color(color::popover_foreground())
                    })
                    .app_class(props.class)
                    .child(body())
                    .child(footer(|s| s.px_3().py_2())),
            )
    })
}

/// agentui's DrawerContent at the bottom (the crate's Drawer's look).
fn drawer_look() -> crate::popup::DrawerLook {
    crate::popup::DrawerLook {
        panel: |_| "bg-popover text-(length:--text-sm) leading-(--leading-sm) text-popover-foreground rounded-t-(--radius-xl) border-t",
        width: ("w-[75%]", "w-[24rem]"),
        short_by: 96.0,
        top_room: 16.0,
        backdrop: Some("bg-overlay"),
        grabber: "mt-[7px] self-center shrink-0 rounded-full bg-muted h-1.25 w-9",
        side_grabber: (
            "shrink-0 h-full w-3 items-center",
            "shrink-0 rounded-full bg-muted h-24 w-1",
        ),
    }
}

/// agentui's `ComposerSelectFooter`'s box: small grey text past a
/// hairline.
fn composer_select_footer_box(
    pad: fn(StyleRefinement) -> StyleRefinement,
) -> nsh_core::element::View {
    view().flex_shrink_0().border_t_1().style_with(move |s| {
        pad(s)
            .border_color(color::border())
            .text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs())))
            .text_color(color::muted_foreground())
    })
}

/// The props of [`ComposerSelectFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectFooterProps {
    /// A line about the choice, with a link or a button in it.
    pub children: Prop<Children>,
}

/// agentui's `ComposerSelectFooter`: a picker's footer, small grey text
/// past a hairline.
#[component]
pub fn ComposerSelectFooter(props: ComposerSelectFooterProps) -> impl IntoElement {
    composer_select_footer_box(|s| s.px_3().py_2()).child(props.children)
}

/// An item as its list knows it.
#[derive(Clone)]
struct Entry {
    value: SharedString,
    el: ElementRef,
    hidden: Memo<bool>,
    disabled: Memo<bool>,
    pinned: bool,
}

/// What a list's items share (agentui's `ComposerSelectListContext`).
#[derive(Clone, Copy)]
struct ListCx {
    value: Memo<Option<SharedString>>,
    choose: Stored<Rc<dyn Fn(SharedString)>>,
    /// What is searched for, lower case and trimmed; "" for all.
    needle: Memo<SharedString>,
    /// The items, in the order they were made.
    entries: Stored<Vec<Entry>>,
    /// Bumped as an item comes or goes.
    version: Signal<u64>,
    /// The item with the keyboard focus.
    focused: Signal<Option<SharedString>>,
    /// The item Tab goes to: the chosen one, or the first that can be.
    tabbable: Memo<Option<SharedString>>,
}

impl ListCx {
    /// The items that can be chosen and are shown, in order.
    fn shown(self) -> Vec<Entry> {
        self.version.get();
        // Out of the cell first: a memo read here may count the items.
        let all = self.entries.with(|e| e.clone());
        all.into_iter()
            .filter(|e| !e.hidden.get() && !e.disabled.get())
            .collect()
    }

    fn choose(self, value: SharedString) {
        let choose = self.choose.with(|c| c.clone());
        choose(value);
    }
}

/// The words of a [`ComposerSelectList`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerSelectListLabels {
    /// The search field's name and placeholder.
    #[prop(default = "Search".into())]
    pub search: SharedString,
    /// When nothing matches the search.
    #[prop(default = "No matches".into())]
    pub empty: SharedString,
}

impl Default for ComposerSelectListLabels {
    fn default() -> Self {
        Self {
            search: "Search".into(),
            empty: "No matches".into(),
        }
    }
}

/// The props of [`ComposerSelectList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectListProps {
    /// The item chosen, its own (`own_value`); else the select's.
    pub value: Prop<Option<SharedString>>,
    /// The list keeps its own value and stays open as an item is chosen
    /// (agentui's `onValueChange` given; port-only: Rust cannot see
    /// whether TSX listens, so the face sets it).
    #[prop(default)]
    pub own_value: Prop<bool>,
    /// How many items it takes for a search field: more than this; 0, any.
    #[prop(default = 10.0)]
    pub search_from: Prop<f64>,
    /// The search's text, the app's (controlled); else its own.
    pub search: Prop<Option<SharedString>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ComposerSelectListLabels>,
    /// The listbox's name (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Its items.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerSelectList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerSelectListEvent {
    /// An item was chosen, in a list of its own value (`onValueChange`).
    #[args(value)]
    ValueChange(SharedString),
    /// The search's text changed (`onSearchChange`).
    #[args(search)]
    SearchChange(SharedString),
}

/// The printable keys typed on an item that go to the search.
const TYPED: &str = "abcdefghijklmnopqrstuvwxyz0123456789-./";

/// agentui's `ComposerSelectList`: its items, one chosen; the arrow keys,
/// Home and End move among them, Return, Space or a press chooses one. Of
/// more than `search_from` items, a search field over them filters them by
/// their words in any case, the part matched in a label in the text's
/// colour; it has the focus as the list opens (not on a touch-first
/// screen), typing on an item goes to it, Down goes from it to the items
/// and Return chooses the first. A `pinned` item is never filtered out.
#[component]
pub fn ComposerSelectList(
    props: ComposerSelectListProps,
    cx: Scope<ComposerSelectListEvent>,
) -> impl IntoElement {
    let select = select_cx();
    let own = untracked(|| props.own_value.get());
    let value = computed(move || {
        if props.own_value.get() {
            props.value.get()
        } else {
            select.value.get()
        }
    });
    let choose: Rc<dyn Fn(SharedString)> = if own {
        Rc::new(move |v: SharedString| cx.emit(ComposerSelectListEvent::ValueChange(v)))
    } else {
        Rc::new(move |v: SharedString| select.choose(v))
    };
    let own_query = signal(SharedString::default());
    let query = move || props.search.get().unwrap_or_else(|| own_query.get());
    let set_query = move |next: SharedString| {
        own_query.set(next.clone());
        cx.emit(ComposerSelectListEvent::SearchChange(next));
    };
    let entries: Stored<Vec<Entry>> = stored(Vec::new());
    let version = signal(0_u64);
    let count = computed(move || {
        version.get();
        entries.with(|e| e.len())
    });
    let searching = computed(move || {
        let from = props.search_from.get();
        from == 0.0 || count.get() as f64 > from
    });
    let needle = computed(move || {
        if searching.get() {
            SharedString::from(query().trim().to_lowercase())
        } else {
            SharedString::default()
        }
    });
    let focused = signal(None::<SharedString>);
    let list = ListCx {
        value,
        choose: stored(choose),
        needle,
        entries,
        version,
        focused,
        tabbable: computed(move || {
            version.get();
            let chosen = value.get();
            let all = entries.with(|e| e.clone());
            let mut first = None;
            for e in all.iter().filter(|e| !e.hidden.get() && !e.disabled.get()) {
                if first.is_none() {
                    first = Some(e.value.clone());
                }
                if chosen.as_ref() == Some(&e.value) {
                    return Some(e.value.clone());
                }
            }
            first
        }),
    };
    provide_context(list);
    // How many the search finds (a pinned one is shown, not found).
    let found = computed(move || {
        version.get();
        let all = entries.with(|e| e.clone());
        all.iter().filter(|e| !e.pinned && !e.hidden.get()).count()
    });
    let field = element_ref();
    // As it opens, the focus goes to the search, else the tabbable item;
    // on a touch-first screen never a text field: the tabbable item.
    if let Some(open) = use_context::<OpenFocus>() {
        effect(move || {
            let target = if searching.get() && !select.touch {
                Some(field)
            } else {
                let tab = list.tabbable.get();
                entries.with(|e| {
                    e.iter()
                        .find(|e| Some(&e.value) == tab.as_ref())
                        .map(|e| e.el)
                })
            };
            open.target.set(target);
        });
    }
    // A roving stop: the item to focus becomes one, then takes the focus.
    let move_to = move |to: Option<Entry>| {
        if let Some(e) = to {
            focused.set(Some(e.value.clone()));
            after_answer(move || e.el.focus());
        }
    };
    // The keys on an item (desktops: a keymap binding fires there only).
    effect(move || {
        let Some(at) = focused.get() else {
            return;
        };
        let keys = KeyOptions {
            when: When::Always,
            repeat: true,
            for_focus: true,
            ..Default::default()
        };
        for key in ["down", "up", "home", "end"] {
            let at = at.clone();
            on_key_with(key, keys, move |_| {
                let shown = untracked(|| list.shown());
                let from = shown.iter().position(|e| e.value == at);
                if key == "up" && searching.get_untracked() && from.unwrap_or(0) == 0 {
                    field.focus();
                    return;
                }
                let last = shown.len().saturating_sub(1);
                let to = match key {
                    "home" => 0,
                    "end" => last,
                    "down" => from.map_or(0, |f| (f + 1).min(last)),
                    _ => from.map_or(0, |f| f.saturating_sub(1)),
                };
                move_to(shown.get(to).cloned());
            });
        }
        // Return and Space choose it (an item is a view, not a button).
        for key in ["enter", "space"] {
            let at = at.clone();
            on_key_with(key, keys, move |_| {
                let shown = untracked(|| list.shown());
                if let Some(e) = shown.iter().find(|e| e.value == at) {
                    list.choose(e.value.clone());
                }
            });
        }
        if searching.get() {
            for c in TYPED.chars() {
                on_key_with(
                    &c.to_string(),
                    KeyOptions {
                        repeat: true,
                        ..keys
                    },
                    move |_| {
                        let mut next = untracked(query).to_string();
                        next.push(c);
                        set_query(next.into());
                        field.focus();
                    },
                );
            }
        }
    });
    // Down from the search goes to the items.
    let field_focused = signal(false);
    effect(move || {
        if !field_focused.get() {
            return;
        }
        on_key_with(
            "down",
            KeyOptions {
                when: When::Always,
                repeat: true,
                ..Default::default()
            },
            move |_| move_to(untracked(|| list.shown()).first().cloned()),
        );
    });
    let labels = move || props.labels.get();
    view()
        .flex_col()
        .min_h_0()
        .flex_shrink(1.0)
        .child(when(
            move || searching.get(),
            move || {
                // Kept at the top as the items scroll under it.
                view().flex_shrink_0().p_1().pb_0().child(
                    view()
                        .flex_row()
                        .h_8()
                        .items_center()
                        .border_1()
                        .style_with(|s| {
                            s.rounded(px(number::radius_lg()))
                                .border_color(color::border())
                                .bg(color::background())
                        })
                        .child(
                            glyph_stroked(|| IconName::Search, Some(IconTone::Muted), "2")
                                .size_4()
                                .ml_2(),
                        )
                        .child(
                            nsh_core::element::input()
                                .element_ref(&field)
                                .role(AccessibilityRole::Search)
                                .value(move || query().to_string())
                                .on_change(move |v: &str| {
                                    set_query(SharedString::from(v.to_owned()))
                                })
                                .on_submit(move |_: &str| {
                                    if let Some(first) = untracked(|| list.shown()).first() {
                                        list.choose(first.value.clone());
                                    }
                                })
                                .on_focus(move || field_focused.set(true))
                                .on_blur(move || field_focused.set(false))
                                .optional_label(move || Some(labels().search))
                                .placeholder(move || labels().search.to_string())
                                .auto_correct(false)
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .px_2()
                                .outline_none()
                                .style_with(|s| {
                                    s.bg(AdaptiveColor::TRANSPARENT)
                                        .text_size(px(number::text_2sm()))
                                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                                        .text_color(color::foreground())
                                }),
                        ),
                )
            },
        ))
        .child(
            scroll()
                .role(AccessibilityRole::Listbox)
                .optional_label(move || props.accessibility_label.get())
                .part_test_id(props.test_id)
                .min_h_0()
                .flex_shrink(1.0)
                .child(view().flex_col().p_1().child(props.children)),
        )
        .child(when(
            move || searching.get() && !needle.get().is_empty() && found.get() == 0,
            move || {
                text(move || labels().empty)
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .px_3()
                    .pt_1()
                    .pb_3()
                    .style_with(|s| {
                        s.text_size(px(number::text_2sm()))
                            .line_height(LineHeight::Points(px(number::leading_2sm())))
                            .text_color(color::muted_foreground())
                    })
            },
        ))
}

/// The props of [`ComposerSelectItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerSelectItemProps {
    /// What choosing it sets.
    pub value: Prop<SharedString>,
    /// Its label as plain text (TSX: string children, through the face):
    /// the part a search matched is marked.
    pub text: Prop<Option<SharedString>>,
    /// More words a search finds it by, not shown.
    #[prop(default)]
    pub keywords: Prop<Vec<SharedString>>,
    /// A line under its label: what it does.
    pub description: Prop<Option<SharedString>>,
    /// At its end, in grey: "200k · $15".
    pub detail: Prop<Option<SharedString>>,
    /// Before its label, in grey.
    pub icon: Prop<Option<Slot>>,
    /// Its icon in the destructive colour (agentui's
    /// `[&[data-tone=destructive]>svg]:text-destructive`).
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shown whatever is searched for, its label not marked.
    #[prop(default)]
    pub pinned: Prop<bool>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Its tick's test id (port-only: the TSX library's `<testID>:tick:<value>`).
    #[prop(rename = "tickTestID")]
    pub tick_test_id: Prop<Option<SharedString>>,
    /// Its label, where it is not plain text.
    pub children: Prop<Children>,
}

/// agentui's `composerSelectRow`: a row's look in a composer's pickers, 32
/// points tall, an icon first in grey, a detail at the end.
pub(crate) fn composer_select_row<E: Styled + Interactive>(e: E) -> E {
    e.relative()
        .flex_row()
        .min_h_8()
        .w_full()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .text_left()
        .outline_none()
        .style_with(|s| {
            s.rounded(px(number::radius_md()))
                .text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
        })
        .hover(|s| s.style_with(|s| s.bg(color::muted())))
        .focus_visible(|s| s.style_with(|s| s.bg(color::muted())))
}

/// Scrolled into sight the least way, at once (the web's focus scroll,
/// `scrollIntoView({ block: "nearest" })`).
fn nearest() -> nsh_core::RevealOptions {
    nsh_core::RevealOptions::default()
        .vertical(nsh_core::ScrollAlignment::Nearest)
        .animated(false)
}

/// `text` with the first `needle` in it in the text's own colour, one
/// inline run (agentui's `Matched`).
fn matched(
    label: impl Fn() -> SharedString + Copy + 'static,
    needle: impl Fn() -> SharedString + Copy + 'static,
) -> AnyElement {
    let at = move || {
        let n = needle();
        if n.is_empty() {
            return None;
        }
        let t = label();
        t.to_lowercase().find(n.as_str()).map(|i| (i, i + n.len()))
    };
    // A label whose lower case changes its length is shown unmarked.
    let part = move |which: u8| {
        let t = label();
        match at() {
            Some((a, b)) if t.is_char_boundary(a) && t.is_char_boundary(b) && b <= t.len() => {
                SharedString::from(
                    match which {
                        0 => &t[..a],
                        1 => &t[a..b],
                        _ => &t[b..],
                    }
                    .to_owned(),
                )
            }
            _ if which == 0 => t,
            _ => SharedString::default(),
        }
    };
    text("")
        .child(text(move || part(0)))
        .child(
            text(move || part(1))
                .font_weight(FontWeight::MEDIUM)
                .style_with(|s| s.text_color(color::foreground())),
        )
        .child(text(move || part(2)))
        .into_element()
}

/// agentui's `ComposerSelectItem`: an item to choose, its label, a line of
/// description under it, a detail at its end and a tick while it is the
/// one chosen.
#[component]
pub fn ComposerSelectItem(props: ComposerSelectItemProps) -> impl IntoElement {
    let list = use_context::<ListCx>()
        .expect("ComposerSelectItem must be used within a ComposerSelectList.");
    let el = element_ref();
    let value = move || props.value.get();
    let checked = computed(move || list.value.get().as_ref() == Some(&props.value.get()));
    let needle = move || {
        if props.pinned.get() {
            SharedString::default()
        } else {
            list.needle.get()
        }
    };
    // Its words, for a search: what it shows and its keywords.
    let words = computed(move || {
        let mut w = String::new();
        for part in [
            props.text.get(),
            props.description.get(),
            props.detail.get(),
        ]
        .into_iter()
        .flatten()
        {
            w.push_str(&part);
            w.push(' ');
        }
        for k in props.keywords.get() {
            w.push_str(&k);
            w.push(' ');
        }
        w.to_lowercase()
    });
    let hidden = computed(move || {
        let n = needle();
        !n.is_empty() && !words.with(|w| w.contains(n.as_str()))
    });
    let disabled = computed(move || props.disabled.get());
    let entry = Entry {
        value: untracked(value),
        el,
        hidden,
        disabled,
        pinned: untracked(|| props.pinned.get()),
    };
    list.entries.with(|e| e.push(entry));
    list.version.update(|v| *v += 1);
    let me = untracked(value);
    cleanup(move || {
        let _ = list.entries.try_with(|e| e.retain(|x| x.el != el));
        if let Some(v) = list.version.try_get() {
            list.version.try_set(v + 1);
        }
    });
    // The chosen one in sight as it opens, whatever has the focus.
    if untracked(|| checked.get()) {
        after_answer(move || el.reveal(nearest()));
    }
    let has_description = move || props.description.with(Option::is_some);
    let has_detail = move || props.detail.with(Option::is_some);
    crate::ink::provide(move || {
        if props.destructive.get() {
            IconTone::Destructive
        } else {
            IconTone::Muted
        }
    });
    composer_select_row(view())
        .element_ref(&el)
        .group()
        .role(AccessibilityRole::Option)
        .part_test_id(props.test_id)
        .focusable(move || {
            list.tabbable.get().as_ref() == Some(&props.value.get())
                || list.focused.get().as_ref() == Some(&props.value.get())
        })
        .accessibility_state(move || AccessibilityState {
            selected: checked.get(),
            disabled: props.disabled.get(),
            ..AccessibilityState::default()
        })
        .style_when(move || hidden.get(), |s| s.hidden())
        .style_when(move || props.disabled.get(), |s| s.opacity(0.5))
        .style_when(has_description, |s| s.items_start())
        .on_press(move || {
            if !props.disabled.get_untracked() {
                list.choose(props.value.get_untracked());
            }
        })
        .on_focus({
            let me = me.clone();
            move || {
                list.focused.set(Some(me.clone()));
                el.reveal(nearest());
            }
        })
        .on_blur(move || {
            if list.focused.get_untracked().as_ref() == Some(&me) {
                list.focused.set(None);
            }
        })
        .child(
            props
                .icon
                .place(move |e| e.style_when(has_description, |s| s.mt_0p5())),
        )
        .child(
            view()
                .flex_col()
                .min_w_0()
                .gap_0p5()
                .style_when(move || !has_detail(), |s| s.flex_1())
                .child(
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .style_with(move |s| {
                            if checked.get() {
                                s.font_weight(FontWeight::MEDIUM)
                            } else {
                                s
                            }
                        })
                        .child(when(
                            move || props.text.with(Option::is_some),
                            move || matched(move || props.text.get().unwrap_or_default(), needle),
                        ))
                        .child(props.children),
                )
                .child(when(has_description, move || {
                    text(move || props.description.get().unwrap_or_default()).style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::subtle_foreground())
                            .group_hover(|s| s.text_color(color::muted_foreground()))
                    })
                })),
        )
        .child(when(has_detail, move || {
            text(move || props.detail.get().unwrap_or_default())
                .min_w_0()
                .flex_1()
                .truncate()
                .ps_2()
                .text_right()
                .tabular_nums()
                .style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::subtle_foreground())
                        .group_hover(|s| s.text_color(color::muted_foreground()))
                })
        }))
        .child(
            glyph_stroked(|| IconName::Tick02, Some(IconTone::Subtle), "2")
                .size_3p5()
                .when_some(untracked(|| props.tick_test_id.get()), |e, id| {
                    e.test_id(&id)
                })
                .style_when(has_description, |s| s.mt_0p5())
                .style_with(move |s| s.opacity(if checked.get() { 1.0 } else { 0.0 })),
        )
}

/// A mode the agent works in, as the app names it: "Ask first".
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerMode {
    /// What choosing it sets.
    pub value: SharedString,
    /// Its name.
    pub label: SharedString,
    /// What it does, under its label.
    pub description: Option<SharedString>,
    /// Before its label, in the list and in the trigger.
    pub icon: Option<IconName>,
    /// `"destructive"` for a mode that lets the agent act unasked.
    pub tone: Option<SharedString>,
}

/// The props of [`ComposerModePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerModePickerProps {
    /// The app's modes.
    #[prop(default)]
    pub modes: Prop<Vec<ComposerMode>>,
    /// The mode chosen.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The list's name, and the sheet's title on a phone.
    #[prop(default = "Permissions".into())]
    pub title: Prop<SharedString>,
    /// The trigger's name, with the mode's label (default
    /// "Permissions: {mode}"; a function, Rust's: TSX keeps the default).
    #[prop(default = crate::func::Func(Rc::new(|mode: SharedString| SharedString::from(format!("Permissions: {mode}")))))]
    pub label: Prop<crate::func::Func<dyn Fn(SharedString) -> SharedString>>,
    /// The sheet's button that closes it on a phone.
    #[prop(default = "Done".into())]
    pub done_label: Prop<SharedString>,
    /// Under the modes, in small grey text.
    pub footer: Prop<Option<Slot>>,
    /// Open (controlled).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its trigger's test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of a [`ComposerModePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerModePickerEvent {
    /// A mode was chosen (`onValueChange`).
    #[args(value)]
    ValueChange(SharedString),
    /// It opened or closed (`onOpenChange`).
    #[args(open)]
    OpenChange(bool),
}

/// agentui's `ComposerModePicker`: a choice of how the agent works, its
/// icon and label in the toolbar without a chevron, its modes listed with
/// what each does; a destructive mode is seen as such in the toolbar.
#[component]
pub fn ComposerModePicker(
    props: ComposerModePickerProps,
    cx: Scope<ComposerModePickerEvent>,
) -> impl IntoElement {
    let toolbar = use_context::<super::composer::Toolbar>();
    let compact = move || {
        toolbar.is_some_and(|bar| {
            let width = bar.width.get();
            width > 0.0 && width < 32.0 * crate::theme::rem()
        })
    };
    let current = computed(move || {
        let v = props.value.get();
        props
            .modes
            .with(|m| m.iter().find(|m| m.value == v).cloned())
    });
    provide_context(ModeIcon(computed(move || {
        current.get().and_then(|mode| mode.icon)
    })));
    let shown = move || {
        current
            .get()
            .map(|m| m.label)
            .unwrap_or_else(|| props.value.get())
    };
    composer_select()
        .value(move || Some(props.value.get()))
        .open(props.open)
        .default_open(props.default_open)
        .on_value_change(move |v: &SharedString| {
            cx.emit(ComposerModePickerEvent::ValueChange(v.clone()))
        })
        .on_open_change(move |e: &ComposerSelectEvent| {
            if let ComposerSelectEvent::OpenChange(open, _) = e {
                cx.emit(ComposerModePickerEvent::OpenChange(*open))
            }
        })
        .child(
            composer_select_trigger()
                .test_id(props.test_id)
                .chevron(false)
                .destructive(move || {
                    current.get().and_then(|m| m.tone).as_deref() == Some("destructive")
                })
                .accessibility_label(move || Some(props.label.with(|l| (l.0)(shown()))))
                .child(dynamic(move || {
                    current.get().and_then(|m| m.icon).map(|name| {
                        crate::ui::icon::glyph(move || name, None)
                            .size_3p5()
                            .into_element()
                    })
                }))
                .child(
                    composer_select_value()
                        .hidden(compact)
                        .text(move || Some(shown())),
                ),
        )
        .child(
            composer_select_content()
                .title(props.title)
                .done_label(props.done_label)
                .class(Some(SharedString::from("w-84")))
                .child(
                    composer_select_list()
                        .accessibility_label(move || Some(props.title.get()))
                        .child(each(
                            move || props.modes.get(),
                            |m: &ComposerMode| m.value.clone(),
                            |m, _| {
                                composer_select_item()
                                    .value(move || m.get().value)
                                    .text(move || Some(m.get().label))
                                    .description(move || m.get().description)
                                    .destructive(move || {
                                        m.get().tone.as_deref() == Some("destructive")
                                    })
                                    .icon(dynamic(move || {
                                        m.get().icon.map(|name| {
                                            crate::ui::icon::glyph(move || name, None)
                                                .size_4()
                                                .into_element()
                                        })
                                    }))
                            },
                        )),
                ),
        )
}

/// The props of [`ComposerOptionButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerOptionButtonProps {
    /// Whether a chevron follows its words, as a select's does.
    #[prop(default)]
    pub chevron: Prop<bool>,
    /// Unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// An option that is on or off (agentui's `aria-pressed`, an
    /// AgentLaunchControls option), given as it is made: said pressed or
    /// not, its words in the text's colour while on; `None`, a plain button.
    pub pressed: Prop<Option<bool>>,
    /// Its test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Classes after its own.
    pub class: Prop<Option<SharedString>>,
    /// Its words and icon.
    pub children: Prop<Children>,
}

/// The events of a [`ComposerOptionButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerOptionButtonEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `ComposerOptionButton`: a button in a select trigger's look,
/// for a composer's row of options, that opens something of the app's
/// other than a list, or acts at once; `chevron` where it opens a choice.
#[component]
pub fn ComposerOptionButton(
    props: ComposerOptionButtonProps,
    cx: Scope<ComposerOptionButtonEvent>,
) -> impl IntoElement {
    crate::ink::provide_fixed(IconTone::Subtle);
    crate::ink::provide_size(14.0);
    let chevron = move || {
        when(
            move || props.chevron.get(),
            move || glyph_stroked(|| IconName::ArrowDown01, None, "2").size_3(),
        )
    };
    // agentui's `aria-pressed` (an AgentLaunchControls option): crate::press's
    // button, nsh-base's toggle, says it on or off (nsh-base's button states
    // none); its words in the text's colour while on (the controls'
    // `[&>[aria-pressed=true]]:text-foreground`). Chosen as it is made.
    if untracked(|| props.pressed.get()).is_some() {
        let pressed = quiet_look!(crate::press::press_button(), || false)
            .pressed(props.pressed)
            .disabled(props.disabled)
            .accessibility_label(props.accessibility_label)
            .on_press(move || cx.emit(ComposerOptionButtonEvent::Press))
            .aria_pressed(|s| s.style_with(|s| s.text_color(color::foreground())))
            .app_class(props.class);
        let pressed = match untracked(|| props.test_id.get()) {
            Some(id) => pressed.test_id(&id),
            None => pressed,
        };
        return pressed
            .children_each(props.children, move |child, _| -> AnyElement {
                if child.is_text() {
                    text("")
                        .flex_shrink(1.0)
                        .min_w_0()
                        .truncate()
                        .child(child)
                        .into_element()
                } else {
                    child.into_element()
                }
            })
            .child(chevron())
            .into_element();
    }
    let button = quiet_pill(|| false)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .on_press(move || cx.emit(ComposerOptionButtonEvent::Press))
        .part_test_id(props.test_id)
        .app_class(props.class);
    text_children(props.children)(button)
        .child(chevron())
        .into_element()
}

#[derive(Clone, Copy)]
struct ModeIcon(Memo<Option<IconName>>);

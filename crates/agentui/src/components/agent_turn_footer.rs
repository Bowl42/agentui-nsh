//! AgentTurnFooter and its parts: agentui's
//! `src/components/agent-turn-footer.tsx`, written by hand (tools/tsx2rs
//!, "The turn's family by hand"): under a turn once it has
//! ended, what the reader can do with it, then the turn's facts.
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnFooter
// source-sha256: 1fec887c34e62aed72c458abad893db66d1a23021661f5d55e516b652329714b
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnAction
// source-sha256: 804d39e1aa64b0a01e3387cc10fc7cdad4eed6b8057720711c33e9b279f389bf
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnRetry
// source-sha256: 2f130ed21077a3639bc6cc27c47d93e57ced98c13aae1ec8d05852c56ca4eb7a
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnMore
// source-sha256: e8533ef5663524d4db207ca166a32c6826d6fadea6fdc008bbd3d510129de2ad
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnInfo
// source-sha256: 4bf7caf6fdc3d94164d155ae55ccb8cd911b232aafc5bb787df0408710fe6b75
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnFact
// source-sha256: cdebff09f8efd236a6ee34b641e6c0ed5307d0ea083befae9e147cfeed24c7dd
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnDetails
// source-sha256: 7876828584cc77baaa6f57aa7966ced0eca6e5354f04e9bfca31d36f774befe0
// source-rev: 00d0a93
// tsx2rs-override: src/components/agent-turn-footer.tsx#AgentTurnDetail
// source-sha256: d131defcf2310be520a02946a9939e1ca32d734c243db275d0ca0b9f68248b08
// source-rev: 00d0a93

use std::time::Duration;

use nsh_core::{
    LineHeight,
    element::{HintReason, StyleRefinement},
    prelude::*,
};

use crate::popup::PopupParts;
use crate::scroll::scroll;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::dropdown_menu::{DropdownMenuSide, dropdown_menu};
use crate::ui::icon::{IconName, IconTone, glyph_stroked};

/// agentui's `@max-sm/agent-turn-footer`: a footer narrower than 24rem.
const NARROW: f32 = 384.0;

/// The mark agentui's footer menus (`menuClass`) style their items by
/// (tools/tsx2rs: a module's class constant given to another file's popup).
const MENU_MARK: &str = "agent-turn-footer-menu";

/// What a footer tells its parts: whether it is narrow and whether one of
/// its popups is open (its actions then stay shown and no hint shows).
#[derive(Clone, Copy)]
struct FooterState {
    narrow: Signal<bool>,
    popup: Signal<bool>,
}

fn footer_state() -> Option<FooterState> {
    use_context::<FooterState>()
}

/// Whether the footer around a part is narrow (under 384pt; its facts
/// then take the 2sm size, agentui's `@max-sm/agent-turn-footer:`), read
/// where the part is made; none outside a footer.
pub(crate) fn footer_narrow() -> Option<Signal<bool>> {
    footer_state().map(|s| s.narrow)
}

/// Where hovering is not how a pointer works (a phone, a tablet).
fn touch() -> bool {
    !is_desktop()
}

/// Under a finger or in a narrow footer: 40pt buttons, the last fact only.
fn compact(state: Option<FooterState>) -> bool {
    touch() || state.is_some_and(|s| s.narrow.get())
}

fn set_popup(state: Option<FooterState>, open: bool) {
    if let Some(s) = state {
        s.popup.set(open);
    }
}

fn suffixed(id: Prop<Option<SharedString>>, part: &str) -> Prop<Option<SharedString>> {
    let id = untracked(|| id.get()).map(|id| SharedString::from(format!("{id}:{part}")));
    Prop::new(id)
}

/// `text-xs text-subtle-foreground`.
fn small(s: StyleRefinement) -> StyleRefinement {
    s.text_size(px(number::text_xs()))
        .line_height(LineHeight::Points(px(number::leading_xs())))
        .text_color(color::subtle_foreground())
}

/// The dot between two facts: a space each side, as in words, and a
/// little more.
fn separator(margin: fn(Text) -> Text) -> Text {
    margin(text(" · "))
        .flex_shrink_0()
        .opacity(0.6)
        .accessible(false)
        .style_with(small)
}

/// A hint as an element's `tooltip` (agentui's Tooltip's look: a small dark
/// box over it), its words made each time it shows; `open` controls it
/// (`None`: the pointer and the focus do), `change` hears it show or hide
/// and why.
struct LabelHint(AnyElement);

impl nsh_core::element::IntoTooltip for LabelHint {
    fn apply_tooltip(self, node: &mut nsh_core::element::ElNode) {
        nsh_core::element::__hint_tooltip(node, self.0);
    }
}

fn label_hint(
    label: impl Fn() -> SharedString + Copy + 'static,
    test_id: Option<SharedString>,
    open: impl Fn() -> Option<bool> + Copy + 'static,
    change: impl Fn(bool, HintReason) + Copy + 'static,
) -> LabelHint {
    let asked = signal(false);
    let id = test_id.map(|id| format!("{id}:hint"));
    LabelHint(
        overlay()
            .pointer_events(PointerEvents::None)
            .whitespace_normal()
            .hint(|| Duration::ZERO)
            .hint_open(open)
            .on_hint_show(move |r: &HintReason| {
                asked.set(true);
                change(true, *r);
            })
            .on_hint_hide(move |r: &HintReason| {
                asked.set(false);
                change(false, *r);
            })
            .align(|| Align::Center)
            .placement(|| Placement::Top)
            .offset(|| px(4.0))
            .z_index(50)
            .child(when(
                move || open().unwrap_or_else(|| asked.get()),
                move || {
                    view()
                        .when_some(id.clone(), |e, id| e.test_id(&id))
                        .z_index(50)
                        .flex_row()
                        .min_h_6()
                        .self_start()
                        .max_w_80()
                        .items_center()
                        .px_2()
                        .py_1()
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(|s| {
                            s.rounded(px(number::radius_sm()))
                                .bg(color::foreground())
                                .text_size(px(number::text_2xs()))
                                .line_height(LineHeight::Points(px(number::leading_2xs())))
                                .text_color(color::background())
                        })
                        .child(text(label).flex_shrink(1.0).min_w_0())
                },
            ))
            .into_element(),
    )
}

/// AgentTurnFooter's `visibility`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentTurnFooterVisibility {
    /// `"always"`: its actions always show.
    #[default]
    Always,
    /// `"hover"`: its actions show while it is hovered or holds the focus,
    /// where hovering is possible, keeping their place.
    Hover,
}

/// The props of [`AgentTurnFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnFooterProps {
    /// What the reader can do with the turn: a copy button,
    /// AgentTurnRetry, AgentTurnActions, AgentTurnMore.
    pub actions: Prop<Option<Slot>>,
    /// The turn's facts at its end: an AgentTurnInfo.
    pub info: Prop<Option<Slot>>,
    /// The actions, without `actions`.
    pub children: Prop<Children>,
    /// Hidden while the turn before it runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Whether its actions always show or on hover only (default
    /// `"always"`).
    #[prop(default)]
    pub visibility: Prop<AgentTurnFooterVisibility>,
    /// Its actions shown although `visibility` is `"hover"`.
    #[prop(default)]
    pub reveal: Prop<bool>,
    /// Its test id; its actions' row is `<testID>:actions`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `AgentTurnFooter`: under a turn once it has ended, what the
/// reader can do with it, then its facts; its icons line up with the text
/// above. Hidden while the turn runs. Narrow (under 384pt, or under a
/// finger), its buttons are a finger's size and its `optional` actions
/// are left out.
#[component]
pub fn AgentTurnFooter(props: AgentTurnFooterProps) -> impl IntoElement {
    let state = FooterState {
        narrow: signal(false),
        popup: signal(false),
    };
    provide_context(state);
    let quiet = move || {
        props.visibility.get() == AgentTurnFooterVisibility::Hover
            && !props.reveal.get()
            && !state.popup.get()
            && !touch()
    };
    view()
        .part_test_id(props.test_id)
        .group()
        .min_w_0()
        .w_full()
        .flex_row()
        .items_center()
        .on_layout(move |b: &Bounds<Points>| state.narrow.set(b.size.width.0 < NARROW))
        .style_with(move |s| if props.running.get() { s.hidden() } else { s })
        .child(
            // Out by a button's padding, so the first icon lines up with the text above.
            view()
                .min_w_0()
                .flex_1()
                .flex_row()
                .items_center()
                .style_with(move |s| {
                    if compact(Some(state)) {
                        s.ms(px(-12.0)).h_10()
                    } else {
                        s.ms(px(-8.0)).h_8()
                    }
                })
                .child(
                    view()
                        .part_test_id(suffixed(props.test_id, "actions"))
                        .min_w_0()
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .transition_opacity()
                        .duration(crate::theme::motion::FADE)
                        .style_with(move |s| if quiet() { s.opacity(0.0) } else { s })
                        .group_hover(|s| s.opacity(1.0))
                        .hover(|s| s.opacity(1.0))
                        .focus_within(|s| s.opacity(1.0))
                        .child(
                            when(
                                move || props.actions.with(Option::is_some),
                                move || props.actions.place(|e| e.flex_row().items_center()),
                            )
                            .otherwise(move || props.children.get()),
                        ),
                )
                .child(props.info.place(|e| e)),
        )
}

/// The props of [`AgentTurnAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnActionProps {
    /// Its name, for screen readers and its tooltip: "Branch from here".
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Its icon.
    #[prop(default)]
    pub icon: Prop<IconName>,
    /// Left out where the footer is narrow (put it in AgentTurnMore too).
    #[prop(default)]
    pub optional: Prop<bool>,
    /// Its hint stays while hovered as a press changes its label (a copy's
    /// acknowledgement).
    #[prop(default)]
    pub keep_tooltip_on_press: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its test id; its icon is `<testID>:icon`, its hint `<testID>:hint`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of an [`AgentTurnAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnActionEvent {
    /// It was pressed.
    Press,
}

/// agentui's `AgentTurnAction`: an icon button for a turn, its name in a
/// tooltip. `optional` ones are left out where the footer is narrow.
#[component]
pub fn AgentTurnAction(
    props: AgentTurnActionProps,
    cx: Scope<AgentTurnActionEvent>,
) -> impl IntoElement {
    let state = footer_state();
    // Left out where the footer is narrow: made only while it shows.
    let shown = computed(move || !(props.optional.get() && state.is_some_and(|s| s.narrow.get())));
    view()
        .flex_row()
        .style_with(move |s| if shown.get() { s } else { s.hidden() })
        .child(when(
            move || shown.get(),
            move || {
                action_button(
                    props.label,
                    props.icon,
                    props.disabled,
                    props.keep_tooltip_on_press,
                    props.test_id,
                    move || cx.emit(AgentTurnActionEvent::Press),
                )
            },
        ))
}

/// A footer's icon button (AgentTurnAction's, AgentTurnMore's trigger):
/// ghost, 32pt (40pt compact), a 16pt icon in the faint grey, its name in a
/// hint that no open popup of the footer covers.
fn action_button(
    label: Prop<SharedString>,
    icon: Prop<IconName>,
    disabled: Prop<bool>,
    keep: Prop<bool>,
    test_id: Prop<Option<SharedString>>,
    press: impl Fn() + 'static,
) -> nsh_base::ButtonElement {
    let state = footer_state();
    let hovered = signal(false);
    let hint = signal(false);
    nsh_base::button()
        .part_test_id(test_id)
        .accessibility_label(move || Some(label.get()))
        .disabled(disabled)
        .hit_slop(EdgeInsets::all(px(if touch() { 2.0 } else { 0.0 })))
        .tooltip(label_hint(
            move || label.get(),
            untracked(|| test_id.get()),
            move || Some(hint.get() && !state.is_some_and(|s| s.popup.get())),
            move |open, reason| {
                // Pressed while hovered, a `keep` action's hint stays, with the label the press
                // gives it.
                hint.set(
                    open || (keep.get_untracked()
                        && reason == HintReason::Pointer
                        && hovered.get_untracked()),
                )
            },
        ))
        .on_mouse_enter(move |_: &MouseEvent| {
            hovered.set(true);
            hint.set(true);
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            hint.set(false);
        })
        .on_press(move || {
            if !keep.get_untracked() {
                hint.set(false);
            }
            press();
        })
        .items_center()
        .justify_center()
        .style_with(move |s| {
            let s = s.rounded(px(number::radius_lg()));
            if compact(state) {
                s.size_10()
            } else {
                s.size_8()
            }
        })
        .hover(|s| s.style_with(|s| s.bg(color::muted())))
        .active(|s| s.style_with(|s| s.bg(color::muted())))
        .focus_visible(|s| {
            s.ring(px(3.0))
                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
        })
        .disabled_style(|s| s.opacity(0.5))
        .child(
            view()
                .part_test_id(suffixed(test_id, "icon"))
                .accessible(false)
                .child(
                    glyph_stroked(move || icon.get(), Some(IconTone::Subtle), "2").style_with(
                        move |style| {
                            if state.is_some_and(|footer| footer.narrow.get()) {
                                style.size_5()
                            } else {
                                style.size_4()
                            }
                        },
                    ),
                ),
        )
}

/// agentui's `AgentTurnRetryLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentTurnRetryLabels {
    /// The retry button's name: "Retry".
    #[prop(default = AgentTurnRetryLabels::default().retry)]
    pub retry: SharedString,
    /// Its menu's button: "More ways to retry".
    #[prop(default = AgentTurnRetryLabels::default().more)]
    pub more: SharedString,
}

impl Default for AgentTurnRetryLabels {
    fn default() -> Self {
        Self {
            retry: "Retry".into(),
            more: "More ways to retry".into(),
        }
    }
}

/// The props of [`AgentTurnRetry`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnRetryProps {
    /// Its words, for other languages.
    #[prop(default)]
    pub labels: Prop<AgentTurnRetryLabels>,
    /// The other ways to retry (DropdownMenuItems, DropdownMenuLabels…),
    /// in a menu beside it; none, no menu.
    pub children: Prop<Children>,
    /// The retry button's test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// The events of an [`AgentTurnRetry`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgentTurnRetryEvent {
    /// Retry was pressed.
    Press,
}

/// agentui's `AgentTurnRetry`: "Retry", and beside it, with `children`, a
/// menu of other ways to retry (with more thinking, another model), left
/// out where the footer is narrow.
#[component]
pub fn AgentTurnRetry(
    props: AgentTurnRetryProps,
    cx: Scope<AgentTurnRetryEvent>,
) -> impl IntoElement {
    let state = footer_state();
    crate::slot::provide(MENU_MARK);
    let open = signal(false);
    let retry = computed(move || props.labels.with(|l| l.retry.clone()));
    view()
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(retry.get()))
        .flex_row()
        .min_w_0()
        .flex_shrink_0()
        .items_center()
        .style_with(move |s| {
            let s = s.rounded(px(number::radius_lg()));
            if open.get() {
                s.bg(color::muted())
                    .dark(|s| s.bg(color::muted().opacity(0.5)))
            } else {
                s
            }
        })
        .child(action_button(
            Prop::bind(move || retry.get()),
            Prop::new(IconName::Refresh),
            Prop::new(false),
            Prop::new(false),
            props.test_id,
            move || cx.emit(AgentTurnRetryEvent::Press),
        ))
        .child(when(
            move || {
                !props.children.with(Children::is_empty) && !state.is_some_and(|s| s.narrow.get())
            },
            move || {
                let more = move || props.labels.with(|l| l.more.clone());
                dropdown_menu()
                    .side(DropdownMenuSide::Top)
                    .class(Some(SharedString::from("w-72")))
                    .on_open_change(move |o: &bool| {
                        open.set(*o);
                        set_popup(state, *o);
                    })
                    .trigger(
                        nsh_base::button()
                            .accessibility_label(move || Some(more()))
                            .tooltip(label_hint(more, None, || None, |_, _| {}))
                            .items_center()
                            .justify_center()
                            .w_6()
                            .h_8()
                            .style_with(|s| s.rounded(px(number::radius_lg())))
                            .hover(|s| s.style_with(|s| s.bg(color::muted())))
                            .focus_visible(|s| {
                                s.z_index(10)
                                    .ring(px(3.0))
                                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                            })
                            .child(
                                glyph_stroked(
                                    || IconName::ArrowDown01,
                                    Some(IconTone::Subtle),
                                    "2",
                                )
                                .size_3p5(),
                            ),
                    )
                    .child(props.children)
            },
        ))
}

/// The props of [`AgentTurnMore`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnMoreProps {
    /// Its name: "More".
    pub label: Prop<Option<SharedString>>,
    /// Its menu's items.
    #[prop(lazy)]
    pub children: Prop<Children>,
    /// Its button's test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `AgentTurnMore`: "More", a menu of what is needed less often
/// (copying as plain text, reading aloud, hiding the turn).
#[component]
pub fn AgentTurnMore(props: AgentTurnMoreProps) -> impl IntoElement {
    let state = footer_state();
    crate::slot::provide(MENU_MARK);
    dropdown_menu()
        .side(DropdownMenuSide::Top)
        .class(Some(SharedString::from("w-64")))
        .on_open_change(move |o: &bool| set_popup(state, *o))
        .trigger(action_button(
            Prop::bind(move || props.label.get().unwrap_or_else(|| "More".into())),
            Prop::new(IconName::MoreHorizontal),
            Prop::new(false),
            Prop::new(false),
            props.test_id,
            || {},
        ))
        .child(props.children)
}

/// The props of [`AgentTurnInfo`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnInfoProps {
    /// The facts, one a child, joined by a dot: the model, how long it
    /// took, when (the time last: narrow, only the last shows). Text, or an
    /// AgentTurnFact.
    pub children: Prop<Children>,
    /// A fact of its own (AgentTurnChangesTrigger): first, out of the
    /// details' button, and kept where the footer is narrow.
    pub kept: Prop<Option<Slot>>,
    /// The turn's numbers (AgentTurnDetails), shown by pressing the facts.
    pub details: Prop<Option<Slot>>,
    /// The details' name, for screen readers (default "This turn").
    pub details_label: Prop<Option<SharedString>>,
    /// The details' button's test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `AgentTurnInfo`: the facts of the turn at the footer's end,
/// joined by a dot ("Opus 5.5 · 48s · 12:04"); with `details`, pressing
/// them shows the turn's numbers. Its words end where the text above does.
#[component]
pub fn AgentTurnInfo(props: AgentTurnInfoProps) -> impl IntoElement {
    let state = footer_state();
    let narrow = move || state.is_some_and(|s| s.narrow.get());
    let kept = move || props.kept.with(Option::is_some);
    let label = move || {
        props
            .details_label
            .get()
            .unwrap_or_else(|| "This turn".into())
    };
    // Narrow, the facts' button is named by what shows (the DOM's name leaves out what
    // `display: none` hides; nsh names a button by all its texts).
    let shown_facts = element_ref();
    let narrow_name = signal(None::<SharedString>);
    effect(move || {
        if !narrow() {
            narrow_name.set(None);
            return;
        }
        let words = shown_facts.text_content();
        spawn(async move {
            let words = words.await;
            narrow_name.set(Some(SharedString::from(words.trim().to_string())));
        });
    });
    let facts = move || {
        view()
            .element_ref(&shown_facts)
            .flex_row()
            .items_center()
            .whitespace_nowrap()
            .children_each(props.children, move |child, at| {
                // Narrow, only the last shows (each child is placed once: the others hide).
                view()
                    .flex_row()
                    .items_center()
                    .style_with(move |s| {
                        if narrow() && !at.is_last() {
                            s.hidden()
                        } else {
                            s
                        }
                    })
                    .child(when(
                        move || at.index() > 0 && !narrow(),
                        || separator(|t| t.mx_1()),
                    ))
                    .child(if child.is_text() {
                        text("")
                            .tabular_nums()
                            .style_with(move |s| {
                                let s = small(s);
                                if narrow() {
                                    s.text_size(px(number::text_2sm()))
                                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                                } else {
                                    s
                                }
                            })
                            .child(child)
                            .into_element()
                    } else {
                        child.into_element()
                    })
            })
    };
    // Its facts' box: 24pt (a button 40pt where narrow), in by an xs
    // button's padding; after a kept fact, its dot makes up the start.
    let facts_box = move |s: StyleRefinement| {
        let s = s.h(px(if compact(state) { 40.0 } else { 24.0 })).px_2();
        if kept() { s.pl_0() } else { s }
    };
    let popup =
        crate::popup::Popup::held(|| None, false, move |open| set_popup(state, open), false);
    // Closed, the focus goes back to the facts' button (base-ui's), so Return opens it again.
    let was_open = stored(false);
    effect(move || {
        let now = popup.is_open();
        if was_open.replace(now) && !now {
            untracked(|| popup.anchor.focus());
        }
    });
    view()
        .ml(Length::Auto)
        .mr(px(-8.0))
        .min_w_0()
        .flex_1()
        .flex_row()
        .items_center()
        .justify_end()
        .child(when(kept, move || {
            view()
                .flex_row()
                .min_w_0()
                .flex_shrink(1.0)
                .h_6()
                .items_center()
                .pl_2()
                .child(
                    props
                        .kept
                        .place(|e| e.flex_row().flex_shrink(1.0).min_w_0().items_center()),
                )
                // No space before: its chevron's own makes it up.
                .child(separator(|t| t.mr_1()))
        }))
        .child(
            when(
                move || props.details.with(Option::is_some),
                move || {
                    view()
                        .flex_shrink_0()
                        .child(
                            nsh_base::button()
                                .part_test_id(props.test_id)
                                .accessibility_label(move || narrow_name.get())
                                .element_ref(&popup.anchor)
                                .expanded(move || Some(popup.is_open()))
                                .has_popup(true)
                                .on_press(move || popup.set_open(!popup.is_open()))
                                .flex_row()
                                .flex_shrink_0()
                                .items_center()
                                .style_with(move |s| {
                                    let s = facts_box(s).rounded(px(number::radius_md()));
                                    if popup.is_open() {
                                        s.bg(color::muted())
                                            .dark(|s| s.bg(color::muted().opacity(0.5)))
                                    } else {
                                        s
                                    }
                                })
                                .focus_visible(|s| {
                                    s.ring(px(3.0))
                                        .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                                })
                                .child(facts()),
                        )
                        .child(
                            if matches!(crate::platform::idiom(), nsh_core::element::Idiom::Phone) {
                                crate::popup::phone_sheet_content(
                                    popup,
                                    move |_| Some(label()),
                                    Prop::new(None),
                                    scroll()
                                        .gap_3()
                                        .child(props.details.place(|element| element)),
                                )
                            } else {
                                crate::popup::positioner(
                                    Some(popup),
                                    None,
                                    || {},
                                    move |o| {
                                        o.placement(|| Placement::Top)
                                            .align(|| Align::End)
                                            .offset(|| px(4.0))
                                            .z_index(50)
                                            .child(
                                                scroll()
                                                    .popup_dialog()
                                                    .optional_label(move || Some(label()))
                                                    .z_index(50)
                                                    .w_72()
                                                    .p_1()
                                                    .shadow_md()
                                                    .max_h(crate::popup::available_height())
                                                    .max_w(crate::popup::available_width())
                                                    .style_with(|s| {
                                                        s.rounded(px(number::radius_lg()))
                                                            .bg(color::popover())
                                                            .text_size(px(number::text_sm()))
                                                            .line_height(LineHeight::Points(px(
                                                                number::leading_sm(),
                                                            )))
                                                            .text_color(color::popover_foreground())
                                                    })
                                                    .child(props.details.place(|e| e)),
                                            )
                                    },
                                )
                                .into_element()
                            },
                        )
                },
            )
            .otherwise(move || {
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .style_with(facts_box)
                    .child(facts())
            }),
        )
}

/// The props of [`AgentTurnFact`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnFactProps {
    /// What it says more on hover: the time's full date.
    #[prop(default)]
    pub tooltip: Prop<SharedString>,
    /// The fact.
    pub children: Prop<Children>,
    /// Its test id; its hint is `<testID>:hint`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// agentui's `AgentTurnFact`: a fact in AgentTurnInfo that says more on
/// hover, in a tooltip of its own; hovered, it alone is tinted.
#[component]
pub fn AgentTurnFact(props: AgentTurnFactProps) -> impl IntoElement {
    view()
        .part_test_id(props.test_id)
        .tooltip(label_hint(
            move || props.tooltip.get(),
            untracked(|| props.test_id.get()),
            || None,
            |_, _| {},
        ))
        // Tinted out to its sides, its words where they were.
        .mx(px(-4.0))
        .h_5()
        .px_1()
        .flex_row()
        .items_center()
        .transition_colors()
        .style_with(|s| s.rounded(px(number::radius_sm())))
        .hover(|s| {
            s.style_with(|s| {
                s.bg(color::muted())
                    .text_color(color::muted_foreground())
                    .dark(|s| s.bg(color::muted().opacity(0.5)))
            })
        })
        .children_each(props.children, |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .tabular_nums()
                    .style_with(small)
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`AgentTurnDetails`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnDetailsProps {
    /// Its heading ("This turn", "Tokens"), which names the group.
    pub label: Prop<Option<SharedString>>,
    /// A rule over it (all but the first).
    #[prop(default)]
    pub separated: Prop<bool>,
    /// Its AgentTurnDetails.
    pub children: Prop<Children>,
}

/// agentui's `AgentTurnDetails`: a list of the turn's numbers in
/// AgentTurnInfo's details, under its `label` if it has one; a rule
/// between two, edge to edge of the card.
#[component]
pub fn AgentTurnDetails(props: AgentTurnDetailsProps) -> impl IntoElement {
    let labelled = move || props.label.with(Option::is_some);
    view()
        .role(move || {
            if labelled() {
                AccessibilityRole::Group
            } else {
                AccessibilityRole::None
            }
        })
        .optional_label(move || props.label.get())
        .flex_col()
        .mx(px(-4.0))
        .px_1()
        .py_1()
        .style_with(move |s| {
            if props.separated.get() {
                s.border_t_1().border_color(color::border())
            } else {
                s
            }
        })
        .child(when(labelled, move || {
            view()
                .accessible(false)
                .h_7()
                .px_2()
                .pb_1()
                .justify_end()
                .child(
                    text(move || props.label.get().unwrap_or_default())
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(|s| {
                            s.text_size(px(number::text_2xs()))
                                .line_height(LineHeight::Points(px(number::leading_2xs())))
                                .text_color(color::subtle_foreground())
                        }),
                )
        }))
        .child(view().flex_col().child(props.children))
}

/// The props of [`AgentTurnDetail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgentTurnDetailProps {
    /// What it counts: "Input".
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// After the number: "12.0k cached".
    pub note: Prop<Option<SharedString>>,
    /// The number: "18.2k".
    pub children: Prop<Children>,
}

/// agentui's `AgentTurnDetail`: one of the turn's numbers, its label at
/// the start, the number and its note at the end.
#[component]
pub fn AgentTurnDetail(props: AgentTurnDetailProps) -> impl IntoElement {
    view()
        .flex_row()
        .min_h_7()
        .items_center()
        .gap_3()
        .px_2()
        .style_with(|s| {
            s.text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
        })
        .child(
            text(move || props.label.get())
                .style_with(|s| s.text_color(color::subtle_foreground())),
        )
        .child(
            view()
                .ml(Length::Auto)
                .flex_row()
                .items_baseline()
                .gap_1()
                .child(
                    view()
                        .flex_row()
                        .style_with(|s| s.text_color(color::foreground()))
                        .children_each(props.children, |child, _| -> AnyElement {
                            if child.is_text() {
                                text("").tabular_nums().child(child).into_element()
                            } else {
                                child.into_element()
                            }
                        }),
                )
                .child(when(
                    move || props.note.with(Option::is_some),
                    move || text(move || props.note.get().unwrap_or_default()).style_with(small),
                )),
        )
}

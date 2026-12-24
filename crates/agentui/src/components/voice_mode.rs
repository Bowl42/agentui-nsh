//! VoiceMode, VoiceModeOrb, VoiceModeStatus, VoiceModeCaptions, VoiceModeCaption, VoiceModeControls, VoiceModeButton, VoiceModeMute, VoiceModeEnd from agentui.
// tsx2rs-override: src/components/voice-mode.tsx#VoiceModeCaptions
// source-sha256: 95627d155fff9828c6da77ffcb1fcc8bb894dc2e8501fb4552f5fdaa4b128c9e
// source-rev: af666c4

use nsh_core::{
    LineHeight, element::ComponentBuilder, element::Idiom, element::StyleRefinement, prelude::*,
};

use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::icon::{IconName, glyph_stroked};

use crate::{
    platform::idiom,
    style::PartTestId,
    theme::{color, number},
};

/// agentui's `VoiceModeLabels`: its text, each agentui's `defaultLabels`'s unless given (a TSX caller's partial object, or a Rust caller's `..Default::default()`).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VoiceModeLabels {
    /// Its `connecting` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().connecting)]
    pub connecting: SharedString,
    /// Its `listening` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().listening)]
    pub listening: SharedString,
    /// Its `thinking` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().thinking)]
    pub thinking: SharedString,
    /// Its `speaking` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().speaking)]
    pub speaking: SharedString,
    /// Its `muted` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().muted)]
    pub muted: SharedString,
    /// Its `mute` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().mute)]
    pub mute: SharedString,
    /// Its `end` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().end)]
    pub end: SharedString,
    /// Its `interrupt` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().interrupt)]
    pub interrupt: SharedString,
    /// Its `captions` (agentui's `defaultLabels`'s by default).
    #[prop(default = VoiceModeLabels::default().captions)]
    pub captions: SharedString,
}

impl Default for VoiceModeLabels {
    fn default() -> Self {
        Self {
            connecting: SharedString::from("Connecting…"),
            listening: SharedString::from("Listening"),
            thinking: SharedString::from("Thinking"),
            speaking: SharedString::from("Speaking"),
            muted: SharedString::from("Muted"),
            mute: SharedString::from("Mute"),
            end: SharedString::from("End voice mode"),
            interrupt: SharedString::from("Interrupt"),
            captions: SharedString::from("Captions"),
        }
    }
}

/// agentui's `VoiceModeContext`: a context's value that holds functions, as a struct of accessors (a memo per value, a stored function per function).
#[derive(Clone, Copy)]
pub struct VoiceModeContext {
    /// Its `state`.
    pub state: Memo<VoiceModeState>,
    /// Its `variant`.
    pub variant: Memo<VoiceModeVariant>,
    /// Its `muted`.
    pub muted: Memo<bool>,
    /// Its `onMutedChange`.
    pub on_muted_change: crate::func::MaybeFunc<dyn Fn(bool)>,
    /// Its `onInterrupt`.
    pub on_interrupt: crate::func::MaybeFunc<dyn Fn()>,
    /// Its `labels`.
    pub labels: Memo<VoiceModeLabels>,
}

/// The CSS variables a [`VoiceMode`]'s style sets for its parts' classes.
#[derive(Clone, Copy)]
struct VoiceModeStyleVars {
    voice_level: Memo<f64>,
}

/// What a [`VoiceMode`] says of itself to its parts' `group-*` and container classes.
#[derive(Clone, Copy)]
pub(crate) struct VoiceModeVoiceModeGroup {
    pub(crate) variant: Prop<VoiceModeVariant>,
}

/// The kind of [`VoiceModeCaptions`]'s places (crate::places): its children by place.
pub struct VoiceModeCaptionsPlaces;

/// agentui's `VoiceModeContext`: the struct of accessors a provider gives what it makes.
#[derive(Clone, Copy)]
pub struct VoiceModeContextProvided(pub VoiceModeContext);

/// A VoiceMode's `state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum VoiceModeState {
    /// `"connecting"`.
    #[default]
    Connecting,
    /// `"listening"`.
    Listening,
    /// `"thinking"`.
    Thinking,
    /// `"speaking"`.
    Speaking,
}

/// A VoiceMode's `variant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum VoiceModeVariant {
    /// `"full"`.
    #[default]
    Full,
    /// `"bar"`.
    Bar,
}

/// A VoiceModeCaption's `speaker`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum VoiceModeCaptionSpeaker {
    /// `"agent"`.
    #[default]
    Agent,
    /// `"you"`.
    You,
}

/// The props of [`VoiceMode`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeProps {
    /// agentui's `state`.
    pub state: Prop<VoiceModeState>,
    /// agentui's `level` (default `0`).
    #[prop(default = 0.0)]
    pub level: Prop<f64>,
    /// agentui's `muted` (default `false`).
    #[prop(default)]
    pub muted: Prop<bool>,
    /// agentui's `variant` (default `"full"`).
    #[prop(default)]
    pub variant: Prop<VoiceModeVariant>,
    /// agentui's `labels`: its words, agentui's `defaultLabels` unless given.
    #[prop(default)]
    pub labels: Prop<VoiceModeLabels>,
    /// Whether the app listens to `onInterrupt` (TSX: set by the face from whether it is given).
    #[prop(default)]
    pub interruptible: Prop<bool>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`VoiceMode`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceModeEvent {
    /// agentui's `onMutedChange`.
    #[args(value)]
    MutedChange(bool),
    /// agentui's `onInterrupt`.
    Interrupt,
}

/// agentui's `VoiceMode`.
#[component]
pub fn VoiceMode(props: VoiceModeProps, cx: Scope<VoiceModeEvent>) -> impl IntoElement {
    let labels = move || -> VoiceModeLabels { props.labels.get() };
    let context = VoiceModeContext {
        state: computed(move || props.state.get()),
        variant: computed(move || props.variant.get()),
        muted: computed(move || props.muted.get()),
        on_muted_change: computed(move || {
            Some(crate::func::Func(std::rc::Rc::new(move |a0: bool| {
                cx.emit(VoiceModeEvent::MutedChange(a0))
            })
                as std::rc::Rc<dyn Fn(bool)>))
        }),
        on_interrupt: computed(move || {
            (props.interruptible.get()).then(|| {
                crate::func::Func(std::rc::Rc::new(move || cx.emit(VoiceModeEvent::Interrupt))
                    as std::rc::Rc<dyn Fn()>)
            })
        }),
        labels: computed(labels),
    };
    let heard = move || -> f64 {
        if props.state.get() == VoiceModeState::Listening && !props.muted.get()
            || props.state.get() == VoiceModeState::Speaking
        {
            1.0_f64.min(0.0_f64.max(props.level.get()))
        } else {
            0.0
        }
    };
    provide_context(VoiceModeContextProvided(context));
    let voice_level = computed(move || -> f64 { heard() });
    provide_context(VoiceModeStyleVars { voice_level });
    provide_context(VoiceModeVoiceModeGroup {
        variant: props.variant,
    });
    view()
        .style_with(move |s| {
            let s = s.text_color(color::foreground());
            let s = if props.variant.get() == VoiceModeVariant::Full {
                s.flex_row()
                    .h_full()
                    .min_h_0()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .pt_6()
                    .pb_8()
                    .pb(crate::style::pb_safe_or(32.0))
            } else {
                s
            };
            if !(props.variant.get() == VoiceModeVariant::Full) {
                s.flex_row()
                    .h_14()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_3()
                    .rounded(px(number::radius_composer()))
                    .bg(color::background())
                    .ps_3()
                    .pe_2()
                    .shadow(crate::theme::shadow::FLOAT.layers())
                    .dark(|s| s.bg(color::card()))
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`VoiceModeOrb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeOrbProps {
    /// Its test id, on whichever element it renders as.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Classes for the element agentui's `className` styles.
    pub class: Prop<Option<SharedString>>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The events of a [`VoiceModeOrb`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceModeOrbEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `VoiceModeOrb`.
#[component]
pub fn VoiceModeOrb(props: VoiceModeOrbProps, cx: Scope<VoiceModeOrbEvent>) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let state = move || -> VoiceModeState { voice_mode.state.get() };
    let muted = move || -> bool { voice_mode.muted.get() };
    let labels = move || -> VoiceModeLabels { voice_mode.labels.get() };
    let variant = move || -> VoiceModeVariant { voice_mode.variant.get() };
    let interrupts = move || -> bool {
        state() == VoiceModeState::Speaking && voice_mode.on_interrupt.get().is_some()
    };
    let style_vars = use_context::<VoiceModeStyleVars>();
    when(interrupts, move || {
        nsh_base::button()
            .part_test_id(props.test_id)
            .on_press(move || {
                if let Some(f) = voice_mode.on_interrupt.get() {
                    f()
                }
                cx.emit(VoiceModeOrbEvent::Press)
            })
            .inline_style(crate::style::justify_items("center"))
            .disabled(props.disabled)
            .accessibility_label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| Some(labels().interrupt))
            })
            .relative()
            .grid()
            .flex_shrink_0()
            .items_center()
            .rounded_full()
            .app_class(props.class)
            .cursor_pointer()
            .outline_none()
            .style_with(move |s| {
                let s = if variant() == VoiceModeVariant::Full {
                    s.size_48()
                } else {
                    s
                };
                let s = if variant() == VoiceModeVariant::Full && matches!(idiom(), Idiom::Phone) {
                    s.size_40()
                } else {
                    s
                };
                if !(variant() == VoiceModeVariant::Full) {
                    s.size_9()
                } else {
                    s
                }
            })
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(move |s| s.ring_color(color::ring().opacity(0.5)))
            })
            .child([
                view()
                    .accessible(false)
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .transition_transform()
                    .duration(crate::theme::motion::HOVER)
                    .scale(move || {
                        if reduce_motion() {
                            1.0
                        } else {
                            (0.5 + (style_vars.map_or(0.0, |v| v.voice_level.get())) * 0.5) as f32
                        }
                    })
                    .opacity(0.05)
                    .style_with(move |s| s.bg(color::foreground()))
                    .into_element(),
                view()
                    .accessible(false)
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .transition_transform()
                    .duration(crate::theme::motion::HOVER)
                    .scale(move || {
                        if reduce_motion() {
                            1.0
                        } else {
                            (0.5 + (style_vars.map_or(0.0, |v| v.voice_level.get())) * 0.3) as f32
                        }
                    })
                    .opacity(0.1)
                    .style_with(move |s| s.bg(color::foreground()))
                    .into_element(),
                view()
                    .accessibility_elements_hidden(true)
                    .inline_style(crate::style::justify_items("center"))
                    .when_some(untracked(|| props.test_id.get()), |e, id| {
                        e.test_id(&format!("{id}:disc"))
                    })
                    .style_with(move |s| {
                        let s = s
                            .relative()
                            .grid()
                            .size(relative(0.5))
                            .items_center()
                            .rounded_full()
                            .bg(color::foreground())
                            .text_color(color::background())
                            .transition_all()
                            .duration(crate::theme::motion::FADE)
                            .scale(if reduce_motion() {
                                1.0
                            } else {
                                (1.0 + (style_vars.map_or(0.0, |v| v.voice_level.get())) * 0.08)
                                    as f32
                            });
                        let s = if state() == VoiceModeState::Connecting {
                            s.bg(color::subtle_foreground())
                        } else {
                            s
                        };
                        let s = if state() == VoiceModeState::Connecting && !reduce_motion() {
                            s.animate_pulse()
                        } else {
                            s
                        };
                        let s = if state() == VoiceModeState::Thinking && !reduce_motion() {
                            s.animate_pulse()
                        } else {
                            s
                        };
                        if muted() {
                            s.bg(color::muted_foreground())
                        } else {
                            s
                        }
                    })
                    .child(when(muted, move || {
                        glyph_stroked(move || IconName::MicOff01, None, "2").size(move || {
                            px(if variant() == VoiceModeVariant::Full {
                                24.0
                            } else {
                                if !(variant() == VoiceModeVariant::Full) {
                                    12.0
                                } else {
                                    16.0
                                }
                            })
                        })
                    }))
                    .into_element(),
            ])
    })
    .otherwise(move || {
        view()
            .part_test_id(props.test_id)
            .inline_style(crate::style::justify_items("center"))
            .relative()
            .grid()
            .flex_shrink_0()
            .items_center()
            .rounded_full()
            .app_class(props.class)
            .style_with(move |s| {
                let s = if variant() == VoiceModeVariant::Full {
                    s.size_48()
                } else {
                    s
                };
                let s = if variant() == VoiceModeVariant::Full && matches!(idiom(), Idiom::Phone) {
                    s.size_40()
                } else {
                    s
                };
                if !(variant() == VoiceModeVariant::Full) {
                    s.size_9()
                } else {
                    s
                }
            })
            .child([
                view()
                    .accessible(false)
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .transition_transform()
                    .duration(crate::theme::motion::HOVER)
                    .scale(move || {
                        if reduce_motion() {
                            1.0
                        } else {
                            (0.5 + (style_vars.map_or(0.0, |v| v.voice_level.get())) * 0.5) as f32
                        }
                    })
                    .opacity(0.05)
                    .style_with(move |s| s.bg(color::foreground()))
                    .into_element(),
                view()
                    .accessible(false)
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .transition_transform()
                    .duration(crate::theme::motion::HOVER)
                    .scale(move || {
                        if reduce_motion() {
                            1.0
                        } else {
                            (0.5 + (style_vars.map_or(0.0, |v| v.voice_level.get())) * 0.3) as f32
                        }
                    })
                    .opacity(0.1)
                    .style_with(move |s| s.bg(color::foreground()))
                    .into_element(),
                view()
                    .accessibility_elements_hidden(true)
                    .inline_style(crate::style::justify_items("center"))
                    .when_some(untracked(|| props.test_id.get()), |e, id| {
                        e.test_id(&format!("{id}:disc"))
                    })
                    .style_with(move |s| {
                        let s = s
                            .relative()
                            .grid()
                            .size(relative(0.5))
                            .items_center()
                            .rounded_full()
                            .bg(color::foreground())
                            .text_color(color::background())
                            .transition_all()
                            .duration(crate::theme::motion::FADE)
                            .scale(if reduce_motion() {
                                1.0
                            } else {
                                (1.0 + (style_vars.map_or(0.0, |v| v.voice_level.get())) * 0.08)
                                    as f32
                            });
                        let s = if state() == VoiceModeState::Connecting {
                            s.bg(color::subtle_foreground())
                        } else {
                            s
                        };
                        let s = if state() == VoiceModeState::Connecting && !reduce_motion() {
                            s.animate_pulse()
                        } else {
                            s
                        };
                        let s = if state() == VoiceModeState::Thinking && !reduce_motion() {
                            s.animate_pulse()
                        } else {
                            s
                        };
                        if muted() {
                            s.bg(color::muted_foreground())
                        } else {
                            s
                        }
                    })
                    .child(when(muted, move || {
                        glyph_stroked(move || IconName::MicOff01, None, "2").size(move || {
                            px(if variant() == VoiceModeVariant::Full {
                                24.0
                            } else {
                                if !(variant() == VoiceModeVariant::Full) {
                                    12.0
                                } else {
                                    16.0
                                }
                            })
                        })
                    }))
                    .into_element(),
            ])
    })
}

/// The props of [`VoiceModeStatus`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeStatusProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `VoiceModeStatus`.
#[component]
pub fn VoiceModeStatus(props: VoiceModeStatusProps) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let state = move || -> VoiceModeState { voice_mode.state.get() };
    let muted = move || -> bool { voice_mode.muted.get() };
    let labels = move || -> VoiceModeLabels { voice_mode.labels.get() };
    let variant = move || -> VoiceModeVariant { voice_mode.variant.get() };
    let word = move || -> SharedString {
        if state() == VoiceModeState::Listening && muted() {
            labels().muted
        } else {
            {
                let o = labels();
                match state() {
                    VoiceModeState::Connecting => o.connecting.clone(),
                    VoiceModeState::Listening => o.listening.clone(),
                    VoiceModeState::Thinking => o.thinking.clone(),
                    VoiceModeState::Speaking => o.speaking.clone(),
                }
            }
        }
    };
    let grp_voice_mode = use_context::<VoiceModeVoiceModeGroup>();
    view()
        .role(AccessibilityRole::Progressbar)
        .style_with(move |s| {
            let s = s.text_color(color::muted_foreground());
            let s = if variant() == VoiceModeVariant::Full {
                s.mt_6()
                    .text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())))
            } else {
                s
            };
            let s = if !(variant() == VoiceModeVariant::Full) {
                s.w_20()
                    .flex_shrink_0()
                    .truncate()
                    .text_size(px(number::text_2sm()))
                    .line_height(LineHeight::Points(px(number::leading_2sm())))
            } else {
                s
            };
            let s = if !(variant() == VoiceModeVariant::Full) && matches!(idiom(), Idiom::Phone) {
                s.absolute()
                    .w(px(1.0))
                    .h(px(1.0))
                    .overflow_hidden()
                    .opacity(0.0)
            } else {
                s
            };
            if grp_voice_mode.is_some_and(|g| g.variant.get() == VoiceModeVariant::Full) {
                s.mb(Length::Auto)
            } else {
                s
            }
        })
        .child(when(
            move || props.children.get().is_empty(),
            move || nsh_core::prelude::text(word),
        ))
        .child(props.children)
}

/// The props of [`VoiceModeCaptions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeCaptionsProps {
    /// Its content.
    pub children: Prop<Children>,
}

#[derive(Clone, Copy)]
struct CaptionWidth {
    available: Signal<f32>,
    latest: Signal<(usize, f32)>,
    next: Stored<usize>,
    variant: Memo<VoiceModeVariant>,
}

/// agentui's `VoiceModeCaptions`.
#[component]
pub fn VoiceModeCaptions(props: VoiceModeCaptionsProps) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let labels = move || -> VoiceModeLabels { voice_mode.labels.get() };
    let variant = move || -> VoiceModeVariant { voice_mode.variant.get() };
    let r#ref = element_ref();
    let available = signal(0.0f32);
    let latest = signal((0usize, 0.0f32));
    provide_context(CaptionWidth {
        available,
        latest,
        next: stored(0usize),
        variant: voice_mode.variant,
    });
    const CAPTION_FADE: f32 = 48.0;
    crate::places::provide::<VoiceModeCaptionsPlaces>(
        move |p: &crate::places::Place, s: StyleRefinement| {
            let _ = p;
            let s = if !(variant() == VoiceModeVariant::Full) {
                s.flex_shrink_0()
            } else {
                s
            };
            if !(variant() == VoiceModeVariant::Full) && !p.last() {
                s.hidden()
            } else {
                s
            }
        },
    );
    view()
        .optional_label(move || Some(labels().captions))
        .on_layout(move |bounds: &Bounds<Points>| available.set(bounds.size.width.0))
        .element_ref(&r#ref)
        .style_with(move |s| {
            let s = s.text_color(color::foreground());
            let s = if variant() == VoiceModeVariant::Full {
                s.mt_8()
                    .flex_row()
                    .h(px(84.0))
                    .w_full()
                    .max_w(px(576.0))
                    .flex_col()
                    .justify_end()
                    .overflow_hidden()
                    .mask_linear(
                        deg(0.0),
                        [
                            (black(), relative(0.50)),
                            (transparent_black(), relative(1.0)),
                        ],
                    )
                    .text_center()
                    .text_size(px(number::text_lg()))
                    .line_height(LineHeight::Points(px(number::leading_lg())))
                    .line_height(LineHeight::Points(px(28.0)))
            } else {
                s
            };
            if !(variant() == VoiceModeVariant::Full) {
                let s = if available.get() > 0.0 && latest.get().1 > available.get() {
                    s.mask_linear(
                        deg(if crate::ui::use_direction() == crate::ui::Direction::Rtl {
                            270.0
                        } else {
                            90.0
                        }),
                        [(transparent_black(), px(0.0)), (black(), px(CAPTION_FADE))],
                    )
                } else {
                    s
                };
                s.flex_row()
                    .min_w_0()
                    .flex_1()
                    .overflow_hidden()
                    .text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())))
                    .whitespace_nowrap()
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`VoiceModeCaption`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeCaptionProps {
    /// agentui's `speaker` (default `"agent"`).
    #[prop(default)]
    pub speaker: Prop<VoiceModeCaptionSpeaker>,
    /// agentui's `interim` (default `false`).
    #[prop(default)]
    pub interim: Prop<bool>,
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `VoiceModeCaption`.
#[component]
pub fn VoiceModeCaption(props: VoiceModeCaptionProps) -> impl IntoElement {
    let width = use_context::<CaptionWidth>();
    let id = width.map_or(0, |width| {
        let id = width.next.get() + 1;
        width.next.replace(id);
        cleanup(move || {
            if width.latest.try_get().is_some_and(|(owner, _)| owner == id) {
                width.latest.try_set((0, 0.0));
            }
        });
        id
    });
    let place =
        crate::places::take::<super::voice_mode::VoiceModeCaptionsPlaces>(None, || 0, false);
    let place_node = place.as_ref().map(|(p, _)| p.node());
    view()
        .on_layout(move |bounds: &Bounds<Points>| {
            if let Some(width) = width
                && bounds.size.width.0 > 0.0
            {
                width.latest.set((id, bounds.size.width.0));
            }
        })
        .style_with(move |s| {
            let s = s.text_color(color::foreground()).flex_shrink_0();
            let s = if let Some(width) = width
                && width.variant.get() == VoiceModeVariant::Bar
            {
                let room = width.available.get();
                let shift = if room > 0.0 {
                    (room - width.latest.get().1).min(0.0)
                } else {
                    0.0
                };
                s.flex_row().ms(px(shift))
            } else {
                s
            };
            let s = if props.speaker.get() == VoiceModeCaptionSpeaker::Agent {
                s.text_color(color::foreground())
            } else {
                s
            };
            let s = if !(props.speaker.get() == VoiceModeCaptionSpeaker::Agent) {
                s.text_color(color::muted_foreground())
            } else {
                s
            };
            if props.interim.get() {
                s.text_color(color::subtle_foreground())
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .style_with(move |style| {
                        if width.is_some_and(|w| w.variant.get() == VoiceModeVariant::Bar) {
                            style.flex_shrink_0().whitespace_nowrap()
                        } else {
                            style.flex_shrink(1.0).min_w_0()
                        }
                    })
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
        .when_some(place_node, |e, n| e.element_ref(&n))
        .when_some(place, |e, place| {
            e.style_with(move |s| crate::places::style(&place, s))
        })
}

/// The props of [`VoiceModeControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeControlsProps {
    /// Its content.
    pub children: Prop<Children>,
}

/// agentui's `VoiceModeControls`.
#[component]
pub fn VoiceModeControls(props: VoiceModeControlsProps) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let variant = move || -> VoiceModeVariant { voice_mode.variant.get() };
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .style_with(move |s| {
            let s = s.text_color(color::foreground());
            let s = if variant() == VoiceModeVariant::Full {
                s.mt_8().gap_4()
            } else {
                s
            };
            if !(variant() == VoiceModeVariant::Full) {
                s.gap_1()
            } else {
                s
            }
        })
        .children_each(props.children, move |child, _| -> AnyElement {
            if child.is_text() {
                text("")
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        })
}

/// The props of [`VoiceModeButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeButtonProps {
    /// agentui's `variant`.
    #[prop(default = ButtonVariant::Secondary)]
    pub variant: Prop<ButtonVariant>,
    /// agentui's `size`.
    #[prop(default = ButtonSize::Icon)]
    pub size: Prop<ButtonSize>,
    /// agentui's `pressed`.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers call it (`aria-label`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The current one of a set (`aria-current`, a page's row): screen readers say it is selected, as React Native's `accessibilityState.selected` (nsh-base's button has no current state).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Expanded or collapsed (`aria-expanded`), for a button that shows something: `None` says neither. The element it shows is the host prop `accessibilityControls` (`aria-controls`).
    pub expanded: Prop<Option<bool>>,
    /// Busy (`aria-busy`): what it starts is under way (a list's next rows loading).
    #[prop(default)]
    pub busy: Prop<bool>,
    /// Extra press area on each side, in points (agentui's touch hit areas: `pointer-coarse:after:-inset-N`, `touch-target`).
    #[prop(default)]
    pub hit_slop: Prop<f32>,
    /// Its content.
    pub children: Prop<Children>,
}

/// The events of a [`VoiceModeButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceModeButtonEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `VoiceModeButton`.
#[component]
pub fn VoiceModeButton(
    props: VoiceModeButtonProps,
    cx: Scope<VoiceModeButtonEvent>,
) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let variant = move || -> VoiceModeVariant { voice_mode.variant.get() };
    crate::ui::button::button()
        .variant(props.variant)
        .size(props.size)
        .pressed(move || Some(props.pressed.get()))
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .current(props.current)
        .expanded(props.expanded)
        .busy(props.busy)
        .hit_slop(props.hit_slop)
        .on_press(move || cx.emit(VoiceModeButtonEvent::Press))
        .rounded_full()
        .style_with(move |s| {
            let s = if variant() == VoiceModeVariant::Full {
                s.size_12()
            } else {
                s
            };
            let s = if !(variant() == VoiceModeVariant::Full) {
                s.size_9()
            } else {
                s
            };
            if props.pressed.get() {
                s.bg(color::foreground()).text_color(color::background())
            } else {
                s
            }
        })
        .hover(|s| {
            s.style_with(move |s| {
                if props.pressed.get() {
                    s.bg(color::foreground().opacity(0.9))
                } else {
                    s
                }
            })
        })
        .child(props.children)
}

/// The props of [`VoiceModeMute`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeMuteProps {
    /// agentui's `variant`.
    #[prop(default = ButtonVariant::Secondary)]
    pub variant: Prop<ButtonVariant>,
    /// agentui's `size`.
    #[prop(default = ButtonSize::Icon)]
    pub size: Prop<ButtonSize>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The current one of a set (`aria-current`, a page's row): screen readers say it is selected, as React Native's `accessibilityState.selected` (nsh-base's button has no current state).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Expanded or collapsed (`aria-expanded`), for a button that shows something: `None` says neither. The element it shows is the host prop `accessibilityControls` (`aria-controls`).
    pub expanded: Prop<Option<bool>>,
    /// Busy (`aria-busy`): what it starts is under way (a list's next rows loading).
    #[prop(default)]
    pub busy: Prop<bool>,
    /// Extra press area on each side, in points (agentui's touch hit areas: `pointer-coarse:after:-inset-N`, `touch-target`).
    #[prop(default)]
    pub hit_slop: Prop<f32>,
}

/// agentui's `VoiceModeMute`.
#[component]
pub fn VoiceModeMute(props: VoiceModeMuteProps) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let muted = move || -> bool { voice_mode.muted.get() };
    let labels = move || -> VoiceModeLabels { voice_mode.labels.get() };
    self::voice_mode_button()
        .accessibility_label(move || Some(labels().mute))
        .pressed(muted)
        .on_press(move || {
            if let Some(f) = voice_mode.on_muted_change.get() {
                (f)(!muted());
            };
        })
        .variant(props.variant)
        .size(props.size)
        .disabled(props.disabled)
        .current(props.current)
        .expanded(props.expanded)
        .busy(props.busy)
        .hit_slop(props.hit_slop)
        .child(
            glyph_stroked(
                move || {
                    if muted() {
                        IconName::MicOff01
                    } else {
                        IconName::Mic01
                    }
                },
                None,
                "2",
            )
            .size(px(16.0)),
        )
}

/// The props of [`VoiceModeEnd`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceModeEndProps {
    /// agentui's `variant`.
    #[prop(default = ButtonVariant::Default)]
    pub variant: Prop<ButtonVariant>,
    /// agentui's `size`.
    #[prop(default = ButtonSize::Icon)]
    pub size: Prop<ButtonSize>,
    /// agentui's `pressed`.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// No presses, shown disabled.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The current one of a set (`aria-current`, a page's row): screen readers say it is selected, as React Native's `accessibilityState.selected` (nsh-base's button has no current state).
    #[prop(default)]
    pub current: Prop<bool>,
    /// Expanded or collapsed (`aria-expanded`), for a button that shows something: `None` says neither. The element it shows is the host prop `accessibilityControls` (`aria-controls`).
    pub expanded: Prop<Option<bool>>,
    /// Busy (`aria-busy`): what it starts is under way (a list's next rows loading).
    #[prop(default)]
    pub busy: Prop<bool>,
    /// Extra press area on each side, in points (agentui's touch hit areas: `pointer-coarse:after:-inset-N`, `touch-target`).
    #[prop(default)]
    pub hit_slop: Prop<f32>,
}

/// The events of a [`VoiceModeEnd`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceModeEndEvent {
    /// It was pressed (`onClick`).
    Press,
}

/// agentui's `VoiceModeEnd`.
#[component]
pub fn VoiceModeEnd(props: VoiceModeEndProps, cx: Scope<VoiceModeEndEvent>) -> impl IntoElement {
    let voice_mode = use_context::<VoiceModeContextProvided>()
        .map(|c| c.0)
        .expect("useVoiceMode: outside its provider");
    let labels = move || -> VoiceModeLabels { voice_mode.labels.get() };
    self::voice_mode_button()
        .accessibility_label(move || Some(labels().end))
        .variant(props.variant)
        .size(props.size)
        .pressed(props.pressed)
        .disabled(props.disabled)
        .current(props.current)
        .expanded(props.expanded)
        .busy(props.busy)
        .hit_slop(props.hit_slop)
        .on_press(move || cx.emit(VoiceModeEndEvent::Press))
        .child(glyph_stroked(move || IconName::Cancel01, None, "2").size(px(16.0)))
}

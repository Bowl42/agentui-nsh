//! Clamp: agentui's `src/components/clamp.tsx`, written by hand (tools/tsx2rs
//!, "The turn's family by hand"): long content cut to a
//! number of lines over a "Show all" button and its length.
// tsx2rs-override: src/components/clamp.tsx#Clamp
// source-sha256: 93796932fed4a0261e665637a40b1eeff972633e1ff06d14280c9f2e869f72f5
// source-rev: af666c4

use std::cell::Cell;
use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use nsh_core::{LineHeight, element::StyleRefinement, prelude::*};
use regex::Regex;

use crate::func::Func;
use crate::style::PartTestId;
use crate::theme::{color, number};
use crate::ui::icon::{IconName, IconTone, glyph, glyph_stroked};
use crate::ui::text::{InvertedText, TextSize, TextTone, TextWeight, plain_text};

/// Scroll viewport shared by scroll containers so an open [`Clamp`] measures
/// its sticky reading bar on scroll without polling.
#[derive(Clone, Copy)]
pub struct ClampScroll {
    /// The scrolling viewport element.
    pub viewport: ElementRef,
    /// Reactive scroll offset that updates whenever the viewport scrolls.
    pub offset: Memo<f64>,
}

type Counts = Func<dyn Fn(f64) -> SharedString>;

pub(super) fn should_clamp(lines: usize, limit: usize) -> bool {
    lines >= limit.saturating_mul(2)
}

/// Before measurement, cap without a fade. Only a confirmed fold fades its last two lines.
pub(super) fn capped(
    style: StyleRefinement,
    limit: usize,
    lead: f32,
    clamped: bool,
) -> StyleRefinement {
    let end = limit as f32 * lead;
    let style = style.max_h(px(end));
    if !clamped {
        return style;
    }
    let start = (end - 2.0 * lead).max(0.0);
    style.mask_linear(
        deg(180.0),
        vec![(black(), px(start)), (transparent_black(), px(end))],
    )
}

fn counts(f: fn(f64) -> String) -> Counts {
    Func(Rc::new(move |n: f64| SharedString::from(f(n))) as Rc<dyn Fn(f64) -> SharedString>)
}

/// agentui's `ClampLabels`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ClampLabels {
    /// The button while cut: "Show all".
    #[prop(default = ClampLabels::default().more)]
    pub more: SharedString,
    /// The button while open: "Show less".
    #[prop(default = ClampLabels::default().less)]
    pub less: SharedString,
    /// Its length in lines: "12 lines".
    #[prop(default = ClampLabels::default().lines)]
    pub lines: Counts,
    /// Its length in words: "40 words".
    #[prop(default = ClampLabels::default().words)]
    pub words: Counts,
    /// The reading bar's button that closes it: "Collapse".
    #[prop(default = ClampLabels::default().collapse)]
    pub collapse: SharedString,
}

impl Default for ClampLabels {
    fn default() -> Self {
        Self {
            more: "Show all".into(),
            less: "Show less".into(),
            lines: counts(|n| format!("{n} {}", if n == 1.0 { "line" } else { "lines" })),
            words: counts(|n| format!("{n} {}", if n == 1.0 { "word" } else { "words" })),
            collapse: "Collapse".into(),
        }
    }
}

/// agentui's `wordsIn`: words of spaced scripts, and each character of
/// Han, Hiragana and Katakana.
pub fn words_in(text: &str) -> usize {
    static UNSPACED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\p{Han}\p{Hiragana}\p{Katakana}]").unwrap());
    static WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[^\s]*[\p{L}\p{N}][^\s]*").unwrap());
    UNSPACED.find_iter(text).count() + WORD.find_iter(&UNSPACED.replace_all(text, " ")).count()
}

/// The props of [`Clamp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ClampProps {
    /// The content, when it is text (shown as agentui's text; its words
    /// are counted).
    pub text: Prop<Option<SharedString>>,
    /// What its words are counted in when the content is not text (its
    /// plain equivalent).
    pub plain: Prop<Option<SharedString>>,
    /// The content, when it is not text.
    #[prop(default)]
    pub children: Prop<Children>,
    /// Lines shown while it is cut; cut only from twice as many (default 6).
    #[prop(default = 6.0)]
    pub lines: Prop<f64>,
    /// Use the larger line height of a plan or user bubble for measurement and clipping.
    #[prop(default)]
    pub display_leading: Prop<bool>,
    /// Open (controlled).
    pub open: Prop<Option<bool>>,
    /// Open at first (uncontrolled).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ClampLabels>,
    /// Whose it is, shown in the sticky reading bar while open and scrolled past its start.
    pub title: Prop<Option<SharedString>>,
    /// Overrides `labels.lines(total)` when supplied by a caller whose formatter cannot cross.
    pub lines_label: Prop<Option<SharedString>>,
    /// Overrides `labels.words(words)` when supplied by a caller whose formatter cannot cross.
    pub words_label: Prop<Option<SharedString>>,
    /// Forces inverted surface ink (e.g. inside a TSX `InvertedTextContext`).
    #[prop(default)]
    pub inverted: Prop<bool>,
    /// After the button and its length (a copy button).
    pub actions: Prop<Option<Slot>>,
    /// Its test id; its parts' are `<id>:content`, `:counts`, `:lines`,
    /// `:words`, `:bar`, and `:progress`.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
}

/// A test id of a part, `<id>:<suffix>`.
#[derive(Clone, Copy)]
pub(crate) struct ReadingBar {
    pub past: Signal<Option<f32>>,
    pub layout_tick: Signal<u64>,
    geometry: Signal<(f32, f32, f32)>,
}

impl ReadingBar {
    pub(crate) fn new(root: ElementRef, open: Memo<bool>, long: Memo<bool>) -> Self {
        let past: Signal<Option<f32>> = signal(None);
        let bar_geom: Signal<(f32, f32, f32)> = signal((0.0, 0.0, 0.0)); // (pin_y, start, end)
        let scroll_ctx = use_context::<ClampScroll>();
        let layout_tick = signal(0u64);
        let disposed = Rc::new(Cell::new(false));
        {
            let disposed = disposed.clone();
            cleanup(move || disposed.set(true));
        }

        let measure_bar: Rc<dyn Fn()> = {
            let disposed = disposed.clone();
            Rc::new(move || {
                if !open.get_untracked() || !long.get_untracked() || disposed.get() {
                    past.set(None);
                    return;
                }
                let disposed = disposed.clone();
                spawn(async move {
                    if disposed.get() {
                        return;
                    }
                    let root_at = root.measure();
                    let viewport = scroll_ctx.map(|sc| sc.viewport.measure());
                    let Some(root_m) = root_at.await else {
                        return;
                    };
                    if disposed.get() || !open.get_untracked() || !long.get_untracked() {
                        past.set(None);
                        return;
                    }
                    let (vp_top, vp_h, vp_left, vp_right) = if let Some(viewport) = viewport {
                        let Some(vp_m) = viewport.await else {
                            return;
                        };
                        (
                            vp_m.page.y.0,
                            vp_m.frame.size.height.0,
                            vp_m.page.x.0,
                            vp_m.page.x.0 + vp_m.frame.size.width.0,
                        )
                    } else {
                        let w = window();
                        (0.0, w.height.0, 0.0, w.width.0)
                    };
                    if disposed.get() {
                        return;
                    }
                    let box_top = root_m.page.y.0;
                    let box_h = root_m.frame.size.height.0;
                    let box_bottom = box_top + box_h;
                    // agentui: shown while its start is above the view and its end well below.
                    if box_top >= vp_top || box_bottom < vp_top + 80.0 {
                        if past.get_untracked().is_some() {
                            past.set(None);
                        }
                        return;
                    }
                    let read = ((vp_top + vp_h - box_top) / box_h.max(1.0)).clamp(0.0, 1.0);
                    if past
                        .get_untracked()
                        .is_none_or(|prev| (prev - read).abs() >= 0.005)
                    {
                        past.set(Some(read));
                    }
                    let pin_y = (vp_top - box_top).clamp(0.0, (box_h - 40.0).max(0.0));
                    let (start, end) = if scroll_ctx.is_some() {
                        let start = (root_m.page.x.0 - vp_left).max(0.0);
                        let end =
                            (vp_right - (root_m.page.x.0 + root_m.frame.size.width.0)).max(0.0);
                        (start, end)
                    } else {
                        (0.0, 0.0)
                    };
                    let next_geom = (pin_y, start, end);
                    if bar_geom.get_untracked() != next_geom {
                        bar_geom.set(next_geom);
                    }
                });
            })
        };

        // While open and long, track whether its start is scrolled past and how far.
        {
            let measure_bar = measure_bar.clone();
            effect(move || {
                let is_open = open.get();
                let is_long = long.get();
                let _ = layout_tick.get();
                if let Some(sc) = scroll_ctx
                    && is_open
                    && is_long
                {
                    let _ = sc.offset.get();
                }
                if !is_open || !is_long {
                    past.set(None);
                    return;
                }
                measure_bar();
            });
        }
        // When not inside a scroll container providing `ClampScroll`, poll lightly only
        // while expanded and long so standalone plain `scroll()` containers also work.
        if scroll_ctx.is_none() {
            let measure_bar = measure_bar.clone();
            effect(move || {
                if !open.get() || !long.get() {
                    return;
                }
                let measure_bar = measure_bar.clone();
                let handle = set_interval(Duration::from_millis(64), move || measure_bar());
                cleanup(move || handle.cancel());
            });
        }

        Self {
            past,
            layout_tick,
            geometry: bar_geom,
        }
    }

    pub(crate) fn view(
        self,
        test_id: Prop<Option<SharedString>>,
        title: impl Fn() -> Option<SharedString> + Copy + 'static,
        lines_text: impl Fn() -> SharedString + Copy + 'static,
        words_text: impl Fn() -> Option<SharedString> + Copy + 'static,
        collapse: impl Fn() -> SharedString + Copy + 'static,
        close: impl Fn() + Copy + 'static,
    ) -> impl IntoElement {
        let Self {
            past,
            geometry: bar_geom,
            ..
        } = self;
        when(
            move || past.get().is_some(),
            move || {
                // agentui: pinned to the top of what scrolls with zero layout height,
                // so it shifts nothing as it comes and goes.
                view()
                    .when_some(part_id(test_id, "bar"), |e, id| e.test_id(&id))
                    .absolute()
                    .z_index(10)
                    .flex_row()
                    .h_10()
                    .items_center()
                    .gap_2()
                    .border_b(px(1.0))
                    .ps_4()
                    .pe_2()
                    .style_with(move |s| {
                        let (pin_y, start, end) = bar_geom.get();
                        s.top(px(pin_y))
                            .left(px(-start))
                            .right(px(-end))
                            .border_color(color::border())
                            .bg(color::background().opacity(0.9))
                            .text_color(color::muted_foreground())
                            .text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                    })
                    .child(when(
                        move || title().is_some(),
                        move || {
                            text(move || title().unwrap_or_default())
                                .min_w_0()
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(|s| {
                                    s.text_color(color::foreground())
                                        .text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(number::leading_xs())))
                                })
                        },
                    ))
                    .child(
                        view()
                            .min_w_0()
                            .flex_1()
                            .h_4()
                            .overflow_hidden()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_x_1()
                            .child(
                                text(move || {
                                    let l = lines_text();
                                    if title().is_some() {
                                        SharedString::from(format!("· {l}"))
                                    } else {
                                        l
                                    }
                                })
                                .flex_shrink_0()
                                .style_with(|s| {
                                    s.text_color(color::muted_foreground())
                                        .text_size(px(number::text_xs()))
                                        .line_height(LineHeight::Points(px(number::leading_xs())))
                                }),
                            )
                            .child(when(
                                move || words_text().is_some(),
                                move || {
                                    text(move || {
                                        let w = words_text().unwrap_or_default();
                                        SharedString::from(format!("· {w}"))
                                    })
                                    .flex_shrink_0()
                                    .style_with(|s| {
                                        s.text_color(color::muted_foreground())
                                            .text_size(px(number::text_xs()))
                                            .line_height(LineHeight::Points(px(
                                                number::leading_xs(),
                                            )))
                                    })
                                },
                            )),
                    )
                    .child(
                        view()
                            .ms(Length::Auto)
                            .flex_row()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .child(
                                view()
                                    .when_some(part_id(test_id, "progress"), |e, id| e.test_id(&id))
                                    .accessible(false)
                                    .h(px(3.0))
                                    .w_16()
                                    .overflow_hidden()
                                    .rounded_full()
                                    .style_with(|s| s.bg(color::border()))
                                    .child(view().h_full().style_with(move |s| {
                                        let pct = past.get().unwrap_or(0.0);
                                        s.w(px((pct * 64.0).round())).bg(color::muted_foreground())
                                    })),
                            )
                            .child(
                                nsh_base::button()
                                    .expanded(|| Some(true))
                                    .hit_slop(EdgeInsets {
                                        top: px(8.0),
                                        right: px(0.0),
                                        bottom: px(8.0),
                                        left: px(0.0),
                                    })
                                    .on_press(close)
                                    .flex_row()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_1()
                                    .h_7()
                                    .px_3()
                                    .border_1()
                                    .style_with(|s| {
                                        s.rounded(px(number::radius_lg()))
                                            .border_color(color::border())
                                            .bg(color::background())
                                            .text_color(color::foreground())
                                    })
                                    .hover(|s| s.style_with(|s| s.bg(color::muted())))
                                    .focus_visible(|s| {
                                        s.ring(px(3.0)).style_with(|s| {
                                            s.border_color(color::ring())
                                                .ring_color(color::ring().opacity(0.5))
                                        })
                                    })
                                    .child(
                                        glyph_stroked(
                                            || IconName::ArrowUp02,
                                            Some(IconTone::Muted),
                                            "2",
                                        )
                                        .size_3p5(),
                                    )
                                    .child(plain_text(
                                        collapse,
                                        TextSize::Xs,
                                        TextTone::Default,
                                        TextWeight::Medium,
                                        false,
                                    )),
                            ),
                    )
            },
        )
    }
}

fn part_id(id: Prop<Option<SharedString>>, suffix: &str) -> Option<String> {
    untracked(|| id.get()).map(|id| format!("{id}:{suffix}"))
}

/// What [`Clamp`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClampEvent {
    /// The reader opened or closed it.
    #[args(open)]
    OpenChange(bool),
    /// Whether it is long enough to be cut changed.
    #[args(clamped)]
    ClampedChange(bool),
    /// The measured total line count changed.
    #[args(lines)]
    Measure(f64),
}

/// agentui's `Clamp`: content cut to `lines` lines of `leading-sm` while
/// closed, once it has at least twice as many lines (`total >= lines * 2`),
/// with "Show all" and its length in lines (and words, for text) under it.
/// Focus moving into the cut part opens it. Short only once wider than where
/// it was long, it stays long while it widens.
#[component]
pub fn Clamp(props: ClampProps, cx: Scope<ClampEvent>) -> impl IntoElement {
    let bubble_inverted = use_context::<crate::ui::bubble::BubbleBubbleGroup>()
        .is_some_and(|g| g.variant.get_untracked() == crate::ui::bubble::BubbleVariant::Default);
    let inverted =
        untracked(|| props.inverted.get()) || InvertedText::is_active() || bubble_inverted;
    let local = signal(untracked(|| props.default_open.get()));
    let measured: Signal<Option<(usize, f32)>> = signal(None);
    // Width when last measured long (`total >= lines * 2`), for width hysteresis.
    let long_at = Rc::new(Cell::new(None::<f32>));
    // New content is measured again.
    {
        let long_at = long_at.clone();
        effect(move || {
            props.text.with(|_| ());
            props.children.with(|_| ());
            measured.set(None);
            long_at.set(None);
        });
    }
    let limit = move || props.lines.get().max(1.0) as usize;
    let total = computed(move || measured.get().map_or(0, |(t, _)| t));
    let long = signal(false);
    {
        let long_at = long_at.clone();
        effect(move || {
            let lim = limit();
            let Some((lines, width)) = measured.get() else {
                long_at.set(None);
                long.set(false);
                return;
            };
            if should_clamp(lines, lim) {
                long_at.set(Some(width));
            } else if long_at.get().is_none_or(|w| width <= w) {
                // Short only once wider than where it was long, it stays long: being
                // long may be what widened it (a bubble a little wider when cut), and
                // the two would take turns every frame.
                long_at.set(None);
            }
            long.set(long_at.get().is_some());
        });
    }
    let open = computed(move || props.open.get().unwrap_or_else(|| local.get()));
    effect(move || cx.emit(ClampEvent::ClampedChange(long.get())));
    effect(move || cx.emit(ClampEvent::Measure(total.get() as f64)));
    let set_open = move |next: bool| {
        if props.open.get_untracked().is_none() {
            local.set(next);
        }
        cx.emit(ClampEvent::OpenChange(next));
    };
    let lead = move || {
        if props.display_leading.get() {
            number::leading_display()
        } else {
            number::leading_sm()
        }
    };
    let content = when(
        move || props.text.with(Option::is_some),
        move || {
            plain_text(
                move || props.text.get().unwrap_or_default(),
                TextSize::Sm,
                if inverted {
                    TextTone::Default
                } else {
                    TextTone::Inherit
                },
                TextWeight::Normal,
                inverted,
            )
        },
    )
    .otherwise(move || props.children.get());
    let root = element_ref();
    let cut = element_ref();
    let reading = ReadingBar::new(root, open, computed(move || long.get()));
    let ReadingBar {
        past, layout_tick, ..
    } = reading;
    let close = move || {
        let was_past = past.get_untracked().is_some();
        set_open(false);
        if was_past {
            set_timeout(Duration::ZERO, move || {
                root.reveal(
                    RevealOptions::default()
                        .vertical(ScrollAlignment::Nearest)
                        .animated(false),
                );
            });
        }
    };

    let has_words = move || props.text.with(Option::is_some) || props.plain.with(Option::is_some);
    let word_count = move || {
        props.text.with(|t| {
            props
                .plain
                .with(|p| words_in(p.as_deref().or(t.as_deref()).unwrap_or("")))
        })
    };
    let lines_text = move || {
        props
            .lines_label
            .get()
            .unwrap_or_else(|| (props.labels.get().lines)(total.get() as f64))
    };
    let words_text = move || {
        props
            .words_label
            .get()
            .unwrap_or_else(|| (props.labels.get().words)(word_count() as f64))
    };

    cut.on_focus_in(move || {
        if long.get_untracked() && !open.get_untracked() {
            set_open(true);
        }
    });
    view()
        .element_ref(&root)
        .part_test_id(props.test_id)
        .relative()
        .gap_1()
        .on_layout(move |_: &Bounds<Points>| {
            if open.get_untracked() && long.get_untracked() {
                layout_tick.update(|n| *n += 1);
            }
        })
        .child(reading.view(
            props.test_id,
            move || props.title.get(),
            lines_text,
            move || has_words().then(words_text),
            move || props.labels.get().collapse,
            close,
        ))
        .child(
            view()
                .when_some(part_id(props.test_id, "content"), |e, id| e.test_id(&id))
                .element_ref(&cut)
                .selectable(true)
                .overflow_hidden()
                .style_with(move |s| {
                    let is_open = open.get();
                    let clamped = long.get() && !is_open;
                    if clamped || (measured.get().is_none() && !is_open) {
                        capped(s, limit(), lead(), clamped)
                    } else {
                        s
                    }
                })
                .child(
                    view()
                        .flex_shrink_0()
                        .on_layout(move |b: &Bounds<Points>| {
                            let width = b.size.width.0.round();
                            if width == 0.0 {
                                return;
                            }
                            let lines = (b.size.height.0 / lead()).round() as usize;
                            let next = Some((lines, width));
                            if measured.get_untracked() != next {
                                measured.set(next);
                            }
                        })
                        .child(content),
                ),
        )
        .child(when(
            move || long.get(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        nsh_base::button()
                            .expanded(move || Some(open.get()))
                            .hit_slop(EdgeInsets::all(px(10.0)))
                            .on_press(move || {
                                if open.get_untracked() {
                                    close();
                                } else {
                                    set_open(true);
                                }
                            })
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .h_6()
                            .px_2()
                            .style_with(|s| s.rounded(px(number::radius_sm())))
                            .hover(move |s| {
                                s.style_with(move |s| {
                                    s.bg(if inverted {
                                        color::background().opacity(0.1)
                                    } else {
                                        color::foreground().opacity(0.1)
                                    })
                                })
                            })
                            .active(move |s| {
                                s.style_with(move |s| {
                                    s.bg(if inverted {
                                        color::background().opacity(0.2)
                                    } else {
                                        color::foreground().opacity(0.2)
                                    })
                                })
                            })
                            .focus_visible(|s| {
                                s.ring(px(2.0)).style_with(|s| s.ring_color(color::ring()))
                            })
                            .child(
                                glyph(
                                    move || {
                                        if open.get() {
                                            IconName::ArrowUp02
                                        } else {
                                            IconName::ArrowDown01
                                        }
                                    },
                                    inverted
                                        .then_some(crate::ui::icon::IconTone::PrimaryForeground),
                                )
                                .size(px(12.0)),
                            )
                            .child(plain_text(
                                move || {
                                    let l = props.labels.get();
                                    if open.get() { l.less } else { l.more }
                                },
                                TextSize::Xs,
                                if inverted {
                                    TextTone::Default
                                } else {
                                    TextTone::Inherit
                                },
                                TextWeight::Medium,
                                inverted,
                            )),
                    )
                    .child(
                        view()
                            .when_some(part_id(props.test_id, "counts"), |e, id| e.test_id(&id))
                            .flex_1()
                            .min_w_0()
                            .h_6()
                            .overflow_hidden()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .child(
                                view().flex_shrink_0().h_6().justify_center().child(
                                    plain_text(
                                        lines_text,
                                        TextSize::Xs,
                                        TextTone::Subtle,
                                        TextWeight::Normal,
                                        inverted,
                                    )
                                    .when_some(part_id(props.test_id, "lines"), |e, id| {
                                        e.test_id(&id)
                                    }),
                                ),
                            )
                            .child(when(has_words, move || {
                                view()
                                    .flex_shrink_0()
                                    .h_6()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        plain_text(
                                            "·",
                                            TextSize::Xs,
                                            TextTone::Subtle,
                                            TextWeight::Normal,
                                            inverted,
                                        )
                                        .accessible(false),
                                    )
                                    .child(
                                        plain_text(
                                            words_text,
                                            TextSize::Xs,
                                            TextTone::Subtle,
                                            TextWeight::Normal,
                                            inverted,
                                        )
                                        .when_some(part_id(props.test_id, "words"), |e, id| {
                                            e.test_id(&id)
                                        }),
                                    )
                            })),
                    )
                    .child(when(
                        move || props.actions.with(Option::is_some),
                        move || props.actions.place(|e| e),
                    ))
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_counted_as_agentui_counts_them() {
        assert_eq!(words_in("Update the acme helpers."), 4);
        assert_eq!(words_in("日本語 text"), 4);
        assert_eq!(words_in(" — "), 0);
        let l = ClampLabels::default();
        assert_eq!((l.lines)(1.0), "1 line");
        assert_eq!((l.words)(1.0), "1 word");
        assert_eq!((l.words)(12.0), "12 words");
    }
}

//! PictureInPicture: agentui's `src/components/picture-in-picture.tsx`,
//! written by hand:
//! a small window in a corner of its place showing what an agent is on, a
//! card with a preview or a pill of one line, dragged to another corner or
//! tucked into a side. agentui moves it with Web Animations and CSS
//! transitions of its transform, measured with `getBoundingClientRect`;
//! here its opacity, scale and translation are a native motion bound to its
//! root (moving on the UI thread), its place and size are known from its
//! layout and its place's, and a drag is the touch responder (the mouse's
//! too). Its form changes by nsh's layout animation of its frame.
// tsx2rs-override: src/components/picture-in-picture.tsx#PictureInPicture
// source-sha256: 4928e2ee0dda6698dfcaf4e8fe48ccb4117b99761579147da32523c9285becfb
// source-rev: 00d0a93
// tsx2rs-override: src/components/picture-in-picture.tsx#PictureInPictureLines
// source-sha256: 4aa8b41d7c922e13026d9efe4de9b49d4fb1405ebde3d23001632b38058f40d6
// source-rev: 00d0a93

use std::collections::HashMap;

use nsh_core::{
    LineHeight, LiveRegion, TouchEvent, TouchPhase, WheelDelta, WheelEvent,
    animation::{Easing, KeyframeTiming, MotionChannel, MotionSpec},
    element::{Idiom, LayoutCurve, LayoutTransition},
    prelude::*,
};

use crate::{
    theme::{color, ease, motion as motion_ms, number},
    ui::{
        button::{ButtonSize, ButtonVariant},
        icon::{IconName, glyph_stroked},
    },
};

/// A corner of its place, by the reading direction (agentui's
/// `PictureInPictureCorner`): start is left in a left-to-right layout, right in a right-to-left one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum PictureInPictureCorner {
    /// `"top-start"`.
    #[prop(rename = "top-start")]
    TopStart,
    /// `"top-end"`.
    #[prop(rename = "top-end")]
    TopEnd,
    /// `"bottom-start"`.
    #[prop(rename = "bottom-start")]
    BottomStart,
    /// `"bottom-end"` (agentui's default).
    #[default]
    #[prop(rename = "bottom-end")]
    BottomEnd,
}

impl PictureInPictureCorner {
    fn top(self) -> bool {
        matches!(self, Self::TopStart | Self::TopEnd)
    }

    fn start(self) -> bool {
        matches!(self, Self::TopStart | Self::BottomStart)
    }

    /// The same corner on the other side: a reading direction's corner as
    /// laid out (start is right in a right-to-left layout), and back.
    fn mirrored(self, rtl: bool) -> Self {
        if rtl {
            Self::of(self.top(), !self.start())
        } else {
            self
        }
    }

    fn of(top: bool, start: bool) -> Self {
        match (top, start) {
            (true, true) => Self::TopStart,
            (true, false) => Self::TopEnd,
            (false, true) => Self::BottomStart,
            (false, false) => Self::BottomEnd,
        }
    }
}

/// Its two forms (agentui's `PictureInPictureForm`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum PictureInPictureForm {
    /// A card with a preview.
    #[default]
    Card,
    /// A pill of one line.
    Pill,
}

/// One thing it can show (agentui's `PictureInPictureItem`). Its nodes are
/// [`crate::node::Content`]: text, or a Rust app's node. A TSX app's JSX
/// there comes through the component's `render_part` (its face's), as the
/// field is then given but has no Rust form.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct PictureInPictureItem {
    /// Its `id`.
    pub id: SharedString,
    /// Its name: a page's title, a terminal's command.
    pub title: SharedString,
    /// Before its name: a favicon, a terminal's icon.
    pub icon: Option<crate::node::Content>,
    /// The card's: a page's frame, a terminal's last lines. Given (even
    /// empty), it has a card; none, it is a pill.
    pub preview: Option<crate::node::Content>,
    /// The pill's one line; its title without.
    pub line: Option<crate::node::Content>,
    /// Beside the pill's line: "Running · 12s".
    pub status: Option<crate::node::Content>,
    /// The reader is called for: "Sign in to continue".
    pub attention: Option<crate::node::Content>,
    /// The form it opens in: a card with a preview, else a pill.
    pub form: Option<PictureInPictureForm>,
}

/// Which part of an item [`PictureInPictureProps::render_part`] renders.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct PictureInPicturePart {
    /// The item's id.
    pub id: SharedString,
    /// `"icon"`, `"preview"`, `"line"`, `"status"` or `"attention"`.
    pub part: SharedString,
}

/// agentui's `item` label: a dot's name of its place, the count and its title.
pub type SayItem = dyn Fn(usize, usize, &str) -> SharedString;

/// agentui's `PictureInPictureLabels`: each agentui's default unless given.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct PictureInPictureLabels {
    /// Its `expand` ("Expand").
    #[prop(default = PictureInPictureLabels::default().expand)]
    pub expand: SharedString,
    /// Its `close` ("Close").
    #[prop(default = PictureInPictureLabels::default().close)]
    pub close: SharedString,
    /// Its `minimize`: a card's button that makes it a pill ("Minimize").
    #[prop(default = PictureInPictureLabels::default().minimize)]
    pub minimize: SharedString,
    /// Its `restore`: a pill's line, that makes it a card ("Show the preview").
    #[prop(default = PictureInPictureLabels::default().restore)]
    pub restore: SharedString,
    /// Its `follow`: back to what the agent is on ("Follow").
    #[prop(default = PictureInPictureLabels::default().follow)]
    pub follow: SharedString,
    /// Its `untuck`: its tab while tucked, read with its title ("Bring back").
    #[prop(default = PictureInPictureLabels::default().untuck)]
    pub untuck: SharedString,
    /// Its `item`: a dot's name, "2 of 3: Pricing".
    #[prop(default = PictureInPictureLabels::default().item)]
    pub item: crate::func::Func<SayItem>,
    /// Its `keys`: how to move it by keyboard, read with its name.
    #[prop(default = PictureInPictureLabels::default().keys)]
    pub keys: crate::func::Func<dyn Fn(bool) -> SharedString>,
}

impl Default for PictureInPictureLabels {
    fn default() -> Self {
        Self {
            expand: "Expand".into(),
            close: "Close".into(),
            minimize: "Minimize".into(),
            restore: "Show the preview".into(),
            follow: "Follow".into(),
            untuck: "Bring back".into(),
            item: crate::func::Func(std::rc::Rc::new(
                |index: usize, count: usize, title: &str| {
                    SharedString::from(format!("{index} of {count}: {title}"))
                },
            )),
            keys: crate::func::Func(std::rc::Rc::new(|many: bool| {
                SharedString::from(if many {
                    "Left and right arrows go through what is open. Shift and the arrow keys move it to another corner, or tuck it into the side."
                } else {
                    "Shift and the arrow keys move it to another corner, or tuck it into the side."
                })
            })),
        }
    }
}

/// The props of [`PictureInPicture`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PictureInPictureProps {
    /// agentui's `items`.
    #[prop(default)]
    pub items: Prop<Vec<PictureInPictureItem>>,
    /// agentui's `active`: the id of the one the agent is on.
    pub active: Prop<Option<SharedString>>,
    /// agentui's `following`: the app's to keep.
    pub following: Prop<Option<bool>>,
    /// agentui's `defaultFollowing` (true).
    #[prop(default = true)]
    pub default_following: Prop<bool>,
    /// agentui's `open` (true): false, it fades and shrinks out, then is gone.
    #[prop(default = true)]
    pub open: Prop<bool>,
    /// agentui's `corner`: the app's to keep.
    pub corner: Prop<Option<PictureInPictureCorner>>,
    /// agentui's `defaultCorner` (bottom-end).
    #[prop(default)]
    pub default_corner: Prop<PictureInPictureCorner>,
    /// agentui's `tucked`: the app's to keep.
    pub tucked: Prop<Option<bool>>,
    /// agentui's `defaultTucked` (false).
    #[prop(default)]
    pub default_tucked: Prop<bool>,
    /// Whether it has an "Expand" button (agentui's `onExpand` given).
    #[prop(default)]
    pub has_expand: Prop<bool>,
    /// Whether it has a "Close" button (agentui's `onClose` given).
    #[prop(default)]
    pub has_close: Prop<bool>,
    /// agentui's `inset`: its distance from its place's edges (16).
    #[prop(default = 16.0)]
    pub inset: Prop<f64>,
    /// agentui's `aspectRatio`: a card's preview's width to its height (1.6).
    #[prop(default = 1.6)]
    pub aspect_ratio: Prop<f64>,
    /// agentui's `labels`.
    #[prop(default)]
    pub labels: Prop<PictureInPictureLabels>,
    /// Each dot's name, over `labels.item` (port-only: a TSX caller cannot
    /// give a function label, its face says them).
    pub item_labels: Prop<Option<Vec<SharedString>>>,
    /// How to move it by keyboard, over `labels.keys` (port-only, as
    /// `item_labels`).
    pub keys_label: Prop<Option<SharedString>>,
    /// Renders an item's part given with no Rust form (a TSX app's JSX).
    pub render_part: Prop<Option<Renderer<PictureInPicturePart>>>,
    /// agentui's `className`, on its root.
    pub class: Prop<Option<SharedString>>,
    /// The test id of the window itself, gone with it (port-only: agentui's
    /// `section` is its root, gone when closed; a component's own test id
    /// names its host, which stays). By default `picture-in-picture`.
    pub window_id: Prop<Option<SharedString>>,
}

/// The events of a [`PictureInPicture`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PictureInPictureEvent {
    /// `onFollowingChange`.
    #[args(following)]
    FollowingChange(bool),
    /// `onShownChange`: the id of the one it shows.
    #[args(id)]
    ShownChange(SharedString),
    /// `onCornerChange`.
    #[args(corner)]
    CornerChange(PictureInPictureCorner),
    /// `onTuckedChange`.
    #[args(tucked)]
    TuckedChange(bool),
    /// `onExpand`: for the one it shows.
    #[args(id)]
    Expand(SharedString),
    /// `onClose`.
    Close,
}

/// Past this, a press is a drag, not a tap or a click: a finger's wider.
const DRAG_FROM_MOUSE: f32 = 4.0;
const DRAG_FROM_TOUCH: f32 = 10.0;
/// What shows of it tucked into the side: its tab, in points.
const TAB: f32 = 24.0;
/// How far ahead a flick is thrown, in ms of its speed.
const THROW_AHEAD: f32 = 120.0;
/// At most this many dots; past it, "2/12".
const MAX_DOTS: usize = 7;
/// Under a finger each dot is 28 points wide: as many as a phone's card
/// has room for beside Follow.
const MAX_COARSE_DOTS: usize = 4;

fn bezier(curve: [f32; 4]) -> Easing {
    Easing::Bezier(curve[0], curve[1], curve[2], curve[3])
}

/// Where it lands let go: the corner nearest where it was thrown, and
/// whether it tucks into its side (agentui's `onPointerUp`). `middle` is
/// its middle let go, `velocity` in points a ms; `place` its place's size;
/// `own_start` whether its corner was on the start side.
pub(crate) fn landing(
    middle: (f32, f32),
    velocity: (f32, f32),
    place: (f32, f32),
    own_start: bool,
) -> (PictureInPictureCorner, bool) {
    let speed = |v: f32| v.clamp(-3.0, 3.0);
    let x = middle.0 + speed(velocity.0) * THROW_AHEAD;
    let y = middle.1 + speed(velocity.1) * THROW_AHEAD;
    let left = x < place.0 / 2.0;
    let tuck = middle.0 < 0.0
        || middle.0 > place.0
        || (own_start && x < 0.0 && velocity.0 < 0.0)
        || (!own_start && x > place.0 && velocity.0 > 0.0);
    (PictureInPictureCorner::of(y < place.1 / 2.0, left), tuck)
}

/// Where Shift and an arrow take it (agentui's `onKeyDown`): the corner,
/// whether tucked.
pub(crate) fn shifted(
    key: &str,
    corner: PictureInPictureCorner,
    tucked: bool,
) -> Option<(PictureInPictureCorner, bool)> {
    let next = match key {
        "up" => PictureInPictureCorner::of(true, corner.start()),
        "down" => PictureInPictureCorner::of(false, corner.start()),
        "left" => PictureInPictureCorner::of(corner.top(), true),
        "right" => PictureInPictureCorner::of(corner.top(), false),
        _ => return None,
    };
    let sideways = key == "left" || key == "right";
    // Out past its own side: tucked; back from it: out again, there.
    Some(if sideways && next == corner {
        (corner, true)
    } else if sideways && tucked {
        (corner, false)
    } else {
        (next, tucked)
    })
}

/// A drag under way (agentui's `drag` ref).
#[derive(Clone, Copy, Default)]
struct Drag {
    /// Moved past the slop: "move" or "turn" (a swipe across the preview).
    mode: Mode,
    /// Its velocity, in points a ms.
    vx: f32,
    vy: f32,
    last: (f32, f32),
    time: f64,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Mode {
    #[default]
    Press,
    Move,
    Turn,
}

/// A control of its own (a button, the dots, Follow, the tab): a press on
/// it starts no drag (agentui's `[data-pip-control]`).
fn control(on_control: Stored<bool>, el: impl IntoElement) -> View {
    view()
        .on_touch(move |t: &TouchEvent| {
            if t.phase == TouchPhase::Start {
                on_control.replace(true);
            }
        })
        .child(el)
}

trait PipControl: IntoElement + Sized {
    fn pip_control(self, on_control: Stored<bool>) -> View {
        control(on_control, self)
    }
}

impl<E: IntoElement> PipControl for E {}

/// agentui's `PipButton`: a quiet icon button, named in its tooltip; a
/// press on it starts no drag.
fn pip_button(
    label: impl Fn() -> SharedString + Copy + 'static,
    name: IconName,
    round: bool,
    on_control: Stored<bool>,
    press: impl Fn() + 'static,
) -> AnyElement {
    crate::ui::button::button()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconSm)
        .hit_slop(if crate::platform::is_desktop() {
            0.0
        } else {
            8.0
        })
        .accessibility_label(move || Some(label()))
        .tooltip(crate::ui::tooltip::tooltip().child(text(label)))
        .on_press(press)
        .map(|b| if round { b.rounded_full() } else { b })
        .style_with(|s| s.text_color(color::muted_foreground()))
        .hover(|s| s.text_color(color::foreground()))
        .child(glyph_stroked(move || name, None, "2"))
        .pip_control(on_control)
        .flex_shrink_0()
        .into_element()
}

/// agentui's `PictureInPicture`: of its `items` (pages, terminals…), the
/// one the agent is on (`active`), following it as it goes; its dots (or
/// "2/12"), a swipe across its preview, a sideways scroll, ← and → or a
/// dot go through them, a "Follow" button taking it back. A card (title,
/// preview) or a pill of one line (icon, line, status), as an item says or
/// as the reader made it. Dragged by any part but its buttons, it lands in
/// the corner it is let go nearest or thrown towards; let go half past a
/// side, it tucks into it, its tab bringing it out. Shift and the arrows
/// move and tuck it too. A call for the reader (`attention`) is a strip in
/// the text's colour with a ring, read out, the window nudged once.
#[component]
pub fn PictureInPicture(
    props: PictureInPictureProps,
    cx: Scope<PictureInPictureEvent>,
) -> impl IntoElement {
    let labels = move || props.labels.get();
    let coarse = !matches!(crate::platform::idiom(), Idiom::Desktop);
    let phone = matches!(crate::platform::idiom(), Idiom::Phone);
    let own_corner = signal(untracked(|| props.default_corner.get()));
    let own_tucked = signal(untracked(|| props.default_tucked.get()));
    let open = move || props.open.get();
    let tucked = move || props.tucked.get().unwrap_or_else(|| own_tucked.get()) && open();
    // agentui's corners are by the reading direction; within, a corner is
    // where it is laid out (start is left), turned back where the app gives
    // or hears one.
    let rtl = nsh_core::element::layout_rtl;
    let corner = move || {
        props
            .corner
            .get()
            .unwrap_or_else(|| own_corner.get())
            .mirrored(rtl())
    };
    let own_following = signal(untracked(|| props.default_following.get()));
    let following = move || props.following.get().unwrap_or_else(|| own_following.get());
    let picked = signal(None::<SharedString>);
    let forms = signal(HashMap::<SharedString, PictureInPictureForm>::new());
    // Which way the last turn went, for its slide: 1 on, -1 back.
    let turned = signal(0i8);
    // Out of the page once its way out is over.
    let gone = signal(untracked(|| !props.open.get()));

    let agents = computed(move || {
        props.items.with(|items| {
            let active = props.active.get();
            items
                .iter()
                .position(|i| Some(&i.id) == active.as_ref())
                .or(if items.is_empty() { None } else { Some(0) })
        })
    });
    let shown_at = computed(move || {
        let picked_at = picked.with(|p| {
            p.as_ref().and_then(|p| {
                props
                    .items
                    .with(|items| items.iter().position(|i| &i.id == p))
            })
        });
        match picked_at {
            Some(at) if !following() => Some(at),
            _ => agents.get(),
        }
    });
    let shown = computed(move || {
        shown_at
            .get()
            .and_then(|at| props.items.with(|items| items.get(at).cloned()))
    });
    let shown_id = computed(move || shown.with(|s| s.as_ref().map(|s| s.id.clone())));
    let count = move || props.items.with(Vec::len);
    let many = move || count() > 1;
    let form = computed(move || {
        shown.with(|s| match s {
            Some(s) if s.preview.is_some() => forms
                .with(|f| f.get(&s.id).copied())
                .or(s.form)
                .unwrap_or(PictureInPictureForm::Card),
            _ => PictureInPictureForm::Pill,
        })
    });
    let card = move || form.get() == PictureInPictureForm::Card;
    let away = move || !following() && agents.get().is_some() && shown_at.get() != agents.get();
    let attention = move || shown.with(|s| s.as_ref().is_some_and(|s| s.attention.is_some()));

    let set_following = move |next: bool| {
        let was = following();
        if props.following.get_untracked().is_none() {
            own_following.set(next);
        }
        if next != was {
            cx.emit(PictureInPictureEvent::FollowingChange(next));
        }
    };
    // The one it shows, as it changes.
    effect(move || {
        if let Some(id) = shown_id.get() {
            untracked(|| cx.emit(PictureInPictureEvent::ShownChange(id)));
        }
    });

    // To the one `step` on (or back), the reader's pick from then.
    let turn = move |step: isize| {
        let Some(at) = untracked(|| shown_at.get()) else {
            return;
        };
        let next = at as isize + step;
        if next < 0 || next as usize >= untracked(count) {
            return;
        }
        let next = next as usize;
        turned.set(if step > 0 { 1 } else { -1 });
        picked.set(
            props
                .items
                .with_untracked(|items| Some(items[next].id.clone())),
        );
        // On the agent's own again: following it.
        set_following(Some(next) == untracked(|| agents.get()));
    };

    // Its motion: opacity and scale (its way in and out, a nudge, lifted
    // while dragged), translation (a drag, a settle into its place).
    let moving = motion();
    let translate_x = moving.value(MotionChannel::TranslateX);
    let translate_y = moving.value(MotionChannel::TranslateY);
    let lift = animated_value(1.0);
    let preview_x = animated_value(0.0);
    let root = element_ref();

    // Its frame in its place, and its place's size.
    let frame = signal(Bounds::<Points>::default());
    let place = signal(Size::<Points>::default());
    let width = move || frame.get().size.width.0;

    // Its way in and out (agentui's `motion-pop`): in, fading and growing
    // from 95%; out, fading and shrinking, then gone.
    let generation = stored(0u64);
    effect(move || {
        let now_open = open();
        untracked(|| {
            let now = generation.get().wrapping_add(1);
            generation.replace(now);
            if now_open {
                gone.set(false);
                let enter = MotionSpec::new(
                    KeyframeTiming::new(motion_ms::FADE).easing(bezier(ease::ENTER)),
                )
                .values(MotionChannel::Opacity, [0.0, 1.0])
                .values(MotionChannel::Scale, [0.95, 1.0]);
                for (channel, start) in enter.start_values() {
                    moving.value(channel).set(start);
                }
                let _ = moving.play(enter);
            } else if !gone.get() {
                let exit = MotionSpec::new(
                    KeyframeTiming::new(motion_ms::HOVER).easing(bezier(ease::EXIT)),
                )
                .values(MotionChannel::Opacity, [1.0, 0.0])
                .values(MotionChannel::Scale, [1.0, 0.95]);
                let end = moving.play(exit);
                let done = move || {
                    if generation.get() == now {
                        gone.set(true);
                    }
                };
                if reduce_motion() {
                    done();
                } else {
                    spawn(async move {
                        end.await;
                        done();
                    });
                    // A platform that reports no end: at the latest after it.
                    set_timeout(
                        std::time::Duration::from_millis(motion_ms::HOVER as u64 + 300),
                        done,
                    );
                }
            }
        });
    });

    // From one form to the other, its box changes size from where it was
    // (its corner kept), what it shows clipped to it meanwhile.
    let was_form = stored(untracked(|| form.get()));
    effect(move || {
        let now = form.get();
        if was_form.replace(now) != now && !reduce_motion() {
            root.animate_layout(LayoutTransition::new(
                LayoutCurve::bezier(ease::UI[0], ease::UI[1], ease::UI[2], ease::UI[3]),
                motion_ms::SIZE,
            ));
        }
    });

    // Called for the reader: nudged once as it comes.
    let calling = computed(move || {
        shown.with(|s| {
            s.as_ref()
                .filter(|s| s.attention.is_some())
                .map(|s| s.id.clone())
        })
    });
    effect(move || {
        if calling.get().is_none() || reduce_motion() {
            return;
        }
        untracked(|| {
            let _ = moving.play(
                MotionSpec::new(
                    KeyframeTiming::new(400.0).easing(Easing::Bezier(0.2, 0.0, 0.0, 1.0)),
                )
                .values(MotionChannel::Scale, [1.0, 1.04, 1.0]),
            );
        });
    });

    // From where it shows (its translation) to its place: the translation
    // let go over `motion-slide`.
    let settle = move || {
        if reduce_motion() {
            translate_x.set(0.0);
            translate_y.set(0.0);
        } else {
            let _ = translate_x.timing(0.0, motion_ms::SLIDE, bezier(ease::SLIDE));
            let _ = translate_y.timing(0.0, motion_ms::SLIDE, bezier(ease::SLIDE));
        }
    };
    // Its place's frame for a corner, tucked or not.
    let target = move |c: PictureInPictureCorner, tuck: bool| {
        let (p, f) = (place.get_untracked(), frame.get_untracked());
        let inset = props.inset.get_untracked() as f32;
        let safe = safe_area();
        let (w, h) = (f.size.width.0, f.size.height.0);
        let x = match (c.start(), tuck) {
            (true, false) => inset.max(safe.left.0),
            (true, true) => safe.left.0 + TAB - w,
            (false, false) => p.width.0 - w - inset.max(safe.right.0),
            (false, true) => p.width.0 - safe.right.0 - TAB,
        };
        let y = if c.top() {
            inset.max(safe.top.0)
        } else {
            p.height.0 - h - inset.max(safe.bottom.0)
        };
        (x, y)
    };
    // To a corner, tucked into its side or not: from where it is (its frame
    // and translation now), the translation making up the difference.
    let dragged = stored((0.0f32, 0.0f32));
    let move_to = move |next: PictureInPictureCorner, tuck: bool| {
        let (c, t) = (untracked(corner), untracked(tucked));
        if next != c || tuck != t {
            let f = frame.get_untracked();
            let (dx, dy) = dragged.get();
            let (x, y) = target(next, tuck);
            translate_x.set(f.origin.x.0 + dx - x);
            translate_y.set(f.origin.y.0 + dy - y);
            if next != c {
                let next = next.mirrored(untracked(rtl));
                if props.corner.get_untracked().is_none() {
                    own_corner.set(next);
                }
                cx.emit(PictureInPictureEvent::CornerChange(next));
            }
            if tuck != t {
                if props.tucked.get_untracked().is_none() {
                    own_tucked.set(tuck);
                }
                cx.emit(PictureInPictureEvent::TuckedChange(tuck));
            }
        }
        dragged.replace((0.0, 0.0));
        settle();
    };

    // A preview let go after a swipe: on to the next, or back in place.
    let preview_width = stored(1.0f32);
    let let_go = move |dx: f32, vx: f32| {
        let w = preview_width.get().max(1.0);
        // A quarter of it, or a flick: fast, and more than a nudge.
        let far = dx.abs() > w / 4.0 || (vx.abs() > 0.5 && dx.abs() > 32.0);
        let step = if (dx < 0.0) != untracked(rtl) { 1 } else { -1 };
        if reduce_motion() {
            preview_x.set(0.0);
        } else {
            let _ = preview_x.timing(0.0, motion_ms::SIZE, bezier(ease::UI));
        }
        if far {
            turn(step);
        }
    };

    // A press on its own buttons (and the dots, Follow, the tab) starts no
    // drag; on the preview of several, a sideways swipe turns.
    let on_control = stored(false);
    let on_preview = stored(false);
    let drag = stored(None::<Drag>);
    let mode = signal(Mode::Press);
    let slop = if coarse {
        DRAG_FROM_TOUCH
    } else {
        DRAG_FROM_MOUSE
    };
    let lift_to = move |to: f32| {
        if reduce_motion() {
            lift.set(to);
        } else {
            let _ = lift.timing(to, motion_ms::FADE, bezier(ease::UI));
        }
    };

    // A sideways scroll (a trackpad's two fingers) goes through them, a
    // turn a gesture.
    let wheel_sum = stored(0.0f32);
    let wheel_spent = stored(false);
    let wheel_rest = stored(0u64);
    let on_wheel = move |e: &WheelEvent| {
        if !untracked(many) {
            return;
        }
        let (dx, dy) = match e.delta {
            WheelDelta::Points(p) => (p.x.0, p.y.0),
            WheelDelta::Lines(p) => (p.x * 16.0, p.y * 16.0),
        };
        if dx.abs() <= dy.abs() {
            return;
        }
        let now = wheel_rest.get().wrapping_add(1);
        wheel_rest.replace(now);
        set_timeout(std::time::Duration::from_millis(200), move || {
            if wheel_rest.get() == now {
                wheel_sum.replace(0.0);
                wheel_spent.replace(false);
            }
        });
        if wheel_spent.get() {
            return;
        }
        let sum = wheel_sum.get() + dx;
        wheel_sum.replace(sum);
        if sum.abs() < 40.0 {
            return;
        }
        wheel_spent.replace(true);
        turn(if (sum > 0.0) != untracked(rtl) { 1 } else { -1 });
    };

    // Keys while it has the focus itself: ← → go through them, Shift and
    // the arrows move it, tuck it, bring it back.
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        untracked(|| {
            let keys = KeyOptions {
                for_focus: true,
                ..KeyOptions::default()
            };
            on_key_with("left", keys, move |_| {
                if many() {
                    turn(if rtl() { 1 } else { -1 });
                }
            });
            on_key_with("right", keys, move |_| {
                if many() {
                    turn(if rtl() { -1 } else { 1 });
                }
            });
            for key in ["up", "down", "left", "right"] {
                on_key_with(&format!("shift+{key}"), keys, move |_| {
                    if let Some((c, t)) = shifted(key, corner(), tucked()) {
                        if c == corner() && t == tucked() {
                            settle();
                        } else {
                            move_to(c, t);
                        }
                    }
                });
            }
        });
    });

    let item_label = move |at: usize, title: &str| {
        props
            .item_labels
            .with(|l| l.as_ref().and_then(|l| l.get(at).cloned()))
            .unwrap_or_else(|| (labels().item)(at + 1, count(), title))
    };
    let keys_label = move || {
        props
            .keys_label
            .get()
            .unwrap_or_else(|| (labels().keys)(many()))
    };

    // An item's part: its text, a Rust app's node, or the app's render.
    let part = move |name: &'static str,
                     of: fn(&PictureInPictureItem) -> &Option<crate::node::Content>|
          -> AnyElement {
        dynamic(move || {
            let Some((id, content)) =
                shown.with(|s| s.as_ref().map(|s| (s.id.clone(), of(s).clone())))
            else {
                return view().hidden().into_element();
            };
            match content {
                Some(crate::node::Content::None) => match props.render_part.get() {
                    Some(r) => r
                        .render(
                            format!("{id}:{name}"),
                            PictureInPicturePart {
                                id,
                                part: name.into(),
                            },
                        )
                        .into_element(),
                    None => view().hidden().into_element(),
                },
                Some(c) => c.place(),
                None => view().hidden().into_element(),
            }
        })
    };
    let has = move |of: fn(&PictureInPictureItem) -> &Option<crate::node::Content>| {
        shown.with(|s| s.as_ref().is_some_and(|s| of(s).is_some()))
    };
    let title = move || shown.with(|s| s.as_ref().map(|s| s.title.clone()).unwrap_or_default());

    // Where it is among several, as a count: past as many dots as fit,
    // and in a pill under a finger.
    let count_text = move || {
        text(move || format!("{}/{}", shown_at.get().map_or(0, |a| a + 1), count()))
            .test_id("picture-in-picture-count")
            .px_1()
            .style_with(|s| {
                s.text_color(color::muted_foreground())
                    .text_size(px(number::text_xs()))
                    .line_height(LineHeight::Points(px(number::leading_xs())))
            })
            .tabular_nums()
    };
    let dots = move |pill: bool| {
        view()
            .test_id("picture-in-picture-dots")
            .flex_row()
            .items_center()
            .on_touch(move |t: &TouchEvent| {
                if t.phase == TouchPhase::Start {
                    on_control.replace(true);
                }
            })
            .child(dynamic(move || {
                let n = count();
                if n > MAX_DOTS || (coarse && (pill || n > MAX_COARSE_DOTS)) {
                    return count_text().into_element();
                }
                view()
                    .flex_row()
                    .items_center()
                    .child(each(
                        move || {
                            props.items.with(|items| {
                                items.iter().map(|i| i.id.clone()).collect::<Vec<_>>()
                            })
                        },
                        |id| id.clone(),
                        move |id: ReadSignal<SharedString>, _| {
                            let id = id.get_untracked();
                            let at = {
                                let id = id.clone();
                                move || {
                                    props.items.with(|items| {
                                        items.iter().position(|i| i.id == id).unwrap_or(0)
                                    })
                                }
                            };
                            let at2 = at.clone();
                            let at3 = at.clone();
                            let current = move || shown_at.get() == Some(at3());
                            let current2 = current.clone();
                            nsh_base::button()
                                .test_id("picture-in-picture-dot")
                                .accessibility_label(move || {
                                    let at = at();
                                    let title = props.items.with(|items| {
                                        items.get(at).map(|i| i.title.clone()).unwrap_or_default()
                                    });
                                    Some(item_label(at, &title))
                                })
                                .selected(current)
                                .on_press(move || {
                                    let to = at2();
                                    if let Some(now) = shown_at.get_untracked()
                                        && to != now
                                    {
                                        turn(to as isize - now as isize);
                                    }
                                })
                                .group()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .outline_none()
                                .map(|b| if coarse { b.w_7().h_11() } else { b.size_4() })
                                .focus_visible(|s| {
                                    s.ring(px(2.0)).ring_color(|| color::ring().opacity(0.5))
                                })
                                .child(
                                    view()
                                        .size_2()
                                        .rounded_full()
                                        .accessible(false)
                                        .transition_all()
                                        .duration(motion_ms::FADE)
                                        .ease_bezier(
                                            ease::UI[0],
                                            ease::UI[1],
                                            ease::UI[2],
                                            ease::UI[3],
                                        )
                                        .style_with(move |s| {
                                            if current2() {
                                                s.bg(color::foreground()).scale(1.0)
                                            } else {
                                                s.bg(color::muted_foreground().opacity(0.4))
                                                    .scale(0.75)
                                            }
                                        })
                                        .group_hover(move |s| s.bg(color::muted_foreground())),
                                )
                                .into_element()
                        },
                    ))
                    .into_element()
            }))
    };

    let follow = move || {
        when(away, move || {
            nsh_base::button()
                .test_id("picture-in-picture-follow")
                .accessibility_label(move || Some(labels().follow))
                .on_press(move || set_following(true))
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap_1()
                .px_2()
                .map(|b| if coarse { b.h_11() } else { b.h_6() })
                .rounded_full()
                .outline_none()
                .style_with(|s| s.bg(color::foreground()))
                .focus_visible(|s| s.ring(px(3.0)).ring_color(|| color::ring().opacity(0.5)))
                .child(
                    view()
                        .size_2()
                        .scale(0.75)
                        .rounded_full()
                        .accessible(false)
                        .style_with(|s| s.bg(color::background())),
                )
                .child(
                    text(move || labels().follow)
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(|s| {
                            s.text_color(color::background())
                                .text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(number::leading_xs())))
                        }),
                )
                .pip_control(on_control)
                .flex_shrink_0()
        })
    };

    // What it shows, sliding in from the side it was turned towards.
    let slid = move |content: AnyElement| {
        let m = motion();
        let t = untracked(|| turned.get());
        if t != 0 {
            let spec =
                MotionSpec::new(KeyframeTiming::new(motion_ms::FADE).easing(bezier(ease::UI)))
                    .values(MotionChannel::Opacity, [0.0, 1.0])
                    // From the right going on (agentui's slide-in-from-right-4),
                    // the left right to left (its rtl:slide-in-from-left-4).
                    .values(
                        MotionChannel::TranslateX,
                        [
                            16.0 * f32::from(t) * if untracked(rtl) { -1.0 } else { 1.0 },
                            0.0,
                        ],
                    );
            let _ = m.entering(spec);
        }
        view().bind_motion(&m).child(content)
    };

    let attention_strip = move || {
        when(attention, move || {
            view()
                .test_id("picture-in-picture-attention")
                .accessibility_live_region(|| LiveRegion::Polite)
                .flex_row()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .style_with(|s| {
                    s.bg(color::foreground())
                        .text_color(color::background())
                        .text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                })
                .child(
                    glyph_stroked(|| IconName::Alert02, None, "2")
                        .size_4()
                        .flex_shrink_0()
                        .accessible(false),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w_0()
                        .child(part("attention", |i| &i.attention)),
                )
        })
    };

    let bar_text = |s: nsh_core::element::StyleRefinement| {
        s.text_size(px(number::text_2sm()))
            .line_height(LineHeight::Points(px(number::leading_2sm())))
    };

    let card_view = move || {
        view()
            .min_h_0()
            .overflow_hidden()
            .rounded(px(number::radius_xl()))
            .accessibility_elements_hidden(tucked)
            .pointer_events(move || {
                if tucked() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .child(
                view()
                    .test_id("picture-in-picture-bar")
                    .flex_row()
                    .h_9()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .pl_3()
                    .pr_1()
                    .style_with(bar_text)
                    .child(when(
                        move || has(|i| &i.icon),
                        move || {
                            view()
                                .size_4()
                                .flex_shrink_0()
                                .child(part("icon", |i| &i.icon))
                        },
                    ))
                    .child(
                        text(title)
                            .test_id("picture-in-picture-title")
                            .flex_1()
                            .min_w_0()
                            .number_of_lines(1)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(pip_button(
                        move || labels().minimize,
                        IconName::MinusSign,
                        false,
                        on_control,
                        move || {
                            if let Some(id) = shown_id.get_untracked() {
                                forms.update(|f| {
                                    f.insert(id, PictureInPictureForm::Pill);
                                });
                            }
                        },
                    ))
                    .child(when(
                        move || props.has_expand.get(),
                        move || {
                            pip_button(
                                move || labels().expand,
                                IconName::ArrowExpand01,
                                false,
                                on_control,
                                move || {
                                    if let Some(id) = shown_id.get_untracked() {
                                        cx.emit(PictureInPictureEvent::Expand(id));
                                    }
                                },
                            )
                        },
                    ))
                    .child(when(
                        move || props.has_close.get(),
                        move || {
                            pip_button(
                                move || labels().close,
                                IconName::Cancel01,
                                false,
                                on_control,
                                move || cx.emit(PictureInPictureEvent::Close),
                            )
                        },
                    )),
            )
            .child(
                view()
                    .test_id("picture-in-picture-content")
                    .relative()
                    .min_h_0()
                    .overflow_hidden()
                    .aspect_ratio(move || props.aspect_ratio.get() as f32)
                    .style_with(|s| s.bg(color::muted()).dark(|s| s.bg(color::background())))
                    .on_layout(move |b: &Bounds<Points>| {
                        preview_width.replace(b.size.width.0);
                    })
                    .on_touch(move |t: &TouchEvent| {
                        if t.phase == TouchPhase::Start {
                            on_preview.replace(true);
                        }
                    })
                    .child(
                        view()
                            .size_full()
                            .bind_translate_x(&preview_x)
                            .child(dynamic(move || {
                                let _ = shown_id.get();
                                slid(
                                    view()
                                        .size_full()
                                        .child(part("preview", |i| &i.preview))
                                        .into_element(),
                                )
                                .size_full()
                                .into_element()
                            })),
                    )
                    .child(when(
                        move || many() || away(),
                        move || {
                            view()
                                .absolute()
                                .left(px(8.0))
                                .right(px(8.0))
                                .bottom(px(8.0))
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .pointer_events(PointerEvents::BoxNone)
                                .child(dynamic(move || {
                                    if many() {
                                        view()
                                            .rounded_full()
                                            .p_1()
                                            .style_with(|s| {
                                                s.bg(color::background().opacity(0.9))
                                                    .shadow(crate::theme::shadow::FLOAT.layers())
                                                    .dark(|s| s.bg(color::muted().opacity(0.9)))
                                            })
                                            .child(dots(false))
                                            .into_element()
                                    } else {
                                        view().into_element()
                                    }
                                }))
                                .child(follow())
                        },
                    )),
            )
            .child(attention_strip())
    };

    let pill_view = move || {
        view()
            .test_id("picture-in-picture-pill")
            .flex_row()
            .h_10()
            .min_w_0()
            .flex_shrink_0()
            .items_center()
            .gap_2()
            .pl_3()
            .pr_1()
            .style_with(bar_text)
            .accessibility_elements_hidden(tucked)
            .pointer_events(move || {
                if tucked() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .child(dynamic(move || {
                if attention() {
                    glyph_stroked(|| IconName::Alert02, None, "2")
                        .size_4()
                        .flex_shrink_0()
                        .accessible(false)
                        .into_element()
                } else if has(|i| &i.icon) {
                    view()
                        .size_4()
                        .flex_shrink_0()
                        .child(part("icon", |i| &i.icon))
                        .into_element()
                } else {
                    view().hidden().into_element()
                }
            }))
            .child(
                nsh_base::button()
                    .test_id("picture-in-picture-line")
                    .accessibility_label(move || {
                        let s = shown.get()?;
                        let does = if s.preview.is_some() {
                            format!("{}: ", labels().restore)
                        } else if props.has_expand.get() {
                            format!("{}: ", labels().expand)
                        } else {
                            String::new()
                        };
                        let says = s
                            .attention
                            .as_ref()
                            .or(s.line.as_ref())
                            .map(|c| c.text())
                            .filter(|t| !t.is_empty())
                            .unwrap_or_else(|| s.title.clone());
                        Some(format!("{does}{says}").into())
                    })
                    .on_press(move || {
                        let Some(s) = shown.get_untracked() else {
                            return;
                        };
                        if s.preview.is_some() {
                            forms.update(|f| {
                                f.insert(s.id, PictureInPictureForm::Card);
                            });
                        } else {
                            cx.emit(PictureInPictureEvent::Expand(s.id));
                        }
                    })
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .rounded(px(number::radius_sm()))
                    .outline_none()
                    .focus_visible(|s| s.ring(px(3.0)).ring_color(|| color::ring().opacity(0.5)))
                    .child(dynamic(move || {
                        let _ = shown_id.get();
                        let line = if attention() {
                            part("attention", |i| &i.attention)
                        } else if has(|i| &i.line) {
                            part("line", |i| &i.line)
                        } else {
                            text(title).into_element()
                        };
                        let mono = !attention() && has(|i| &i.line);
                        slid(line)
                            .min_w_0()
                            .overflow_hidden()
                            .map(|v| {
                                if attention() {
                                    v.font_weight(FontWeight::MEDIUM)
                                } else if mono {
                                    v.font_family(crate::ui::text::mono_family())
                                        .style_with(|s| {
                                            s.text_size(px(number::text_xs())).line_height(
                                                LineHeight::Points(px(number::leading_xs())),
                                            )
                                        })
                                } else {
                                    v
                                }
                            })
                            .into_element()
                    }))
                    .pip_control(on_control)
                    .flex_1()
                    .min_w_0(),
            )
            .child(when(
                move || has(|i| &i.status) && !attention(),
                move || {
                    view()
                        .flex_shrink_0()
                        .style_with(|s| {
                            s.text_color(color::muted_foreground())
                                .text_size(px(number::text_xs()))
                                .line_height(LineHeight::Points(px(number::leading_xs())))
                        })
                        .child(part("status", |i| &i.status))
                },
            ))
            .child(when(attention, move || {
                view()
                    .absolute()
                    .size_0()
                    .overflow_hidden()
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .child(part("attention", |i| &i.attention))
            }))
            .child(follow())
            .child(when(many, move || dots(true)))
            .child(when(
                move || props.has_close.get(),
                move || {
                    pip_button(
                        move || labels().close,
                        IconName::Cancel01,
                        true,
                        on_control,
                        move || cx.emit(PictureInPictureEvent::Close),
                    )
                },
            ))
    };

    // Its tab while tucked: a tap, or a drag back, brings it out.
    let tab = move || {
        when(tucked, move || {
            let start = move || corner().start();
            nsh_base::button()
                .test_id("picture-in-picture-tab")
                .accessibility_label(move || {
                    Some(format!("{}: {}", labels().untuck, title()).into())
                })
                .on_press(move || {
                    root.focus();
                    move_to(corner(), false);
                })
                .size_full()
                .items_center()
                .justify_center()
                .outline_none()
                .style_with(move |s| {
                    let s = if start() {
                        s.rounded_r(px(number::radius_xl()))
                    } else {
                        s.rounded_l(px(number::radius_xl()))
                    };
                    if attention() {
                        s.bg(color::foreground()).text_color(color::background())
                    } else {
                        s.bg(color::background())
                            .text_color(color::muted_foreground())
                            .dark(|s| s.bg(color::muted()))
                    }
                })
                .hover(move |s| {
                    s.style_with(move |s| {
                        if attention() {
                            s.text_color(color::background())
                        } else {
                            s.text_color(color::foreground())
                        }
                    })
                })
                .focus_visible(|s| s.ring(px(3.0)).ring_color(|| color::ring().opacity(0.5)))
                .child(
                    glyph_stroked(
                        move || {
                            if attention() {
                                IconName::Alert02
                            } else if start() {
                                IconName::ArrowRight01
                            } else {
                                IconName::ArrowLeft01
                            }
                        },
                        None,
                        "2",
                    )
                    .size_4(),
                )
                .pip_control(on_control)
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w_6()
                .z_index(10)
                .style_with(move |s| {
                    if start() {
                        s.right(px(0.0))
                    } else {
                        s.left(px(0.0))
                    }
                })
        })
    };

    let window = move || {
        let id = untracked(|| props.window_id.get()).unwrap_or_else(|| "picture-in-picture".into());
        view()
            .test_id(&id)
            .element_ref(&root)
            .absolute()
            .z_index(20)
            .focusable(open)
            .accessible(true)
            // agentui's `section` named by its title: a region.
            .role(AccessibilityRole::Region)
            .label(title)
            .hint(keys_label)
            .accessibility_elements_hidden(move || !open())
            .pointer_events(move || {
                if open() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .bind_motion(&moving)
            .bind_scale(&lift)
            .on_layout(move |b: &Bounds<Points>| frame.set(*b))
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_wheel(on_wheel)
            .outline_none()
            .cursor(nsh_core::Cursor::Grab)
            .style_with(move |s| {
                let s = s
                    .bg(color::background())
                    .text_color(color::foreground())
                    .shadow(crate::theme::shadow::FLOAT.layers())
                    .ring(px(1.0))
                    .ring_color(|| color::foreground().opacity(0.1))
                    .dark(|s| s.bg(color::muted()));
                // Calling for the reader: a ring as strong as the text.
                let s = if attention() {
                    s.ring(px(2.0)).ring_color(color::foreground())
                } else {
                    s
                };
                // A phone's width (by its idiom), or its height on its side
                // (agentui's `max-sm:w-60`, `max-height: 30rem`).
                let narrow = phone || window().height.0 <= 480.0;
                let s = if card() {
                    s.w(px(if narrow { 240.0 } else { 320.0 }))
                        .rounded(px(number::radius_xl()))
                } else {
                    s.h_10()
                        .min_w(px(160.0))
                        .max_w(px(if phone { 240.0 } else { 384.0 }))
                        .rounded_full()
                };
                // Its place: a corner, its tab alone showing while tucked.
                let c = corner();
                let inset = props.inset.get() as f32;
                let safe = safe_area();
                let s = if c.top() {
                    s.top(px(inset.max(safe.top.0)))
                } else {
                    s.bottom(px(inset.max(safe.bottom.0)))
                };
                let side = |safe_side: f32| {
                    if tucked() {
                        px(safe_side + TAB - width())
                    } else {
                        px(inset.max(safe_side))
                    }
                };
                if c.start() {
                    s.left(side(safe.left.0))
                } else {
                    s.right(side(safe.right.0))
                }
            })
            .focus_visible(|s| s.ring(px(3.0)).ring_color(|| color::ring().opacity(0.5)))
            .app_class(props.class)
            // A press anywhere but its buttons: once moved past the slop, a
            // drag (across the preview of several, more sideways than down, a
            // turn).
            .on_touch(move |t: &TouchEvent| {
                // Pressed on anything but its controls, it takes the focus (a
                // section with a tab stop, as a browser's).
                if t.phase == TouchPhase::Start && !on_control.get() {
                    root.focus();
                }
                if matches!(t.phase, TouchPhase::End | TouchPhase::Cancel) {
                    on_control.replace(false);
                    on_preview.replace(false);
                }
            })
            .claim_touches(TouchClaim::on_move().ask(move |r: &ClaimRequest| {
                if on_control.get() || !untracked(open) {
                    return;
                }
                let d = r.event.gesture.delta;
                if d.x.0.hypot(d.y.0) >= slop {
                    r.claim();
                }
            }))
            .keep_touches(true)
            .on_responder_grant(move |e: &ResponderEvent| {
                let d = e.gesture.delta;
                let turn_mode = untracked(many)
                    && on_preview.get()
                    && untracked(card)
                    && d.x.0.abs() > d.y.0.abs() * 1.5;
                let m = if turn_mode { Mode::Turn } else { Mode::Move };
                mode.set(m);
                drag.replace(Some(Drag {
                    mode: m,
                    last: (e.page.x.0, e.page.y.0),
                    time: e.timestamp,
                    ..Drag::default()
                }));
                // Its entry done: its translation is the drag's.
                moving.value(MotionChannel::Opacity).set(1.0);
                moving.value(MotionChannel::Scale).set(1.0);
                if m == Mode::Move {
                    lift_to(1.02);
                    translate_x.set(d.x.0);
                    translate_y.set(d.y.0);
                    dragged.replace((d.x.0, d.y.0));
                } else {
                    preview_x.set(d.x.0);
                }
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let Some(mut state) = drag.get() else { return };
                // Over a frame at least: events in a burst are not a flick.
                let elapsed = ((e.timestamp - state.time) as f32).max(16.0);
                state.vx = (e.page.x.0 - state.last.0) / elapsed;
                state.vy = (e.page.y.0 - state.last.1) / elapsed;
                state.last = (e.page.x.0, e.page.y.0);
                state.time = e.timestamp;
                let d = e.gesture.delta;
                if state.mode == Mode::Turn {
                    let f = frame.get_untracked();
                    let x = e.location.x.0 + f.origin.x.0;
                    // Within it, a swipe turns; taken out past its side, it is
                    // a move after all.
                    if x >= f.origin.x.0 && x <= f.origin.x.0 + f.size.width.0 {
                        preview_x.set(d.x.0);
                        drag.replace(Some(state));
                        return;
                    }
                    let _ = preview_x.timing(0.0, motion_ms::SIZE, bezier(ease::UI));
                    state.mode = Mode::Move;
                    mode.set(Mode::Move);
                    lift_to(1.02);
                    // Catching up with the finger.
                    if !reduce_motion() {
                        let _ = translate_x.timing(d.x.0, motion_ms::HOVER, bezier(ease::UI));
                        let _ = translate_y.timing(d.y.0, motion_ms::HOVER, bezier(ease::UI));
                        dragged.replace((d.x.0, d.y.0));
                        drag.replace(Some(state));
                        return;
                    }
                }
                translate_x.set(d.x.0);
                translate_y.set(d.y.0);
                dragged.replace((d.x.0, d.y.0));
                drag.replace(Some(state));
            })
            .on_responder_release(move |e: &ResponderEvent| {
                let Some(state) = drag.replace(None) else {
                    return;
                };
                mode.set(Mode::Press);
                lift_to(1.0);
                let d = e.gesture.delta;
                if state.mode == Mode::Turn {
                    let_go(d.x.0, state.vx);
                    return;
                }
                let f = frame.get_untracked();
                let p = place.get_untracked();
                let middle = (
                    f.origin.x.0 + d.x.0 + f.size.width.0 / 2.0,
                    f.origin.y.0 + d.y.0 + f.size.height.0 / 2.0,
                );
                dragged.replace((d.x.0, d.y.0));
                let (c, t) = landing(
                    middle,
                    (state.vx, state.vy),
                    (p.width.0, p.height.0),
                    untracked(corner).start(),
                );
                move_to(c, t);
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                let Some(state) = drag.replace(None) else {
                    return;
                };
                mode.set(Mode::Press);
                lift_to(1.0);
                if state.mode == Mode::Turn {
                    let_go(0.0, 0.0);
                } else {
                    dragged.replace((0.0, 0.0));
                    settle();
                }
            })
            .child(tab())
            .child(dynamic(move || {
                if card() {
                    card_view().into_element()
                } else {
                    pill_view().into_element()
                }
            }))
    };

    // Its place (the positioned ancestor it floats in), measured; what is
    // under it takes presses beside it.
    view()
        .test_id("picture-in-picture-place")
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .on_layout(move |b: &Bounds<Points>| place.set(b.size))
        .child(when(
            move || shown.with(Option::is_some) && !gone.get(),
            window,
        ))
}

/// The props of [`PictureInPictureLines`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PictureInPictureLinesProps {
    /// agentui's `lines`: the newest last.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// agentui's `className`, on its root.
    pub class: Prop<Option<SharedString>>,
}

/// agentui's `PictureInPictureLines`: a terminal's last lines, small, for
/// a card's preview: monospaced, the newest at its foot, as many as fit.
#[component]
pub fn PictureInPictureLines(props: PictureInPictureLinesProps) -> impl IntoElement {
    view()
        .test_id("picture-in-picture-lines")
        .size_full()
        .justify_end()
        .overflow_hidden()
        .p_2()
        .style_with(|s| {
            s.bg(color::background())
                .text_color(color::foreground())
                .text_size(px(number::text_2xs()))
                .line_height(LineHeight::Points(px(16.0)))
        })
        .app_class(props.class)
        .child(each(
            move || {
                props.lines.with(|lines| {
                    let from = lines.len().saturating_sub(24);
                    (from..lines.len()).collect::<Vec<_>>()
                })
            },
            |at| *at,
            move |at: ReadSignal<usize>, _| {
                let at = at.get_untracked();
                text(move || {
                    props.lines.with(|lines| {
                        let line = lines.get(at).cloned().unwrap_or_default();
                        if line.is_empty() {
                            SharedString::from(" ")
                        } else {
                            line
                        }
                    })
                })
                .font_family(crate::ui::text::mono_family())
                .number_of_lines(1)
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use PictureInPictureCorner::*;

    #[test]
    fn it_lands_in_the_nearest_corner_or_tucks() {
        let place = (800.0, 600.0);
        // Let go in the top left quarter, still.
        assert_eq!(
            landing((100.0, 100.0), (0.0, 0.0), place, false),
            (TopStart, false)
        );
        // Thrown to the right from the left half: where it was going.
        assert_eq!(
            landing((300.0, 500.0), (2.0, 0.0), place, true),
            (BottomEnd, false)
        );
        // Its middle past the side: tucked.
        assert_eq!(
            landing((-10.0, 500.0), (0.0, 0.0), place, true),
            (BottomStart, true)
        );
        // Flicked out past its own side.
        assert_eq!(
            landing((700.0, 500.0), (3.0, 0.0), place, false),
            (BottomEnd, true)
        );
        // Flicked out past the other side: a corner there, not tucked.
        assert_eq!(
            landing((300.0, 500.0), (-3.0, 0.0), place, false),
            (BottomStart, false)
        );
    }

    #[test]
    fn shift_and_the_arrows_move_tuck_and_bring_it_back() {
        assert_eq!(shifted("up", BottomEnd, false), Some((TopEnd, false)));
        assert_eq!(
            shifted("left", BottomEnd, false),
            Some((BottomStart, false))
        );
        // Out past its own side: tucked; back: out again, there.
        assert_eq!(shifted("right", BottomEnd, false), Some((BottomEnd, true)));
        assert_eq!(shifted("left", BottomEnd, true), Some((BottomEnd, false)));
        assert_eq!(shifted("up", BottomEnd, true), Some((TopEnd, true)));
        assert_eq!(shifted("enter", BottomEnd, false), None);
    }

    #[test]
    fn its_labels_are_agentuis() {
        let l = PictureInPictureLabels::default();
        assert_eq!((l.item)(2, 3, "Pricing"), "2 of 3: Pricing");
        assert!((l.keys)(true).starts_with("Left and right arrows"));
    }
}

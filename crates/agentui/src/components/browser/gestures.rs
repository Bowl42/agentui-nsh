//! Pane geometry, measured in surface coordinates so a drag can cross
//! scroll strips, web pages and pane boundaries.
use super::*;
use nsh_core::{AccessibilityValue, Cursor, element::layout_rtl};

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum Region {
    Pane(SharedString),
    Bar(SharedString),
    Strip(SharedString),
    Focus(SharedString),
    Tab(SharedString, SharedString),
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Insert(usize),
    Center,
    Edge(SplitSide),
}

#[derive(Clone, PartialEq)]
struct Target {
    pane: SharedString,
    place: Place,
    marker: Bounds<Points>,
}

type Frames = HashMap<Region, Bounds<Points>>;

fn hit(panes: &[Pane], frames: &Frames, tab: &str, at: Point<Points>, rtl: bool) -> Option<Target> {
    for pane in panes {
        let id = pane.id.clone();
        let Some(area) = frames.get(&Region::Pane(id.clone())) else {
            continue;
        };
        let x = at.x.0 - area.origin.x.0;
        let y = at.y.0 - area.origin.y.0;
        let w = area.size.width.0;
        let h = area.size.height.0;
        let Some(bar) = frames.get(&Region::Bar(id.clone())) else {
            continue;
        };
        let in_bar = frames.get(&Region::Strip(id.clone())).is_some_and(|strip| {
            at.x >= strip.origin.x
                && at.x < strip.origin.x + strip.size.width
                && at.y >= strip.origin.y
                && at.y < strip.origin.y + strip.size.height
        });
        if !in_bar && (x < 0.0 || x >= w || y < 0.0 || y >= h) {
            continue;
        }
        let rect = |x, y, w, h| Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        };
        let (place, marker) = if in_bar {
            let x = at.x.0 - bar.origin.x.0;
            let w = bar.size.width.0;
            let mut index = 0;
            let mut line = 0.0;
            for t in &pane.tabs {
                let frame = frames.get(&Region::Tab(id.clone(), t.id.clone()))?;
                let left = frame.origin.x.0 - bar.origin.x.0;
                let right = left + frame.size.width.0;
                if (x < (left + right) * 0.5) != rtl {
                    line = if rtl { right } else { left };
                    break;
                }
                line = if rtl { left } else { right };
                index += 1;
            }
            (
                Place::Insert(index),
                rect(
                    line.clamp(0.0, (w - 2.0).max(0.0)),
                    6.0,
                    2.0,
                    bar.size.height.0 - 12.0,
                ),
            )
        } else {
            let own = pane.tabs.iter().any(|t| t.id.as_ref() == tab);
            let left = x < w / 3.0;
            let edge = left || x > 2.0 * w / 3.0;
            if own && (!edge || pane.tabs.len() == 1) {
                return None;
            }
            let place = if !edge {
                Place::Center
            } else if left != rtl {
                Place::Edge(SplitSide::Start)
            } else {
                Place::Edge(SplitSide::End)
            };
            let width = if edge { w / 2.0 } else { w };
            (
                place,
                rect(
                    if edge && !left { w / 2.0 } else { 4.0 },
                    4.0,
                    width - 4.0 - if edge { 0.0 } else { 4.0 },
                    (h - 8.0).max(0.0),
                ),
            )
        };
        return Some(Target {
            pane: id,
            place,
            marker,
        });
    }
    None
}

#[derive(Clone, Copy)]
pub(super) struct Drag {
    refs: Stored<HashMap<Region, ElementRef>>,
    target: Signal<Option<Target>>,
    pub(super) active: Signal<Option<SharedString>>,
    frames: Stored<Option<Frames>>,
    pending: Stored<Option<(Point<Points>, bool)>>,
    generation: Stored<u64>,
    state: Prop<BrowserState>,
    panes: Memo<Vec<Pane>>,
    owner: Owner,
    cx: Scope<BrowserEvent>,
}

// A caller can mount a strip before or after its Browser, outside the
// Browser context. Only these detached strips need a per-runtime lookup.
type ExternalBars = HashMap<SharedString, Drag>;

impl PartialEq for Drag {
    fn eq(&self, other: &Self) -> bool {
        self.active == other.active
    }
}

impl Drag {
    pub(super) fn publish(self, id: SharedString) {
        let bars = global::<ExternalBars>();
        bars.update(|map| {
            map.insert(id.clone(), self);
        });
        cleanup(move || {
            bars.update(|map| {
                if map.get(&id) == Some(&self) {
                    map.remove(&id);
                }
            })
        });
    }

    pub(super) fn external(id: &SharedString) -> Option<Self> {
        global::<ExternalBars>().with(|map| map.get(id).copied())
    }

    pub(super) fn new(
        state: Prop<BrowserState>,
        panes: Memo<Vec<Pane>>,
        cx: Scope<BrowserEvent>,
    ) -> Self {
        let drag = Self {
            refs: stored(HashMap::new()),
            target: signal(None),
            active: signal(None),
            frames: stored(None),
            pending: stored(None),
            generation: stored(0),
            state,
            panes,
            owner: Owner::current(),
            cx,
        };
        effect(move || {
            if drag.active.get().is_some() {
                on_key_with(
                    "escape",
                    KeyOptions {
                        when: nsh_core::keymap::When::Always,
                        ..Default::default()
                    },
                    move |_| drag.cancel(),
                );
            }
        });
        provide_context(drag);
        drag
    }

    pub(super) fn single_pane(self) -> Option<SharedString> {
        self.panes.with(|panes| match panes.as_slice() {
            [pane] => Some(pane.id.clone()),
            _ => None,
        })
    }

    // Commands can unmount the source strip. Schedule focus from the
    // Browser owner, resolving the new trigger after the keyed rows move.
    pub(super) fn command(self, tab: SharedString, to: Option<BrowserTabMove>) {
        let cur = self.state.get_untracked();
        let next = match to {
            Some(m) => {
                // A detached strip sees raw pane definitions, including
                // empty ones. Resolve its only destination after projection.
                let pane = self.single_pane().unwrap_or(m.pane);
                move_tab(&cur, &tab, &pane, m.index)
            }
            None => split_tab(&cur, &tab, SplitSide::End, None),
        };
        if next != cur {
            self.cx.emit(BrowserEvent::StateChange(next));
            self.owner.run(|| {
                request_animation_frame(move |_| {
                    if let Some(el) = self
                        .refs
                        .with(|refs| refs.get(&Region::Focus(tab)).copied())
                    {
                        el.focus();
                    }
                });
            });
        }
    }

    pub(super) fn register(self, key: Region) -> ElementRef {
        let el = element_ref();
        self.refs.with(|refs| refs.insert(key.clone(), el));
        cleanup(move || {
            self.refs.try_with(|refs| {
                if refs.get(&key) == Some(&el) {
                    refs.remove(&key);
                }
            });
        });
        el
    }

    pub(super) fn start(self, tab: SharedString, at: Point<Points>) {
        self.cancel();
        let generation = self.generation.get();
        self.active.set(Some(tab));
        self.pending.replace(Some((at, false)));
        // Queue all measurements together. Even a release in the same
        // frame must use the last pointer position.
        let reads = self.refs.with(|refs| {
            refs.iter()
                .filter(|(k, _)| !matches!(k, Region::Focus(_)))
                .map(|(k, r)| (k.clone(), r.measure()))
                .collect::<Vec<_>>()
        });
        spawn(async move {
            let mut frames = Frames::new();
            for (key, read) in reads {
                if let Some(m) = read.await {
                    frames.insert(
                        key,
                        Bounds {
                            origin: m.page,
                            size: m.frame.size,
                        },
                    );
                }
            }
            if self.generation.get() == generation {
                self.frames.replace(Some(frames));
                if let Some((point, release)) = self.pending.replace(None) {
                    self.update(point, release);
                }
            }
        });
    }

    pub(super) fn update(self, at: Point<Points>, release: bool) {
        let Some(tab) = self.active.get_untracked() else {
            return;
        };
        let Some(target) = self.frames.with(|frames| {
            frames.as_ref().map(|frames| {
                self.panes
                    .with_untracked(|panes| hit(panes, frames, &tab, at, layout_rtl()))
            })
        }) else {
            self.pending.replace(Some((at, release)));
            return;
        };
        if !release {
            self.target.set(target);
            return;
        }
        self.cancel();
        if let Some(Target { pane, place, .. }) = target {
            let cur = self.state.get_untracked();
            let next = match place {
                Place::Edge(side) => split_tab(&cur, &tab, side, Some(&pane)),
                Place::Insert(index) => move_tab(&cur, &tab, &pane, index),
                Place::Center => move_tab(&cur, &tab, &pane, usize::MAX),
            };
            if next != cur {
                self.cx.emit(BrowserEvent::StateChange(next));
            }
        }
    }

    pub(super) fn cancel(self) {
        self.generation.with(|n| *n += 1);
        self.pending.replace(None);
        self.frames.replace(None);
        self.active.set(None);
        self.target.set(None);
    }

    pub(super) fn overlay(self, id: SharedString, bar: bool) -> impl IntoElement {
        dynamic(move || {
            let Some(target) = self
                .target
                .get()
                .filter(|t| t.pane == id && matches!(t.place, Place::Insert(_)) == bar)
            else {
                return view()
                    .absolute()
                    .pointer_events(PointerEvents::None)
                    .into_element();
            };
            let b = target.marker;
            view()
                .test_id("browser-drop")
                .absolute()
                .z_index(20)
                .pointer_events(PointerEvents::None)
                .left(b.origin.x)
                .top(b.origin.y)
                .w(b.size.width)
                .h(b.size.height)
                .map(|v| {
                    if matches!(target.place, Place::Insert(_)) {
                        v.bg(color::ring())
                    } else {
                        v.border_2()
                            .border_dashed()
                            .border_color(color::ring())
                            .rounded_md()
                            .bg(color::ring().opacity(0.1))
                    }
                })
                .into_element()
        })
    }
}

const MIN: f32 = 160.0;

// Share the space above the minimum. A narrower window can therefore
// never squeeze a pane below the minimum, even after a drag to the limit.
#[derive(Clone, Copy)]
pub(super) struct Widths {
    root: Signal<f32>,
    shares: Signal<Vec<f32>>,
    count: Memo<usize>,
}

impl Widths {
    pub(super) fn new(root: Signal<f32>, count: Memo<usize>) -> Self {
        let shares = signal(Vec::new());
        effect(move || shares.set(vec![1.0 / count.get().max(1) as f32; count.get()]));
        Self {
            root,
            shares,
            count,
        }
    }
    fn room(self) -> f32 {
        (self.root.get() - MIN * self.count.get() as f32).max(0.0)
    }
    pub(super) fn width(self, i: usize) -> f32 {
        MIN + self.room() * self.shares.with(|s| s.get(i).copied().unwrap_or_default())
    }

    pub(super) fn handle(
        self,
        index: ReadSignal<usize>,
        label: impl Fn() -> SharedString + 'static,
    ) -> impl IntoElement {
        let me = element_ref();
        let initial = stored(Vec::new());
        let direction = || if layout_rtl() { -1.0 } else { 1.0 };
        let adjust = move |mut shares: Vec<f32>, delta: f32| {
            let i = index.get_untracked();
            let room = untracked(|| self.room());
            if i == 0 || i >= shares.len() || room <= 0.0 {
                return;
            }
            let change = (delta / room).clamp(-shares[i - 1], shares[i]);
            shares[i - 1] += change;
            shares[i] -= change;
            self.shares.set(shares);
        };
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            let options = KeyOptions {
                for_focus: true,
                repeat: true,
                ..Default::default()
            };
            for key in ["left", "right", "shift+left", "shift+right", "home", "end"] {
                on_key_with(key, options, move |_| {
                    let width = self.root.get_untracked();
                    let step = width * if key.starts_with("shift") { 1.0 } else { 0.1 };
                    let delta = match key {
                        "home" => -width,
                        "end" => width,
                        "left" | "shift+left" => -direction() * step,
                        _ => direction() * step,
                    };
                    adjust(self.shares.get_untracked(), delta);
                });
            }
        });
        view()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .w(px(9.0))
            .z_index(10)
            .map(|v| {
                if layout_rtl() {
                    v.right(px(-4.0))
                } else {
                    v.left(px(-4.0))
                }
            })
            .element_ref(&me)
            .cursor(Cursor::ColResize)
            .focusable(true)
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(label)
            .accessibility_value(move || {
                let i = index.get();
                let now = self.width(i.saturating_sub(1));
                Some(AccessibilityValue {
                    min: Some(MIN),
                    max: Some(now + self.width(i) - MIN),
                    now: Some(now),
                    text: None,
                })
            })
            .hover(|s| s.bg(color::ring().opacity(0.15)))
            .active(|s| s.bg(color::ring().opacity(0.3)))
            .focus_visible(|s| s.bg(color::ring().opacity(0.3)))
            .on_press(move || me.focus())
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                me.focus();
                initial.replace(self.shares.get_untracked());
            })
            .on_responder_move(move |e: &ResponderEvent| {
                adjust(initial.get(), direction() * e.gesture.delta.x.0)
            })
            .on_responder_terminate(move |_: &ResponderEvent| self.shares.set(initial.get()))
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .child(
                view()
                    .absolute()
                    .left(px(4.0))
                    .w(px(1.0))
                    .h_full()
                    .bg(color::border())
                    .pointer_events(PointerEvents::None),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_thirds_follow_direction_and_ignore_redundant_drops() {
        let pane = Pane {
            id: "left".into(),
            tabs: vec![BrowserTab::new(BrowserPage {
                id: "notes".into(),
                ..Default::default()
            })],
            ..Default::default()
        };
        let frame = |height| Bounds {
            origin: point(px(20.0), px(40.0)),
            size: size(px(300.0), px(height)),
        };
        let frames = Frames::from([
            (Region::Pane(pane.id.clone()), frame(300.0)),
            (
                Region::Bar(pane.id.clone()),
                Bounds {
                    origin: point(px(20.0), px(340.0)),
                    ..frame(48.0)
                },
            ),
        ]);
        let place = |x, tab: &str, rtl| {
            hit(
                std::slice::from_ref(&pane),
                &frames,
                tab,
                point(px(x), px(120.0)),
                rtl,
            )
            .map(|t| t.place)
        };
        assert!(place(19.0, "web", false).is_none());
        assert!(place(24.0, &pane.tabs[0].id, false).is_none());
        assert!(place(170.0, &pane.tabs[0].id, false).is_none());
        assert!(place(24.0, "web", false) == Some(Place::Edge(SplitSide::Start)));
        assert!(place(24.0, "web", true) == Some(Place::Edge(SplitSide::End)));
        assert!(place(170.0, "web", true) == Some(Place::Center));
    }
}

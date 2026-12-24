//! agentui's toasts, the runtime crate::ui::toast calls (written by hand:
//!, "Toast"). base-ui's toast manager (agentui's
//! `toast`: `add`, `update`, `close`, `promise`) over nsh-base's
//! [`nsh_base::ToastManager`] (ordered storage, enter, timeout, pause and
//! exit), and the Toaster's viewport: nsh-base's [`nsh_base::toast_stack`]
//! of [`nsh_base::toast`]s (layers, expanded on hover or a finger, swiped
//! away, Escape dismissing the newest), in agentui's look, which the
//! generated module reads from agentui's source ([`ToastLook`]).
//!
//! One manager holds its toasts in one signal; the stack's rows are keyed by
//! the toast's id, so adding, updating or closing one toast touches only its
//! row.

use std::{cell::RefCell, future::Future, rc::Rc, time::Duration};

use nsh_base::{
    Anchor, SwipeDirection, ToastMotion, ToastStackState, ToastTransitionStatus, toast_stack,
};
use nsh_core::{TouchEvent, TouchPhase, element::Idiom, prelude::*, time::now};

use crate::ui::{
    button::{ButtonSize, ButtonVariant, button},
    icon::{IconName, IconTone, glyph_stroked},
};

/// A toast's id (base-ui's: a string, the manager's own when not given).
pub type ToastId = SharedString;

/// A toast's `type` (base-ui's is free text; agentui's toasts mark these
/// with an icon).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToastKind {
    /// `"success"`.
    Success,
    /// `"info"`.
    Info,
    /// `"warning"`.
    Warning,
    /// `"error"`.
    Error,
    /// `"loading"`: a promise's toast while it waits.
    Loading,
}

/// A toast's action button (base-ui's `actionProps`): its label and what a
/// press does.
#[derive(Clone)]
pub struct ToastAction {
    /// The button's text (its `children`).
    pub label: SharedString,
    /// Its `onClick`.
    pub on_press: Rc<dyn Fn()>,
}

impl ToastAction {
    /// An action labelled `label` that runs `on_press`.
    pub fn new(label: impl Into<SharedString>, on_press: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            on_press: Rc::new(on_press),
        }
    }
}

impl PartialEq for ToastAction {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && Rc::ptr_eq(&self.on_press, &other.on_press)
    }
}

impl std::fmt::Debug for ToastAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastAction")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

/// A toast item passed from JS/TSX to [`crate::ui::Toaster`] so JS's
/// `toast()` / `toast.dismiss()` / `toast.promise()` drive the native Rust
/// stack directly.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct JsToastItem {
    /// Stable toast id.
    pub id: SharedString,
    /// Title text.
    pub title: Option<SharedString>,
    /// Description text.
    pub description: Option<SharedString>,
    /// Kind (`"success"`, `"info"`, `"warning"`, `"error"`, `"loading"`).
    pub kind: Option<SharedString>,
    /// Timeout in milliseconds (`0` for persistent; `None` for default).
    pub timeout: Option<f64>,
    /// Custom accessible label for the close button.
    pub close_label: Option<SharedString>,
    /// Test id for the toast surface.
    #[prop(rename = "testID")]
    pub test_id: Option<SharedString>,
    /// Whether JS supplies an action element through `renderAction`.
    #[prop(default)]
    pub has_action: bool,
}

impl JsToastItem {
    fn into_options(self) -> ToastOptions {
        let kind = match self.kind.as_deref() {
            Some("success") => Some(ToastKind::Success),
            Some("info") => Some(ToastKind::Info),
            Some("warning") => Some(ToastKind::Warning),
            Some("error") => Some(ToastKind::Error),
            Some("loading") => Some(ToastKind::Loading),
            _ => None,
        };
        let timeout = self.timeout.map(|ms| {
            if ms <= 0.0 || !ms.is_finite() {
                Duration::ZERO
            } else {
                Duration::from_secs_f64(ms / 1000.0)
            }
        });
        ToastOptions {
            id: Some(self.id),
            title: self.title,
            description: self.description,
            kind,
            timeout,
            action: None,
            close_label: self.close_label,
            has_action: self.has_action,
            test_id: self.test_id,
        }
    }
}

/// What [`ToastManager::add`] and [`ToastManager::update`] take (base-ui's
/// toast options).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToastOptions {
    /// Its id: one with the id of a shown toast replaces it.
    pub id: Option<ToastId>,
    /// Its title, which names it.
    pub title: Option<SharedString>,
    /// Its description.
    pub description: Option<SharedString>,
    /// Its `type`.
    pub kind: Option<ToastKind>,
    /// How long it shows before it closes by itself (base-ui's `timeout`,
    /// 5 s by default); zero: until it is closed.
    pub timeout: Option<Duration>,
    /// Its action button.
    pub action: Option<ToastAction>,
    /// Custom accessible label for its close button (falls back to agentui's `"Close toast"`).
    pub close_label: Option<SharedString>,
    /// Whether a JS `renderAction` renderer provides the action element.
    pub has_action: bool,
    /// A test id on the toast.
    pub test_id: Option<SharedString>,
}

impl ToastOptions {
    /// A toast titled `title`.
    pub fn title(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::default()
        }
    }

    /// With its id.
    pub fn id(mut self, id: impl Into<ToastId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// With a description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Of a kind (base-ui's `type`).
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Closing by itself after `timeout`; zero: never.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// With an action button.
    pub fn action(mut self, action: ToastAction) -> Self {
        self.action = Some(action);
        self
    }

    /// With a test id.
    pub fn test_id(mut self, id: impl Into<SharedString>) -> Self {
        self.test_id = Some(id.into());
        self
    }

    /// These options with `other`'s given fields over them (base-ui's
    /// `update`).
    fn merged(mut self, other: ToastOptions) -> Self {
        self.title = other.title.or(self.title);
        self.description = other.description.or(self.description);
        self.kind = other.kind.or(self.kind);
        self.timeout = other.timeout.or(self.timeout);
        self.action = other.action.or(self.action);
        self.close_label = other.close_label.or(self.close_label);
        self.has_action = other.has_action || self.has_action;
        self.test_id = other.test_id.or(self.test_id);
        self
    }
}

/// base-ui's default timeout.
const TIMEOUT: Duration = Duration::from_secs(5);
/// base-ui's default limit: toasts past the newest three are hidden
/// (`data-limited`).
pub const LIMIT: usize = 3;

struct Store {
    manager: nsh_base::ToastManager<ToastId, Rc<ToastOptions>>,
    next: u64,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            manager: nsh_base::ToastManager::new(motion()),
            next: 0,
        }
    }
}

/// The manager's enter and exit: agentui's toasts move over
/// `--motion-slide`.
fn motion() -> ToastMotion {
    let slide = Duration::from_millis(crate::theme::motion::SLIDE as u64);
    ToastMotion {
        duration: slide,
        exit_duration: slide,
        ..ToastMotion::sonner()
    }
}

/// The app's default manager's store (agentui's module-level `toast`).
#[derive(Clone, Default)]
struct DefaultStore(Rc<RefCell<Store>>);

/// A toast manager (base-ui's `createToastManager()`): what adds, updates
/// and closes the toasts a [`Toaster`](crate::ui::toast::Toaster) given it
/// shows. Copy; [`toast`] is the app's own.
#[derive(Clone, Copy, PartialEq)]
pub struct ToastManager {
    store: Signal<DefaultStore>,
}

impl std::fmt::Debug for ToastManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastManager").finish_non_exhaustive()
    }
}

impl nsh_core::element::JsValue for ToastManager {
    fn ts_type(_types: &mut nsh_core::element::TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        Err(nsh_core::element::PropError(
            "a toast manager is made in Rust".into(),
        ))
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        Ok(nsh_core::element::JsOwned::new(host, host.undefined()))
    }
}

/// The app's toast manager (agentui's `toast`): the one a Toaster shows
/// when given none.
pub fn toast() -> ToastManager {
    ToastManager {
        store: global::<DefaultStore>(),
    }
}

/// A manager of its own (base-ui's `createToastManager`), for a Toaster
/// given it; it lives as long as the app.
pub fn create_toast_manager() -> ToastManager {
    ToastManager {
        store: Owner::detached().run(|| signal_with(DefaultStore::default(), SignalEquals::Never)),
    }
}

/// The manager of the Toaster around the caller, else the app's (base-ui's
/// `useToastManager`).
pub fn use_toast_manager() -> ToastManager {
    use_context::<ToastManager>().unwrap_or_else(toast)
}

impl ToastManager {
    fn with<R>(self, f: impl FnOnce(&mut Store) -> R) -> R {
        let out = self.store.with_untracked(|s| f(&mut s.0.borrow_mut()));
        self.store.update(|_| ());
        out
    }

    /// Shows a toast (base-ui's `add`); its id.
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, options: ToastOptions) -> ToastId {
        self.with(|s| {
            let id = options.id.clone().unwrap_or_else(|| {
                s.next += 1;
                SharedString::from(format!("toast-{}", s.next))
            });
            let timeout = match options.timeout {
                Some(t) if t.is_zero() => None,
                Some(t) => Some(t),
                None if options.kind == Some(ToastKind::Loading) => None,
                None => Some(TIMEOUT),
            };
            s.manager.push(
                id.clone(),
                Rc::new(options),
                nsh_base::ToastOptions::timeout(timeout),
                now(),
            );
            id
        })
    }

    /// Changes a shown toast (base-ui's `update`): the options given over
    /// its own; its timeout starts again.
    pub fn update(self, id: &str, options: ToastOptions) {
        let Some(old) = self.store.with_untracked(|s| {
            s.0.borrow()
                .manager
                .get(&ToastId::from(id.to_string()))
                .cloned()
        }) else {
            return;
        };
        let merged = (*old).clone().merged(options);
        self.add(ToastOptions {
            id: Some(SharedString::from(id.to_string())),
            ..merged
        });
    }

    /// Closes a toast, or every toast with none (base-ui's `close`).
    pub fn close(self, id: Option<&str>) {
        self.with(|s| match id {
            Some(id) => {
                s.manager
                    .dismiss(&SharedString::from(id.to_string()), now());
            }
            None => {
                s.manager.dismiss_all(now());
            }
        });
    }

    /// A loading toast while `operation` runs, then its outcome's (base-ui's
    /// `promise`): the same toast, its kind success or error unless the
    /// outcome's options say. The operation's result.
    pub fn promise<T: 'static, E: 'static>(
        self,
        operation: impl Future<Output = Result<T, E>> + 'static,
        loading: ToastOptions,
        success: impl Fn(&T) -> ToastOptions + 'static,
        error: impl Fn(&E) -> ToastOptions + 'static,
    ) -> Spawned<Result<T, E>> {
        let id = self.add(ToastOptions {
            kind: Some(ToastKind::Loading),
            ..loading
        });
        spawn(async move {
            let result = operation.await;
            let (outcome, kind) = match &result {
                Ok(v) => (success(v), ToastKind::Success),
                Err(e) => (error(e), ToastKind::Error),
            };
            let kind = outcome.kind.unwrap_or(kind);
            // A new toast in the loading one's place: its own timeout.
            self.add(ToastOptions {
                id: Some(id),
                kind: Some(kind),
                ..outcome
            });
            result
        })
    }

    /// Whether no toast shows.
    pub fn is_empty(self) -> bool {
        self.store.with(|s| s.0.borrow().manager.is_empty())
    }

    /// The shown toasts, oldest first, with their phase (tracked).
    fn shown(self) -> Vec<Shown> {
        self.store.with(|s| {
            s.0.borrow()
                .manager
                .iter()
                .map(|(id, value, status)| Shown {
                    id: id.clone(),
                    value: value.clone(),
                    status,
                })
                .collect()
        })
    }

    /// Moves its toasts' lifecycle to now; timeouts stand while `paused`.
    fn advance(self, paused: bool) {
        let changed = self.store.with_untracked(|s| {
            let mut s = s.0.borrow_mut();
            !s.manager.is_empty() && s.manager.advance(now(), paused).changed
        });
        if changed {
            self.store.update(|_| ());
        }
    }
}

#[derive(Clone)]
struct Shown {
    id: ToastId,
    value: Rc<ToastOptions>,
    status: ToastTransitionStatus,
}

impl PartialEq for Shown {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && Rc::ptr_eq(&self.value, &other.value) && self.status == other.status
    }
}

/// Where the toasts show (agentui's `position`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPlace {
    /// The window's bottom end.
    #[default]
    BottomEnd,
    /// The window's top end: under a titlebar and the status bar.
    TopEnd,
}

/// A toast kind's mark (agentui's ToastIcon): the icon, its tone when not
/// the toast's, and whether it spins.
pub type ToastMark = Option<(IconName, Option<IconTone>, bool)>;

/// agentui's look of a Toaster, read from its source by the generated
/// module (tools/tsx2rs, `native: "toast"`).
#[derive(Clone, Copy)]
pub struct ToastLook {
    /// The toast's surface and its content's row (Toast's and ToastContent's
    /// classes).
    pub surface: &'static str,
    /// The title's and the description's column.
    pub texts: &'static str,
    /// ToastTitle's classes.
    pub title: &'static str,
    /// ToastDescription's classes.
    pub description: &'static str,
    /// ToastAction's button and its classes.
    pub action: (ButtonVariant, ButtonSize, &'static str),
    /// ToastClose's button, its classes, its icon, the icon's tone and its
    /// name (`aria-label`).
    pub close: (
        ButtonVariant,
        ButtonSize,
        &'static str,
        IconName,
        IconTone,
        &'static str,
    ),
    /// ToastIcon's span's classes.
    pub mark: &'static str,
    /// Each kind's mark.
    pub marks: fn(ToastKind) -> ToastMark,
    /// The viewport's distance from the window's edges (`inset-x-4`,
    /// `top-safe-offset-4`), its width (`max-w-sm`) and the gap between a
    /// pinned card and the stack (`gap-3`).
    pub edge: f32,
    /// The viewport's width beside a phone's.
    pub width: f32,
    /// The gap between a pinned card and the stack.
    pub gap: f32,
    /// The expanded toasts' gap (`--gap`), the collapsed layers' peek
    /// (`--peek`) and the share of the width each layer loses (`--scale`).
    pub stack: (f32, f32, f32),
    /// The swipes that close a toast, at the bottom and at the top
    /// (base-ui's `swipeDirection`): nsh-base's toast takes the sideways
    /// one, the row the one along the stack ([`toast_row`]).
    pub swipe: (&'static [SwipeDirection], &'static [SwipeDirection]),
}

/// Optional JS bridge passed by [`crate::ui::Toaster`] when driven by JS `toast()`.
pub struct JsToastBridge {
    /// Current JS toast list (`None` for Rust-only callers).
    pub items: Prop<Option<Vec<JsToastItem>>>,
    /// Renders a toast's JS action element by toast id.
    pub render_action: Prop<Option<Renderer<SharedString>>>,
    /// Notifies JS when a toast is closed by button, swipe, Escape, or timeout.
    pub on_dismiss: Rc<dyn Fn(SharedString)>,
}

/// The Toaster: its manager's toasts at `place`, `pinned` (a card that is
/// not a toast) nearest the window's edge, clear of `inset_end` at the end,
/// over `children`, which can read the manager ([`use_toast_manager`]).
pub fn toaster(
    look: ToastLook,
    manager: Option<ToastManager>,
    place: impl Fn() -> ToastPlace + Copy + 'static,
    inset_end: impl Fn() -> f32 + 'static,
    pinned: Option<AnyElement>,
    children: Prop<Children>,
) -> AnyElement {
    toaster_impl(
        look,
        manager,
        place,
        inset_end,
        pinned.map(|p| {
            view()
                .pointer_events(PointerEvents::Auto)
                .child(p)
                .into_element()
        }),
        children,
        None,
    )
}

/// [`toaster`] with a reactive `pinned` slot and an optional JS bridge ([`JsToastBridge`]).
pub fn toaster_with(
    look: ToastLook,
    manager: Option<ToastManager>,
    place: impl Fn() -> ToastPlace + Copy + 'static,
    inset_end: impl Fn() -> f32 + 'static,
    pinned: Prop<Option<Slot>>,
    children: Prop<Children>,
    js: Option<JsToastBridge>,
) -> AnyElement {
    let pinned_el = when(
        move || pinned.with(Option::is_some),
        move || {
            view()
                .pointer_events(PointerEvents::Auto)
                .child(pinned.place(|e| e))
        },
    )
    .into_element();
    toaster_impl(
        look,
        manager,
        place,
        inset_end,
        Some(pinned_el),
        children,
        js,
    )
}

fn toaster_impl(
    look: ToastLook,
    manager: Option<ToastManager>,
    place: impl Fn() -> ToastPlace + Copy + 'static,
    inset_end: impl Fn() -> f32 + 'static,
    pinned: Option<AnyElement>,
    children: Prop<Children>,
    js: Option<JsToastBridge>,
) -> AnyElement {
    let js_mode = js
        .as_ref()
        .is_some_and(|b| b.items.with_untracked(Option::is_some));
    let manager = if js_mode {
        create_toast_manager()
    } else {
        manager.unwrap_or_else(toast)
    };
    let render_action = js.as_ref().map(|b| b.render_action);
    let on_dismiss = js.as_ref().map(|b| b.on_dismiss.clone());
    if let Some(bridge) = js {
        let prev = Rc::new(RefCell::new(Vec::<JsToastItem>::new()));
        let items = bridge.items;
        effect(move || {
            let Some(next) = items.get() else { return };
            let mut old = prev.borrow_mut();
            for item in &next {
                let changed = old
                    .iter()
                    .find(|p| p.id == item.id)
                    .is_none_or(|p| p != item);
                if changed {
                    manager.add(item.clone().into_options());
                }
            }
            for item in old.iter() {
                if !next.iter().any(|n| n.id == item.id) {
                    manager.close(Some(&item.id));
                }
            }
            *old = next;
        });
    }
    provide_context(manager);
    let state = ToastStackState::new();
    // The lifecycle's clock while toasts show, paused while the stack is
    // expanded (the pointer on it, a finger down).
    let dismiss_tick = on_dismiss.clone();
    set_interval(Duration::from_millis(50), move || {
        let before: Vec<ToastId> = if dismiss_tick.is_some() {
            untracked(|| {
                manager
                    .shown()
                    .into_iter()
                    .filter(|t| t.status != ToastTransitionStatus::Ending)
                    .map(|t| t.id)
                    .collect()
            })
        } else {
            Vec::new()
        };
        manager.advance(untracked(|| state.is_expanded()));
        if let Some(cb) = &dismiss_tick {
            let after: Vec<ToastId> = untracked(|| {
                manager
                    .shown()
                    .into_iter()
                    .filter(|t| t.status != ToastTransitionStatus::Ending)
                    .map(|t| t.id)
                    .collect()
            });
            for id in before {
                if !after.contains(&id) {
                    cb(id);
                }
            }
        }
    });
    let shown = computed(move || manager.shown());
    let phone = idiom() == Idiom::Phone;
    let (gap, peek, scale) = look.stack;
    let stack_motion = ToastMotion {
        collapsed_peek: px(peek),
        expanded_gap: px(gap),
        collapsed_scale_step: scale,
        collapsed_visible: LIMIT,
        ..motion()
    };
    let dismiss_cancel = on_dismiss.clone();
    let stack = toast_stack()
        .placement(move || match place() {
            ToastPlace::BottomEnd => Anchor::BottomRight,
            ToastPlace::TopEnd => Anchor::TopRight,
        })
        .motion(move || {
            let mut m = stack_motion;
            if reduce_motion() {
                m.duration = Duration::ZERO;
                m.exit_duration = Duration::ZERO;
            }
            m
        })
        .state(state)
        .on_cancel(move || {
            let newest = untracked(|| {
                shown.with(|s| {
                    s.iter()
                        .rev()
                        .find(|t| t.status != ToastTransitionStatus::Ending)
                        .map(|t| t.id.clone())
                })
            });
            if let Some(id) = newest {
                manager.close(Some(&id));
                if let Some(cb) = &dismiss_cancel {
                    cb(id);
                }
            }
        })
        .w_full()
        .child(each(
            shown,
            |t: &Shown| t.id.clone(),
            move |item, _| {
                toast_row(
                    look,
                    manager,
                    place,
                    item,
                    render_action,
                    on_dismiss.clone(),
                )
            },
        ));
    let viewport = overlay()
        .pointer_events(PointerEvents::BoxNone)
        .flex_col()
        .gap(px(look.gap))
        .style_with(move |s| {
            let safe = safe_area();
            let s = if phone {
                s.left(px(look.edge)).right(px(look.edge))
            } else {
                s.right(px(look.edge + inset_end())).w(px(look.width))
            };
            match place() {
                ToastPlace::TopEnd => s.top(px(safe.top.0 + look.edge)),
                ToastPlace::BottomEnd => s.bottom(px(safe.bottom.0 + look.edge)).flex_col_reverse(),
            }
        })
        .children(pinned)
        .child(stack);
    view().child(children).child(viewport).into_element()
}

fn toast_row(
    look: ToastLook,
    manager: ToastManager,
    place: impl Fn() -> ToastPlace + Copy + 'static,
    item: ReadSignal<Shown>,
    render_action: Option<Prop<Option<Renderer<SharedString>>>>,
    on_dismiss: Option<Rc<dyn Fn(SharedString)>>,
) -> AnyElement {
    let id = item.with_untracked(|t| t.id.clone());
    let test_id = item.with_untracked(|t| t.value.test_id.clone());
    let value = move || item.with(|t| t.value.clone());
    let (close_variant, close_size, close_class, close_icon, close_tone, close_label) = look.close;
    let (action_variant, action_size, action_class) = look.action;
    let close = {
        let id = id.clone();
        let on_dismiss = on_dismiss.clone();
        move || {
            manager.close(Some(&id));
            if let Some(cb) = &on_dismiss {
                cb(id.clone());
            }
        }
    };
    let mark = move || value().kind.and_then(look.marks);
    let directions = move || match place() {
        ToastPlace::BottomEnd => look.swipe.0,
        ToastPlace::TopEnd => look.swipe.1,
    };
    // Swiped away (it leaves where the swipe took it, not by the slide).
    let swiped = signal(false);
    let toast = nsh_base::toast()
        .transition_status(move || item.get().status)
        .accessibility_label(move || {
            let v = value();
            let parts: Vec<&str> = [v.title.as_deref(), v.description.as_deref()]
                .into_iter()
                .flatten()
                .collect();
            (!parts.is_empty()).then(|| SharedString::from(parts.join(". ")))
        })
        .swipe_direction(move || {
            directions()
                .iter()
                .copied()
                .find(|d| matches!(d, SwipeDirection::Left | SwipeDirection::Right))
        })
        .swiping_class(Some(SharedString::from("transition-none")))
        .on_dismiss_request({
            let close = close.clone();
            move || {
                swiped.set(true);
                close()
            }
        })
        .when(test_id.is_some(), |t| {
            t.test_id(test_id.as_deref().unwrap_or_default())
        })
        .app_class(Some(SharedString::from(look.surface)))
        .child(when(
            move || mark().is_some(),
            move || {
                let (name, tone, spins) = mark().expect("shown with a mark");
                view().app_class(Some(SharedString::from(look.mark))).child(
                    glyph_stroked(move || name, tone, "2")
                        .size_4()
                        .style_when(move || spins, |s| s.animate_spin()),
                )
            },
        ))
        .child(
            view()
                .app_class(Some(SharedString::from(look.texts)))
                .child(when(
                    move || value().title.is_some(),
                    move || {
                        text(move || value().title.clone().unwrap_or_default())
                            .app_class(Some(SharedString::from(look.title)))
                    },
                ))
                .child(when(
                    move || value().description.is_some(),
                    move || {
                        text(move || value().description.clone().unwrap_or_default())
                            .app_class(Some(SharedString::from(look.description)))
                    },
                )),
        )
        .child(when(
            move || value().action.is_some(),
            move || {
                let action = value().action.clone().expect("shown with an action");
                let press = action.on_press.clone();
                button()
                    .variant(action_variant)
                    .size(action_size)
                    .app_class(Some(SharedString::from(action_class)))
                    .on_press(move || press())
                    .child(text(action.label.clone()))
            },
        ))
        .child(when(
            move || value().has_action && render_action.is_some_and(|r| r.with(Option::is_some)),
            {
                let id = id.clone();
                move || {
                    dynamic({
                        let id = id.clone();
                        move || {
                            render_action.and_then(|r| r.get()).map(|r| {
                                r.render(format!("action:{id}"), id.clone()).into_element()
                            })
                        }
                    })
                }
            },
        ))
        .child(
            button()
                .variant(close_variant)
                .size(close_size)
                .accessibility_label(move || {
                    Some(
                        value()
                            .close_label
                            .clone()
                            .unwrap_or_else(|| SharedString::from(close_label)),
                    )
                })
                .app_class(Some(SharedString::from(close_class)))
                .on_press(close.clone())
                .child(glyph_stroked(move || close_icon, Some(close_tone), "2").size_4()),
        )
        .into_element();
    slide(item, directions, swiped, close, toast)
}

/// agentui's toast motion (base-ui's): it comes in from 150% of its height
/// beyond the stack's edge and goes back there as it ends (unless swiped
/// away), over `--motion-slide` on `--ease-enter`, at once where motion is
/// reduced; and a swipe along the stack (base-ui's `"down"` at the bottom,
/// `"up"` at the top), the sideways one being nsh-base's toast's own. The
/// swipe follows the pointer toward its direction past 10 points, and a
/// release past 50 points (or a flick) closes it, as nsh-base's toast's.
fn slide(
    item: ReadSignal<Shown>,
    directions: impl Fn() -> &'static [SwipeDirection] + Copy + 'static,
    swiped: Signal<bool>,
    close: impl Fn() + Clone + 'static,
    toast: AnyElement,
) -> AnyElement {
    const SLOP: f32 = 10.0;
    const THRESHOLD: f32 = 50.0;
    const FLICK: f32 = 500.0;
    const SETTLE_MS: f32 = 200.0;
    // +1 down (a stack at the bottom), -1 up; 0: no swipe along the stack.
    let along = move || {
        directions().iter().find_map(|d| match d {
            SwipeDirection::Down => Some(1.0_f32),
            SwipeDirection::Up => Some(-1.0),
            _ => None,
        })
    };
    // Its edge: away from the stack's anchor (down at the bottom).
    let away = move || match directions().first() {
        Some(SwipeDirection::Up) => -1.0_f32,
        _ => 1.0,
    };
    let entered = signal(reduce_motion());
    if !entered.get_untracked() {
        request_animation_frame(move |_| entered.set(true));
        set_timeout(Duration::from_millis(50), move || {
            if !entered.get_untracked() {
                entered.set(true);
            }
        });
    }
    let ending = move || item.with(|t| t.status == ToastTransitionStatus::Ending);
    let y = animated_value(0.0);
    let height = stored(0.0_f32);
    let down = stored(None::<Point<Points>>);
    let moved = move |e: &ResponderEvent| {
        let from = down.with(|d| d.unwrap_or(e.gesture.origin));
        (e.page.y - from.y).0
    };
    let back = move || {
        y.timing(0.0, SETTLE_MS, Easing::EaseOut);
    };
    let swipe = view()
        .bind_translate_y(&y)
        .on_layout(move |f: &Bounds<Points>| {
            height.replace(f.size.height.0);
        })
        .on_touch(move |e: &TouchEvent| {
            if e.phase == TouchPhase::Start {
                down.replace(e.points.first().map(|p| p.page));
            }
        })
        .claim_touches(TouchClaim::on_move().ask(move |request: &ClaimRequest| {
            let Some(sign) = along() else { return };
            if untracked(ending) {
                return;
            }
            let d = request.event.gesture.delta;
            if d.y.0 * sign >= SLOP && d.y.0.abs() > d.x.0.abs() {
                request.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_move(move |e: &ResponderEvent| {
            let sign = along().unwrap_or(0.0);
            y.set((moved(e) * sign).max(0.0) * sign);
        })
        .on_responder_release(move |e: &ResponderEvent| {
            let sign = along().unwrap_or(0.0);
            let distance = moved(e) * sign;
            if distance >= THRESHOLD || e.gesture.vy * sign >= FLICK {
                swiped.set(true);
                y.timing(
                    sign * (height.get().max(distance) + 16.0),
                    SETTLE_MS,
                    Easing::EaseOut,
                );
                close();
            } else {
                back();
            }
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            back();
        })
        .child(toast);
    view()
        .translate_y(move || {
            let off = !entered.get() || (ending() && !swiped.get());
            relative(if off { 1.5 * away() } else { 0.0 })
        })
        .transition_transform()
        .duration(move || {
            if reduce_motion() {
                0.0
            } else {
                crate::theme::motion::SLIDE
            }
        })
        .ease_bezier(
            crate::theme::ease::ENTER[0],
            crate::theme::ease::ENTER[1],
            crate::theme::ease::ENTER[2],
            crate::theme::ease::ENTER[3],
        )
        .child(swipe)
        .into_element()
}

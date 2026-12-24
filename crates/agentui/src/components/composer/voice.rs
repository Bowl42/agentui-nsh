//! ComposerVoice: agentui's voice input, the mic of the composer's toolbar
//!. nsh plays audio but does
//! not capture it or make out words, so, as in agentui, recording and
//! recognition are the app's: the mic asks for a take (`Start`), the app
//! records and answers (`started`, or `start_failed` with why), and Done
//! asks for its words (`Finish`), which the app answers with `finished` (or
//! `finish_failed`, the take kept for Retry). The app tells how it goes
//! (`transcript`, `interim`, `level`, `duration`); the words go in the
//! text where the caret was as it started, over what was selected, a space
//! between them and the text beside them where the script has one.
//!
//! Tapped, it records until Done; held (a press on the mic), until let
//! go, slid 80 points away to cancel. With `hold_to_talk`, a long press on
//! the composer on a touch screen talks: a take over the window, its words
//! sent when let go, or slid to Cancel or Edit. Escape cancels.
// tsx2rs-override: src/components/composer.tsx#ComposerVoice
// source-sha256: b250667b379a5fc1844ea1d966ca9521d3987e4611a9053751e6a6ba53256277
// source-rev: 00d0a93

use std::cell::Cell;

use nsh_core::{
    Haptic, HapticImpact, PointerType, TouchEvent, TouchPhase,
    element::{ClaimRequest, ResponderEvent, TouchClaim},
    keymap::{OverFocused, When},
};

use nsh_core::platform::Lifecycle;

use super::*;
use crate::scroll::scroll;
use crate::ui::{
    dropdown_menu::{dropdown_menu, dropdown_menu_radio_group, dropdown_menu_radio_item},
    spinner::spinner,
};

/// Where a take is (agentui's `VoiceSession` and the TSX library's
/// `voiceState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Phase {
    /// No take.
    #[default]
    Idle,
    /// Asked to start: the app opens its microphone.
    Starting,
    /// Recording.
    Recording,
    /// Its words being made out.
    Finishing,
    /// Its words could not be made out: kept, for Retry.
    Failed,
}

/// What letting go of a talk take does: the target under the finger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum HoldTarget {
    /// Sends its words.
    #[default]
    Send,
    /// Drops it.
    Cancel,
    /// Puts its words in the text.
    Edit,
}

/// Why a take would not start (agentui reads the browser's `getUserMedia`
/// error names).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerVoiceError {
    /// Microphone access is off.
    Denied,
    /// No microphone.
    Missing,
    /// Anything else.
    #[default]
    Unavailable,
}

/// What a finished take does with its words (agentui's `submitOnFinish`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerVoiceSubmit {
    /// They go in the text, to edit before sending (default).
    #[default]
    Never,
    /// Sent at once when the mic was held; tapped, in the text.
    Hold,
    /// Sent at once for every finished take (agentui's `submitOnFinish: true`).
    Always,
}

/// An input the mic can record from, as the app lists them (agentui's
/// `ComposerVoiceInput`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerVoiceInput {
    /// Its id; not empty.
    pub id: SharedString,
    /// Its name (empty: "Microphone n").
    pub label: SharedString,
}

/// agentui's `ComposerVoiceLabels`: the mic's words.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerVoiceLabels {
    /// The mic (`"Voice input"`).
    #[prop(default = ComposerVoiceLabels::default().record)]
    pub record: SharedString,
    /// Before the time, of the meter (`"Recording"`).
    #[prop(default = ComposerVoiceLabels::default().recording)]
    pub recording: SharedString,
    /// Drops the take (`"Cancel"`).
    #[prop(default = ComposerVoiceLabels::default().cancel)]
    pub cancel: SharedString,
    /// Makes out its words (`"Done"`).
    #[prop(default = ComposerVoiceLabels::default().finish)]
    pub finish: SharedString,
    /// Recording, no words yet (`"Listening…"`).
    #[prop(default = ComposerVoiceLabels::default().listening)]
    pub listening: SharedString,
    /// The words could not be made out (`"Couldn't make out the words"`).
    #[prop(default = ComposerVoiceLabels::default().failed)]
    pub failed: SharedString,
    /// Tries again (`"Retry"`).
    #[prop(default = ComposerVoiceLabels::default().retry)]
    pub retry: SharedString,
    /// The mic held (`"Slide to cancel"`).
    #[prop(default = ComposerVoiceLabels::default().slide)]
    pub slide: SharedString,
    /// Held and slid back (`"Release to cancel"`).
    #[prop(default = ComposerVoiceLabels::default().release)]
    pub release: SharedString,
    /// The last seconds of `max_duration` (`"8s left"`).
    #[prop(default = ComposerVoiceLabels::default().left)]
    pub left: crate::func::Func<dyn Fn(f64) -> SharedString>,
    /// It would not start: access off.
    #[prop(default = ComposerVoiceLabels::default().denied)]
    pub denied: SharedString,
    /// None found (`"No microphone found"`).
    #[prop(default = ComposerVoiceLabels::default().no_microphone)]
    pub no_microphone: SharedString,
    /// Else (`"Couldn't start the microphone"`).
    #[prop(default = ComposerVoiceLabels::default().unavailable)]
    pub unavailable: SharedString,
    /// Closes why it would not start (`"Dismiss"`).
    #[prop(default = ComposerVoiceLabels::default().dismiss)]
    pub dismiss: SharedString,
    /// The button beside the mic that chooses the input (`"Choose
    /// microphone"`).
    #[prop(default = ComposerVoiceLabels::default().input)]
    pub input: SharedString,
    /// The system's input, first of them (`"System default"`).
    #[prop(default = ComposerVoiceLabels::default().system_default)]
    pub system_default: SharedString,
    /// An input with no name, by its place (`"Microphone 2"`).
    #[prop(default = ComposerVoiceLabels::default().unnamed_input)]
    pub unnamed_input: crate::func::Func<dyn Fn(f64) -> SharedString>,
    /// With `ready`: a press records at once (`"Microphone ready"`).
    #[prop(default = ComposerVoiceLabels::default().ready)]
    pub ready: SharedString,
    /// Asked to start, not started yet (`"Starting the microphone"`).
    #[prop(default = ComposerVoiceLabels::default().starting)]
    pub starting: SharedString,
    /// The same, in the toolbar's status (port-only: `"Starting…"`).
    #[prop(default = ComposerVoiceLabels::default().starting_status)]
    pub starting_status: SharedString,
    /// A talk take held (`"Release to send"`).
    #[prop(default = ComposerVoiceLabels::default().release_to_send)]
    pub release_to_send: SharedString,
    /// The target that drops a talk take (`"Cancel"`).
    #[prop(default = ComposerVoiceLabels::default().cancel_held)]
    pub cancel_held: SharedString,
    /// The target that puts the words in the text (`"Edit"`).
    #[prop(default = ComposerVoiceLabels::default().edit)]
    pub edit: SharedString,
    /// On it (`"Release to edit"`).
    #[prop(default = ComposerVoiceLabels::default().release_to_edit)]
    pub release_to_edit: SharedString,
    /// Tooltip and accessible description for `shortcut` (defaults to `"Hold {key} to talk"`).
    #[prop(skip_none)]
    pub shortcut: Option<SharedString>,
    /// Hint shown while a take is held by keyboard (`"Esc to cancel"`).
    #[prop(default = ComposerVoiceLabels::default().escape)]
    pub escape: SharedString,
}

impl Default for ComposerVoiceLabels {
    fn default() -> Self {
        Self {
            record: "Voice input".into(),
            recording: "Recording".into(),
            cancel: "Cancel".into(),
            finish: "Done".into(),
            listening: "Listening…".into(),
            failed: "Couldn't make out the words".into(),
            retry: "Retry".into(),
            slide: "Slide to cancel".into(),
            release: "Release to cancel".into(),
            left: crate::func::Func(Rc::new(|s: f64| format!("{s}s left").into())),
            denied: "Microphone access is off: allow it in the site's settings".into(),
            no_microphone: "No microphone found".into(),
            unavailable: "Couldn't start the microphone".into(),
            dismiss: "Dismiss".into(),
            input: "Choose microphone".into(),
            system_default: "System default".into(),
            unnamed_input: crate::func::Func(Rc::new(|n: f64| format!("Microphone {n}").into())),
            ready: "Microphone ready".into(),
            starting: "Starting the microphone".into(),
            starting_status: "Starting…".into(),
            release_to_send: "Release to send".into(),
            cancel_held: "Cancel".into(),
            edit: "Edit".into(),
            release_to_edit: "Release to edit".into(),
            shortcut: None,
            escape: "Esc to cancel".into(),
        }
    }
}

/// The props of [`ComposerVoice`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerVoiceProps {
    /// The words made out so far.
    pub transcript: Prop<Option<SharedString>>,
    /// The words after them, still changing, in grey.
    pub interim: Prop<Option<SharedString>>,
    /// The words are shown in the text's place as they come (a live
    /// transcript).
    #[prop(default)]
    pub live: Prop<bool>,
    /// The app keeps the microphone open: a press records at once.
    #[prop(default)]
    pub ready: Prop<bool>,
    /// The inputs it can record from besides the system's: a button
    /// beside the mic chooses among them.
    pub inputs: Prop<Option<Vec<ComposerVoiceInput>>>,
    /// The input it records from; empty, or one not among `inputs`, the
    /// system's.
    #[prop(default)]
    pub input: Prop<SharedString>,
    /// The input's level now, from 0 to 1 (its wave).
    #[prop(default)]
    pub level: Prop<f64>,
    /// Rolling history of input levels from 0 to 1 (agentui's `levels`).
    pub levels: Prop<Option<Vec<f64>>>,
    /// Physical `KeyboardEvent.code` that starts/holds a take (e.g. `"AltRight"`).
    pub shortcut: Prop<Option<SharedString>>,
    /// How long it has recorded, in seconds, as the app's recorder says;
    /// unset, timed from its start.
    pub duration: Prop<Option<f64>>,
    /// The longest it records, in seconds: its last 10 count down, and it
    /// finishes at the end.
    pub max_duration: Prop<Option<f64>>,
    /// What a finished take does with its words.
    #[prop(default)]
    pub submit_on_finish: Prop<ComposerVoiceSubmit>,
    /// A long press on the composer on a touch screen talks.
    #[prop(default)]
    pub hold_to_talk: Prop<bool>,
    /// How long that press is, in milliseconds (default 600).
    #[prop(default = 600.0)]
    pub hold_to_talk_delay: Prop<f64>,
    /// The on-screen keyboard is up (unset: nsh's keyboard height says);
    /// while it is, the text's touches are the text's.
    pub keyboard_up: Prop<Option<bool>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ComposerVoiceLabels>,
}

/// The events of a [`ComposerVoice`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerVoiceEvent {
    /// Start recording take `take`; answer `started` or `start_failed`.
    #[args(take)]
    Start(u32),
    /// Make out take `take`'s words; answer `finished` or `finish_failed`.
    #[args(take)]
    Finish(u32),
    /// The take was dropped: stop recording.
    Cancel,
    /// Another input was chosen: its id, empty for the system's.
    #[args(id)]
    InputChange(SharedString),
    /// The inputs are about to show: the app may list them again.
    InputsOpen,
}

/// The app's answers to a [`ComposerVoice`]'s events.
pub struct ComposerVoiceMethods {
    composer: ComposerCx,
}

#[methods]
impl ComposerVoiceMethods {
    /// Take `take` records.
    pub fn started(&self, take: u32) {
        self.composer.voice.started(self.composer, take);
    }

    /// Take `take` would not start, for `error`.
    pub fn start_failed(&self, take: u32, error: ComposerVoiceError) {
        self.composer.voice.start_failed(self.composer, take, error);
    }

    /// Take `take`'s words (none: the `transcript`).
    pub fn finished(&self, take: u32, words: Option<String>) {
        self.composer.voice.finished(self.composer, take, words);
    }

    /// Take `take`'s words could not be made out.
    pub fn finish_failed(&self, take: u32) {
        self.composer.voice.finish_failed(self.composer, take);
    }
}

/// Where a talk target is in the window: its corner and size.
type Place = (Point<Points>, Size<Points>);

/// The mic's event channel.
type Emit = Rc<dyn Fn(ComposerVoiceEvent)>;

/// An active keyboard shortcut press (`shortcut` or `Space` on the mic).
struct ShortcutPress {
    token: u64,
    ending: bool,
    started: bool,
    timer: Option<Spawned<()>>,
}

/// A take's state, shared by the composer's parts.
#[derive(Clone, Copy)]
pub(super) struct VoiceCx {
    pub(super) phase: Signal<Phase>,
    /// Why it would not start, or that its words failed.
    pub(super) error: Signal<Option<SharedString>>,
    /// A talk take (`hold_to_talk`) is held.
    pub(super) held: Signal<bool>,
    /// The mic is held by pointer.
    pub(super) mic_held: Signal<bool>,
    /// The take is held by keyboard (`shortcut` or `Space` on the mic).
    pub(super) key_held: Signal<bool>,
    /// …and slid back to cancel.
    pub(super) mic_cancel: Signal<bool>,
    /// Active physical shortcut press state.
    shortcut_press: Stored<Option<ShortcutPress>>,
    shortcut_seq: Stored<u64>,
    /// A talk take waits for the last one's words.
    queued: Signal<bool>,
    pub(super) target: Signal<HoldTarget>,
    /// Seconds since it started recording.
    ticks: Signal<f64>,
    /// The mounted ComposerVoice's props.
    pub(super) props: Signal<Option<ComposerVoiceProps>>,
    take: Stored<u32>,
    /// The selection as it started, where the words go.
    range: Stored<(usize, usize)>,
    /// The text before and after that selection, for the live words.
    pub(super) around: Signal<(String, String)>,
    /// A talk take began in the text with its keyboard up: the focus goes
    /// back to it after.
    restore_focus: Stored<bool>,
    /// The take was held, and is sent.
    pending: Stored<(bool, bool)>,
    /// Done, or Retry: the focus goes there as it records.
    pub(super) action: ElementRef,
    /// The talk targets' places in the window: Cancel, Edit.
    pub(super) targets: Stored<[Option<Place>; 2]>,
    /// The composer's top and middle in the window, for the talk take.
    pub(super) top: Signal<f32>,
    pub(super) center: Signal<Option<f32>>,
    emit: Stored<Option<Emit>>,
}

impl VoiceCx {
    pub(super) fn new() -> Self {
        Self {
            phase: signal(Phase::Idle),
            error: signal(None),
            held: signal(false),
            mic_held: signal(false),
            key_held: signal(false),
            mic_cancel: signal(false),
            shortcut_press: stored(None),
            shortcut_seq: stored(0),
            queued: signal(false),
            target: signal(HoldTarget::Send),
            ticks: signal(0.0),
            props: signal(None),
            take: stored(0),
            range: stored((1, 1)),
            around: signal((String::new(), String::new())),
            restore_focus: stored(false),
            pending: stored((false, false)),
            action: element_ref(),
            targets: stored([None, None]),
            top: signal(0.0),
            center: signal(None),
            emit: stored(None),
        }
    }

    /// Reads the mounted mic's props.
    pub(super) fn read<R>(self, f: impl Fn(&ComposerVoiceProps) -> R) -> Option<R> {
        self.props.with(|p| p.as_ref().map(&f))
    }

    pub(super) fn labels(self) -> ComposerVoiceLabels {
        self.read(|p| p.labels.get()).unwrap_or_default()
    }

    /// A take is on.
    pub(super) fn active(self) -> bool {
        self.phase.get() != Phase::Idle
    }

    /// The words shown in the text's place as they come.
    pub(super) fn live_preview(self) -> bool {
        self.read(|p| p.live.get()).unwrap_or(false)
            && !self.held.get()
            && matches!(self.phase.get(), Phase::Recording | Phase::Finishing)
    }

    /// The settled and the interim words.
    pub(super) fn words(self) -> (String, String) {
        self.read(|p| {
            (
                p.transcript
                    .get()
                    .map(|t| t.to_string())
                    .unwrap_or_default(),
                p.interim.get().map(|t| t.to_string()).unwrap_or_default(),
            )
        })
        .unwrap_or_default()
    }

    /// Both, a space between.
    pub(super) fn all_words(self) -> String {
        let (a, b) = self.words();
        [a, b]
            .into_iter()
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub(super) fn level(self) -> f64 {
        self.read(|p| p.level.get()).unwrap_or(0.0)
    }

    pub(super) fn levels(self) -> Option<Vec<f64>> {
        self.read(|p| p.levels.get()).flatten()
    }

    pub(super) fn shortcut_code(self) -> Option<SharedString> {
        self.read(|p| p.shortcut.get())
            .flatten()
            .filter(|s| !s.is_empty())
    }

    pub(super) fn shortcut_hint(self) -> Option<SharedString> {
        let code = self.shortcut_code()?;
        Some(
            self.labels()
                .shortcut
                .unwrap_or_else(|| format!("Hold {} to talk", key_name(&code)).into()),
        )
    }

    pub(super) fn submit_mode(self) -> ComposerVoiceSubmit {
        self.read(|p| p.submit_on_finish.get()).unwrap_or_default()
    }

    fn clear_shortcut_press(self) {
        if let Some(mut press) = self.shortcut_press.replace(None)
            && let Some(t) = press.timer.take()
        {
            t.cancel();
        }
    }

    pub(super) fn seconds(self) -> f64 {
        self.read(|p| p.duration.get())
            .flatten()
            .unwrap_or_else(|| self.ticks.get())
    }

    /// Seconds left of `max_duration`.
    pub(super) fn remaining(self) -> Option<f64> {
        let max = self.read(|p| p.max_duration.get()).flatten()?;
        Some((max - self.seconds()).ceil().max(0.0))
    }

    /// The countdown's words, in its last ten seconds.
    pub(super) fn countdown(self) -> Option<SharedString> {
        self.remaining()
            .filter(|r| *r <= 10.0)
            .map(|r| (self.labels().left)(r))
    }

    fn emit(self, e: ComposerVoiceEvent) {
        if let Some(f) = self.emit.try_with(|f| f.clone()).flatten() {
            f(e);
        }
    }

    /// Moves the focus to Done (or Retry) once it shows.
    fn focus_action(self) {
        request_animation_frame(move |_| {
            if !self.held.get_untracked()
                && !self.mic_held.get_untracked()
                && !self.key_held.get_untracked()
                && matches!(self.phase.get_untracked(), Phase::Recording | Phase::Failed)
            {
                self.action.focus();
            }
        });
    }

    /// Asks the app to record (agentui's `start`).
    pub(super) fn start(self, c: ComposerCx) {
        if self.props.with_untracked(Option::is_none)
            || untracked(|| c.disabled.get())
            || self.phase.get_untracked() != Phase::Idle
        {
            return;
        }
        let take = self.take.with(|t| *t + 1);
        self.take.replace(take);
        // Where the words go: the selection now, and the text around it.
        if let Some(s) = c.session.with(|s| s.clone()) {
            let state = s.state();
            let sel = state.selection();
            let doc = state.doc();
            let size = doc.content().size();
            self.range.replace((sel.from(), sel.to()));
            self.around.set((
                composer_text(&read_doc(&doc.cut(0, sel.from()))),
                composer_text(&read_doc(&doc.cut(sel.to(), size))),
            ));
        }
        self.error.set(None);
        self.phase.set(Phase::Starting);
        self.emit(ComposerVoiceEvent::Start(take));
    }

    fn started(self, c: ComposerCx, take: u32) {
        if take != self.take.with(|t| *t) || self.phase.get_untracked() != Phase::Starting {
            return;
        }
        let _ = c;
        self.ticks.set(0.0);
        self.phase.set(Phase::Recording);
        self.focus_action();
    }

    fn start_failed(self, c: ComposerCx, take: u32, error: ComposerVoiceError) {
        if take != self.take.with(|t| *t) || self.phase.get_untracked() != Phase::Starting {
            return;
        }
        let labels = untracked(|| self.labels());
        self.clear_shortcut_press();
        self.phase.set(Phase::Idle);
        self.held.set(false);
        self.mic_held.set(false);
        self.key_held.set(false);
        self.error.set(Some(match error {
            ComposerVoiceError::Denied => labels.denied,
            ComposerVoiceError::Missing => labels.no_microphone,
            ComposerVoiceError::Unavailable => labels.unavailable,
        }));
        c.focus();
    }

    /// Asks the app for the words (agentui's `finish`); `send` a held
    /// take's.
    pub(super) fn finish(self, send: bool) {
        if !matches!(self.phase.get_untracked(), Phase::Recording | Phase::Failed) {
            return;
        }
        let was_held = self.held.get_untracked();
        self.pending.replace((was_held, send));
        self.held.set(false);
        self.phase.set(Phase::Finishing);
        self.emit(ComposerVoiceEvent::Finish(self.take.with(|t| *t)));
    }

    fn finished(self, c: ComposerCx, take: u32, words: Option<String>) {
        if take != self.take.with(|t| *t) || self.phase.get_untracked() != Phase::Finishing {
            return;
        }
        let words = words
            .filter(|w| !w.is_empty())
            .unwrap_or_else(|| untracked(|| self.words().0));
        let (was_held, send) = self.pending.with(|p| *p);
        self.phase.set(Phase::Idle);
        self.error.set(None);
        let resume = self.queued.get_untracked();
        self.queued.set(false);
        self.held.set(resume);
        if send && !words.is_empty() {
            let f = c.talk.with(|f| f.clone());
            f(vec![ComposerPart::text(words)]);
        } else if !words.is_empty() {
            self.insert(c, &words);
        }
        if !resume && (!was_held || !send || self.restore_focus.with(|r| *r)) {
            c.focus();
        }
        if resume {
            self.start(c);
        }
    }

    fn finish_failed(self, c: ComposerCx, take: u32) {
        if take != self.take.with(|t| *t) || self.phase.get_untracked() != Phase::Finishing {
            return;
        }
        let _ = c;
        self.held.set(false);
        self.phase.set(Phase::Failed);
        self.error.set(Some(untracked(|| self.labels().failed)));
        self.focus_action();
    }

    /// Drops the take (agentui's `cancel`).
    pub(super) fn cancel(self, c: ComposerCx) {
        if self.queued.get_untracked() {
            self.queued.set(false);
            self.held.set(false);
            return;
        }
        self.clear_shortcut_press();
        self.mic_held.set(false);
        self.key_held.set(false);
        self.mic_cancel.set(false);
        if self.phase.get_untracked() == Phase::Idle && !self.held.get_untracked() {
            return;
        }
        let focus = !self.held.get_untracked() || self.restore_focus.with(|r| *r);
        self.held.set(false);
        // A late answer is for a take no longer on.
        self.take.replace(self.take.with(|t| *t + 1));
        self.emit(ComposerVoiceEvent::Cancel);
        self.phase.set(Phase::Idle);
        self.error.set(None);
        if focus {
            c.focus();
        }
    }

    /// Puts `words` where the selection was, spaced from the text beside
    /// them where the script has spaces, the caret after them.
    fn insert(self, c: ComposerCx, words: &str) {
        let Some(s) = c.session.with(|s| s.clone()) else {
            return;
        };
        let state = s.state();
        let doc = state.doc();
        let size = doc.content().size();
        let (from, to) = self.range.with(|r| *r);
        let (from, to) = (from.clamp(1, size.max(1)), to.clamp(1, size.max(1)));
        let before_parts = read_doc(&doc.cut(0, from));
        let after_parts = read_doc(&doc.cut(to, size));
        let lead = spaced(edge_char(&before_parts, true), words.chars().next());
        let trail = spaced(words.chars().last(), edge_char(&after_parts, false));
        let placed = format!("{lead}{words}");
        let mut tr = state.tr();
        tr.insert_text(&format!("{placed}{trail}"), Some(from), Some(to));
        let caret = from + placed.encode_utf16().count();
        let new_doc = tr.doc().clone();
        tr.set_selection(nsh_base::rich_editor::state::TextSelection::create(
            &new_doc, caret, None,
        ));
        let _ = s.dispatch(tr);
    }

    /// Whether a talk take may start now.
    fn hold_enabled(self, c: ComposerCx) -> bool {
        self.read(|p| p.hold_to_talk.get()).unwrap_or(false)
            && idiom() != Idiom::Desktop
            && !c.disabled.get_untracked()
            && c.status.get_untracked() == ComposerStatus::Ready
            && matches!(self.phase.get_untracked(), Phase::Idle | Phase::Finishing)
    }

    /// The on-screen keyboard is up.
    pub(super) fn keyboard_up(self) -> bool {
        self.read(|p| p.keyboard_up.get())
            .flatten()
            .unwrap_or_else(|| keyboard_height().0 > 0.0)
    }
}

/// Boundary character of `parts` for dictation spacing: chips act like
/// `\u{FFFC}` (agentui's `dictation.ts`).
fn edge_char(parts: &[ComposerPart], at_end: bool) -> Option<char> {
    let part = if at_end {
        parts.last()?
    } else {
        parts.first()?
    };
    if let Some(t) = &part.text {
        if at_end {
            t.chars().last()
        } else {
            t.chars().next()
        }
    } else {
        Some('\u{FFFC}')
    }
}

/// Scripts written without spaces between words (agentui's `dictation.ts`).
fn is_unspaced_script(c: char) -> bool {
    matches!(
        c as u32,
        0x4E00..=0x9FFF
            | 0x3400..=0x4DBF
            | 0xF900..=0xFAFF
            | 0x20000..=0x323AF
            | 0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0x31F0..=0x31FF
            | 0xFF65..=0xFF9F
            | 0x3100..=0x312F
            | 0x31A0..=0x31BF
            | 0x0E00..=0x0E7F
            | 0x0E80..=0x0EFF
            | 0x1780..=0x17FF
            | 0x19E0..=0x19FF
            | 0x1000..=0x109F
            | 0xAA60..=0xAA7F
            | 0x0F00..=0x0FFF
            | 0x3000..=0x303F
            | 0xFF00..=0xFFEF
    )
}

fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE20..=0xFE2F
    )
}

fn is_word_char(c: char) -> bool {
    (c.is_alphanumeric() || is_combining_mark(c) || c == '\u{FFFC}') && !is_unspaced_script(c)
}

fn is_closing_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ','
            | '!'
            | '?'
            | ';'
            | ':'
            | ')'
            | ']'
            | '}'
            | '%'
            | '\u{201D}'
            | '\u{2019}'
            | '\u{2026}'
    )
}

fn is_opening_punct(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '\u{201C}' | '\u{2018}')
}

/// A space between `a` and `b` where the script and punctuation call for one
/// (agentui's `src/lib/dictation.ts#dictationSpaces`).
fn spaced(a: Option<char>, b: Option<char>) -> &'static str {
    let (Some(left), Some(right)) = (a, b) else {
        return "";
    };
    if left.is_whitespace() || right.is_whitespace() {
        return "";
    }
    if (is_word_char(left) || is_closing_punct(left))
        && (is_word_char(right) || is_opening_punct(right))
    {
        " "
    } else {
        ""
    }
}

/// Leading and trailing spaces needed around dictated `words` placed between
/// `before` and `after` (agentui's `dictationSpaces`).
pub fn composer_dictation_spaces(
    before: &str,
    words: &str,
    after: &str,
) -> (&'static str, &'static str) {
    if words.is_empty() {
        return ("", "");
    }
    (
        spaced(before.chars().last(), words.chars().next()),
        spaced(words.chars().last(), after.chars().next()),
    )
}

/// Readable name of a physical `KeyboardEvent.code` (agentui's `keyName`):
/// `"AltRight"` -> `"Right Alt"`, `"ControlLeft"` -> `"Left Ctrl"`, `"KeyK"` -> `"K"`.
fn key_name(code: &str) -> String {
    for (prefix, label) in [
        ("Alt", "Alt"),
        ("Control", "Ctrl"),
        ("Meta", "Meta"),
        ("Shift", "Shift"),
    ] {
        if let Some(side) = code.strip_prefix(prefix)
            && matches!(side, "Left" | "Right")
        {
            return format!("{side} {label}");
        }
    }
    if let Some(ch) = code
        .strip_prefix("Key")
        .or_else(|| code.strip_prefix("Digit"))
        && ch.chars().count() == 1
    {
        return ch.to_owned();
    }
    code.to_owned()
}

fn with_other_modifiers(e: &nsh_core::KeyEvent, shortcut: &str) -> bool {
    (e.modifiers.ctrl && !shortcut.starts_with("Control"))
        || (e.modifiers.cmd && !shortcut.starts_with("Meta"))
        || (e.modifiers.shift && !shortcut.starts_with("Shift"))
        || (e.modifiers.alt && !shortcut.starts_with("Alt"))
}

const SHORTCUT_KEY_DELAY_MS: u64 = 150;

/// Handles physical `shortcut` key-down events while focus is inside the
/// composer (agentui's `shortcut` key handler).
pub(super) fn shortcut_key_down(c: ComposerCx) -> impl Fn(&nsh_core::KeyEvent) + 'static {
    let voice = c.voice;
    move |e: &nsh_core::KeyEvent| {
        let Some(shortcut) = untracked(|| voice.shortcut_code()) else {
            return;
        };
        if e.code.as_ref() != shortcut.as_ref() {
            if let Some(mut press) = voice.shortcut_press.replace(None) {
                if let Some(t) = press.timer.take() {
                    t.cancel();
                }
                if e.key.as_ref() != "Escape" && press.started {
                    voice.key_held.set(false);
                    voice.cancel(c);
                }
            }
            return;
        }
        if e.repeat || voice.shortcut_press.with(|p| p.is_some()) {
            return;
        }
        if untracked(|| c.disabled.get()) || with_other_modifiers(e, &shortcut) {
            return;
        }
        let ending = voice.phase.get_untracked() != Phase::Idle;
        let token = voice.shortcut_seq.with(|s| *s + 1);
        voice.shortcut_seq.replace(token);
        let timer = if ending {
            None
        } else {
            Some(set_timeout(
                std::time::Duration::from_millis(SHORTCUT_KEY_DELAY_MS),
                move || {
                    let is_same = voice
                        .shortcut_press
                        .with(|p| p.as_ref().is_some_and(|p| p.token == token));
                    if !is_same {
                        return;
                    }
                    voice.shortcut_press.with(|p| {
                        if let Some(p) = p.as_mut() {
                            p.started = true;
                            p.timer = None;
                        }
                    });
                    voice.key_held.set(true);
                    voice.start(c);
                },
            ))
        };
        voice.shortcut_press.replace(Some(ShortcutPress {
            token,
            ending,
            started: false,
            timer,
        }));
    }
}

/// Handles physical `shortcut` key-up events while focus is inside the composer.
pub(super) fn shortcut_key_up(c: ComposerCx) -> impl Fn(&nsh_core::KeyEvent) + 'static {
    let voice = c.voice;
    move |e: &nsh_core::KeyEvent| {
        let Some(shortcut) = untracked(|| voice.shortcut_code()) else {
            return;
        };
        if e.code.as_ref() != shortcut.as_ref() {
            return;
        }
        let Some(mut press) = voice.shortcut_press.replace(None) else {
            return;
        };
        if let Some(t) = press.timer.take() {
            t.cancel();
        }
        if press.ending {
            voice.key_held.set(false);
            voice.mic_held.set(false);
            voice.finish(untracked(|| voice.submit_mode()) == ComposerVoiceSubmit::Always);
            return;
        }
        if !press.started {
            voice.start(c);
            return;
        }
        voice.key_held.set(false);
        if voice.phase.get_untracked() == Phase::Starting {
            voice.focus_action();
        } else {
            voice.finish(matches!(
                untracked(|| voice.submit_mode()),
                ComposerVoiceSubmit::Hold | ComposerVoiceSubmit::Always
            ));
        }
    }
}

/// The time a take has run, `m:ss`.
fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The take's effects, made once by the composer: the clock, the limit,
/// Escape, and a talk take ended by the app going to the background.
pub(super) fn run(c: ComposerCx) {
    let voice = c.voice;
    effect(move || {
        if voice.phase.get() != Phase::Recording {
            return;
        }
        voice.ticks.set(0.0);
        let tick = set_interval(std::time::Duration::from_secs(1), move || {
            voice.ticks.set(voice.ticks.get_untracked() + 1.0)
        });
        cleanup(move || tick.cancel());
    });
    effect(move || {
        if voice.phase.get() == Phase::Recording && voice.remaining() == Some(0.0) {
            untracked(|| {
                voice.finish(voice.held.get() || voice.submit_mode() == ComposerVoiceSubmit::Always)
            });
        }
    });
    effect(move || {
        if voice.phase.get() == Phase::Idle {
            return;
        }
        on_key_with(
            "escape",
            KeyOptions {
                when: When::Always,
                over_focused: OverFocused::Always,
                ..Default::default()
            },
            move |_| voice.cancel(c),
        );
    });
    effect(move || {
        if lifecycle() != Lifecycle::Active && (voice.held.get() || voice.key_held.get()) {
            untracked(|| {
                voice.clear_shortcut_press();
                voice.key_held.set(false);
                if voice.phase.get() == Phase::Recording {
                    voice.finish(false);
                } else {
                    voice.cancel(c);
                }
            });
        }
    });
    // The composer's voice state may go first (the composer unmounted).
    cleanup(move || {
        if untracked(|| voice.phase.try_get()).is_some_and(|p| p != Phase::Idle) {
            voice.emit(ComposerVoiceEvent::Cancel);
        }
    });
}

/// A long press that talks (`hold_to_talk`; the TSX library's
/// `createComposerHold`): a finger held still for the delay starts a talk
/// take, let go sends it (or drops it, or puts its words in the text, by
/// the target under it); moved first, it is a scroll; short, a tap that
/// puts the caret in the text. A second finger or the system ending the
/// touch drops it.
pub(super) fn hold_to_talk<E: Interactive + 'static>(e: E, c: ComposerCx) -> E {
    let voice = c.voice;
    let touch = Rc::new(Cell::new(false));
    let down = stored(false);
    let moved = stored(false);
    let active = stored(false);
    let wait = stored(0u64);
    let drop_take = move || {
        wait.replace(wait.with(|w| *w + 1));
        down.replace(false);
        if active.with(|a| *a) {
            active.replace(false);
            // As the TSX library: after the release's own handling.
            set_timeout(std::time::Duration::ZERO, move || {
                if lifecycle() != Lifecycle::Active
                    && voice.phase.get_untracked() == Phase::Finishing
                {
                    return;
                }
                if lifecycle() != Lifecycle::Active
                    && voice.phase.get_untracked() == Phase::Recording
                {
                    voice.finish(false);
                } else {
                    voice.cancel(c);
                }
            });
        }
    };
    let begin = move || {
        voice
            .restore_focus
            .replace(c.editor_focused.get_untracked() && untracked(|| voice.keyboard_up()));
        voice.held.set(true);
        voice.target.set(HoldTarget::Send);
        let frame = c.frame;
        spawn(async move {
            if let Some(m) = frame.measure().await {
                voice.top.set(m.page.y.0);
                voice
                    .center
                    .set(Some(m.page.x.0 + m.frame.size.width.0 / 2.0));
            }
        });
        if voice.phase.get_untracked() == Phase::Finishing {
            voice.queued.set(true);
        } else {
            voice.start(c);
        }
    };
    let fingers = move |e: &ResponderEvent| {
        if e.gesture.active_touches > 1 {
            drop_take();
        }
    };
    let t = touch.clone();
    e.on_touch(move |e: &TouchEvent| {
        if e.phase == TouchPhase::Start {
            t.set(
                e.points
                    .iter()
                    .all(|p| p.pointer_type == PointerType::Touch),
            );
        }
    })
    .claim_touches(TouchClaim::on_start().ask(move |r: &ClaimRequest| {
        if touch.get() && r.event.gesture.active_touches <= 1 && voice.hold_enabled(c) {
            r.claim();
        }
    }))
    .on_responder_grant(move |_: &ResponderEvent| {
        down.replace(true);
        moved.replace(false);
        let n = wait.with(|w| *w + 1);
        wait.replace(n);
        let delay = untracked(|| voice.read(|p| p.hold_to_talk_delay.get()).unwrap_or(600.0));
        set_timeout(
            std::time::Duration::from_millis(delay.max(0.0) as u64),
            move || {
                if wait.with(|w| *w) != n
                    || !down.with(|d| *d)
                    || moved.with(|m| *m)
                    || !voice.hold_enabled(c)
                {
                    return;
                }
                active.replace(true);
                haptic(Haptic::Impact(HapticImpact::Light));
                begin();
            },
        );
    })
    .on_responder_start(fingers)
    .on_responder_move(move |e: &ResponderEvent| {
        fingers(e);
        if !down.with(|d| *d) {
            return;
        }
        let d = e.gesture.delta;
        if !active.with(|a| *a) && d.x.0.hypot(d.y.0) > 10.0 {
            moved.replace(true);
            wait.replace(wait.with(|w| *w + 1));
        }
        if active.with(|a| *a) {
            let inside = |i: usize| {
                voice.targets.with(|t| {
                    t[i].is_some_and(|(o, s)| {
                        let p = e.page;
                        p.x.0 >= o.x.0
                            && p.x.0 <= o.x.0 + s.width.0
                            && p.y.0 >= o.y.0
                            && p.y.0 <= o.y.0 + s.height.0
                    })
                })
            };
            let next = if inside(0) {
                HoldTarget::Cancel
            } else if voice.phase.get_untracked() == Phase::Recording && inside(1) {
                HoldTarget::Edit
            } else {
                HoldTarget::Send
            };
            if next != voice.target.get_untracked() {
                haptic(Haptic::Impact(HapticImpact::Light));
            }
            voice.target.set(next);
        }
    })
    .on_responder_terminate(move |_: &ResponderEvent| drop_take())
    .on_responder_release(move |_: &ResponderEvent| {
        wait.replace(wait.with(|w| *w + 1));
        if !down.with(|d| *d) {
            return;
        }
        down.replace(false);
        if active.with(|a| *a) {
            active.replace(false);
            if voice.queued.get_untracked()
                || voice.target.get_untracked() == HoldTarget::Cancel
                || voice.phase.get_untracked() == Phase::Starting
            {
                voice.cancel(c);
            } else {
                voice.finish(voice.target.get_untracked() == HoldTarget::Send);
            }
        } else if !moved.with(|m| *m) {
            c.focus();
        }
    })
}

/// agentui's `ComposerVoice`: the mic in the composer's toolbar (beside
/// send; on one line, in its place while there is nothing to send), with
/// the inputs' chooser beside it. While a take is on, its row takes the
/// toolbar's place: what it hears (or the time and the wave, the words in
/// the text's place), then Cancel and Done.
#[component(methods = ComposerVoiceMethods)]
pub fn ComposerVoice(props: ComposerVoiceProps, cx: Scope<ComposerVoiceEvent>) -> impl IntoElement {
    let c = composer_cx();
    let voice = c.voice;
    voice.props.set(Some(props.clone()));
    voice.emit.replace(Some(Rc::new(move |e| cx.emit(e))));
    c.voices.update(|n| *n += 1);
    cleanup(move || {
        c.voices.update(|n| *n = n.saturating_sub(1));
        voice.props.set(None);
        voice.emit.replace(None);
    });
    cx.methods(ComposerVoiceMethods { composer: c });
    let phone = idiom() == Idiom::Phone;
    let touch_screen = idiom() != Idiom::Desktop;
    let labels = move || voice.labels();
    let phase = move || voice.phase.get();
    let starting = move || phase() == Phase::Starting;
    let ready = move || props.ready.get();
    // The mic, held by pointer or Space: records until let go (agentui's slide
    // to cancel / Esc to cancel).
    let mic_started = Rc::new(Cell::new(0.0f64));
    let (ms1, ms2) = (mic_started.clone(), mic_started);
    let space_press = stored(None::<(u64, bool, Option<Spawned<()>>)>);
    let space_seq = stored(0u64);
    let make_mic = move |with_tooltip: bool| {
        let b = nsh_base::button()
            .test_id(&c.id("microphone"))
            .accessibility_label(move || Some(labels().record))
            .accessibility_description(move || {
                if starting() {
                    labels().starting
                } else if let Some(hint) = voice.shortcut_hint() {
                    hint
                } else if ready() {
                    labels().ready
                } else {
                    SharedString::default()
                }
            })
            .busy(starting)
            .hit_slop(EdgeInsets::all(px(6.0)))
            .disabled(move || {
                c.disabled.get()
                    || c.status.get() != ComposerStatus::Ready
                    || phase() != Phase::Idle
            })
            .size_8()
            .items_center()
            .justify_center()
            .rounded(px(crate::theme::number::radius_lg()))
            .style_when(move || touch_screen, |s| s.h(px(40.0)))
            .hover(|s| s.style_with(|s| s.bg(color::accent())))
            .focus_visible(|s| {
                s.ring(px(3.0))
                    .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
            })
            .on_press(move || voice.start(c))
            .child(
                view()
                    .test_id(&c.id("microphone:glyph"))
                    .relative()
                    .size_4()
                    .child(when(starting, spinner).otherwise(move || {
                        view()
                            .size_4()
                            .child(
                                glyph_stroked(|| IconName::Mic01, None, "2")
                                    .size(px(16.0))
                                    .style_with(move |s| {
                                        s.text_color(if ready() {
                                            color::foreground()
                                        } else {
                                            color::muted_foreground()
                                        })
                                    }),
                            )
                            .child(
                                view()
                                    .test_id(&c.id("microphone:ready"))
                                    .absolute()
                                    .right(px(-4.0))
                                    .top_0()
                                    .size_1()
                                    .rounded_full()
                                    .bg(color::foreground)
                                    .style_when(move || !ready(), |s| s.hidden()),
                            )
                    })),
            );
        if with_tooltip {
            b.tooltip(
                crate::ui::tooltip::tooltip()
                    .child(text(move || voice.shortcut_hint().unwrap_or_default())),
            )
            .into_element()
        } else {
            b.into_element()
        }
    };
    let mic = dynamic(move || make_mic(voice.shortcut_hint().is_some()));
    let mic = view()
        .on_key_down(move |e: &nsh_core::KeyEvent| {
            if (e.key.as_ref() != " " && e.code.as_ref() != "Space")
                || e.repeat
                || space_press.with(|p| p.is_some())
                || untracked(|| c.disabled.get())
                || voice.phase.get_untracked() != Phase::Idle
            {
                return;
            }
            let tok = space_seq.with(|s| *s + 1);
            space_seq.replace(tok);
            let timer = set_timeout(
                std::time::Duration::from_millis(SHORTCUT_KEY_DELAY_MS),
                move || {
                    if !space_press.with(|p| p.as_ref().is_some_and(|p| p.0 == tok)) {
                        return;
                    }
                    space_press.with(|p| {
                        if let Some(p) = p.as_mut() {
                            p.1 = true;
                            p.2 = None;
                        }
                    });
                    voice.key_held.set(true);
                    voice.start(c);
                },
            );
            space_press.replace(Some((tok, false, Some(timer))));
        })
        .on_key_up(move |e: &nsh_core::KeyEvent| {
            if e.key.as_ref() != " " && e.code.as_ref() != "Space" {
                return;
            }
            let Some((_, started, mut timer)) = space_press.replace(None) else {
                return;
            };
            if let Some(t) = timer.take() {
                t.cancel();
            }
            if !started {
                voice.start(c);
                return;
            }
            voice.key_held.set(false);
            if voice.phase.get_untracked() == Phase::Starting {
                voice.focus_action();
            } else {
                voice.finish(matches!(
                    untracked(|| props.submit_on_finish.get()),
                    ComposerVoiceSubmit::Hold | ComposerVoiceSubmit::Always
                ));
            }
        })
        .claim_touches(
            TouchClaim::on_start()
                .capture()
                .ask(move |r: &ClaimRequest| {
                    let _ = r.event;
                    if voice.props.with_untracked(Option::is_some)
                        && c.editing.get_untracked() == ComposerEditing::None
                        && !c.disabled.get_untracked()
                        && c.status.get_untracked() == ComposerStatus::Ready
                        && voice.phase.get_untracked() == Phase::Idle
                    {
                        r.claim();
                    }
                }),
        )
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| {
            ms1.set(e.timestamp);
            voice.mic_cancel.set(false);
            voice.mic_held.set(true);
            voice.start(c);
        })
        .on_responder_move(move |e: &ResponderEvent| {
            voice.mic_cancel.set(e.gesture.delta.x.0.abs() >= 80.0);
        })
        .on_responder_start(move |e: &ResponderEvent| {
            if e.gesture.active_touches > 1 {
                voice.cancel(c);
            }
        })
        .on_responder_terminate(move |_: &ResponderEvent| voice.cancel(c))
        .on_responder_release(move |e: &ResponderEvent| {
            if !voice.mic_held.get_untracked() {
                return;
            }
            voice.mic_held.set(false);
            if voice.mic_cancel.get_untracked() {
                voice.cancel(c);
                return;
            }
            if e.timestamp - ms2.get() < 300.0 || voice.phase.get_untracked() == Phase::Starting {
                voice.focus_action();
            } else {
                voice.finish(matches!(
                    untracked(|| props.submit_on_finish.get()),
                    ComposerVoiceSubmit::Hold | ComposerVoiceSubmit::Always
                ));
            }
        })
        .child(mic);
    let chooser = when(
        move || props.inputs.with(Option::is_some),
        move || {
            let trigger = element_ref();
            let checked = move || {
                let input = props.input.get();
                props
                    .inputs
                    .with(|i| {
                        i.as_ref()
                            .and_then(|i| i.iter().find(|x| x.id == input))
                            .map(|x| x.id.clone())
                    })
                    .unwrap_or_default()
            };
            dropdown_menu()
                .title(move || Some(labels().input))
                .on_open_change(move |open: &bool| {
                    if *open {
                        cx.emit(ComposerVoiceEvent::InputsOpen);
                    } else {
                        // Closed, the chooser has the focus again.
                        trigger.focus();
                    }
                })
                .trigger(
                    nsh_base::button()
                        .element_ref(&trigger)
                        .test_id(&c.id("inputs"))
                        .accessibility_label(move || Some(labels().input))
                        .disabled(move || c.disabled.get() || phase() != Phase::Idle)
                        .hit_slop(if touch_screen {
                            EdgeInsets {
                                top: px(2.0),
                                bottom: px(2.0),
                                right: px(10.0),
                                left: px(0.0),
                            }
                        } else {
                            EdgeInsets::default()
                        })
                        .w_6()
                        .h(px(if touch_screen { 40.0 } else { 32.0 }))
                        .items_center()
                        .justify_center()
                        .rounded(px(crate::theme::number::radius_lg()))
                        .hover(|s| s.style_with(|s| s.bg(color::accent())))
                        .focus_visible(|s| {
                            s.ring(px(3.0))
                                .style_with(|s| s.ring_color(color::ring().opacity(0.5)))
                        })
                        .child(
                            glyph_stroked(|| IconName::ArrowDown01, None, "2")
                                .size(px(14.0))
                                .text_color(color::muted_foreground),
                        ),
                )
                .child(
                    dropdown_menu_radio_group()
                        .value(move || Some(checked()))
                        .on_value_change(move |id: &SharedString| {
                            cx.emit(ComposerVoiceEvent::InputChange(id.clone()))
                        })
                        .child(
                            dropdown_menu_radio_item()
                                .value("")
                                .child(text(move || labels().system_default)),
                        )
                        .child(each(
                            move || {
                                props
                                    .inputs
                                    .get()
                                    .unwrap_or_default()
                                    .into_iter()
                                    .enumerate()
                                    .collect::<Vec<_>>()
                            },
                            |(_, i): &(usize, ComposerVoiceInput)| i.id.clone(),
                            move |row, _| {
                                let (place, input) = row.get_untracked();
                                let named = move || {
                                    let label = row.with(|r| r.1.label.trim().to_owned());
                                    if label.is_empty() {
                                        (labels().unnamed_input)(place as f64 + 1.0)
                                    } else {
                                        label.into()
                                    }
                                };
                                dropdown_menu_radio_item()
                                    .value(input.id.clone())
                                    .child(text(named))
                            },
                        )),
                )
        },
    );
    let hidden = move || !matches!(phase(), Phase::Idle | Phase::Starting);
    let group = view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .child(mic)
        .child(chooser);
    // While a take is on: what it hears, or the time and the wave (the
    // words in the text's place).
    let status = move || {
        when(
            move || voice.live_preview(),
            move || view().flex_1().min_w_0().child(meter(c, true)),
        )
        .otherwise(move || {
            text(move || {
                if starting() {
                    labels().starting_status
                } else {
                    let words = voice.all_words();
                    if words.is_empty() {
                        labels().listening
                    } else {
                        words.into()
                    }
                }
            })
            .flex_1()
            .min_w_0()
            .number_of_lines(1)
            .text_color(color::muted_foreground)
            .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        })
    };
    let held_active = move || voice.mic_held.get() || voice.key_held.get();
    let held_words = move || {
        text(move || {
            if voice.key_held.get() {
                labels().escape
            } else if voice.mic_cancel.get() {
                labels().release
            } else {
                labels().slide
            }
        })
        .me_3()
        .text_size(px(crate::theme::number::text_2sm()))
        .style_with(move |s| {
            s.text_color(if voice.mic_cancel.get() {
                color::foreground()
            } else {
                color::muted_foreground()
            })
        })
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
    };
    let cancel = move || {
        button()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .accessibility_label(move || Some(labels().cancel))
            .me_3()
            .disabled(move || phase() == Phase::Finishing)
            .on_press(move || voice.cancel(c))
            .child(text(move || labels().cancel))
    };
    let failed = move || phase() == Phase::Failed;
    let done = move || {
        button()
            .element_ref(&voice.action)
            .size(move || {
                if failed() {
                    ButtonSize::Sm
                } else {
                    ButtonSize::Icon
                }
            })
            .accessibility_label(move || {
                Some(if failed() {
                    labels().retry
                } else {
                    labels().finish
                })
            })
            .disabled(move || matches!(phase(), Phase::Starting | Phase::Finishing))
            .on_press(move || {
                voice.finish(
                    untracked(|| props.submit_on_finish.get()) == ComposerVoiceSubmit::Always,
                )
            })
            .style_with(move |s| {
                if failed() {
                    s
                } else {
                    let s = s.relative().rounded_full();
                    if phone { s.size(px(36.0)) } else { s }
                }
            })
            .child(dynamic(move || {
                if failed() {
                    text(move || labels().retry).into_element()
                } else if phase() == Phase::Finishing {
                    spinner().into_element()
                } else {
                    glyph_stroked(|| IconName::Tick02, None, "2")
                        .size(px(16.0))
                        .into_element()
                }
            }))
    };
    let on = move || voice.active();
    let hidden = move || {
        !on() && (c.editing.get() != ComposerEditing::None || (c.compact.get() && c.sendable.get()))
    };
    view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .style_with(move |s| {
            if on() {
                s.absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .ps_2()
                    .pe_2()
            } else {
                s
            }
        })
        .accessibility_elements_hidden(hidden)
        .style_when(hidden, |s| s.hidden())
        .child(when(on, move || {
            view()
                .flex_1()
                .min_w_0()
                .flex_row()
                .items_center()
                .child(status())
        }))
        .child(group)
        .child(when(on, move || {
            view()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .child(when(held_active, held_words))
                .child(when(move || !held_active(), cancel))
                .child(when(move || !held_active(), done))
        }))
}

/// The dot, the time and the wave of a take (the TSX library's
/// `ComposerRecordingMeter`): over the text, or `small` in the toolbar
/// while the words show in the text's place.
pub(super) fn meter(c: ComposerCx, small: bool) -> View {
    let voice = c.voice;
    let id = c.id("recording");
    let time = move || clock(voice.seconds());
    view()
        .test_id(&id)
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(format!("{} {}", voice.labels().recording, time()).into()))
        .flex_row()
        .items_center()
        .gap_2()
        .style_with(move |s| if small { s.px_1() } else { s.px_3().py_2() })
        .child(
            view()
                .test_id(&format!("{id}:dot"))
                .size_2()
                .flex_shrink_0()
                .rounded_full()
                .bg(color::foreground),
        )
        .child(
            text(time)
                .text_size(px(crate::theme::number::text_xs()))
                .tabular_nums()
                .text_color(color::muted_foreground),
        )
        .child(wave(voice, &format!("{id}:wave"), 12, 96.0, 24.0, false))
}

/// The wave of the input's level (or rolling `levels` history): `bars` bars
/// 4 points wide, 8 apart (agentui's `VoiceMeter`).
fn wave_bars(
    levels: impl Fn() -> Option<Vec<f64>> + Copy + 'static,
    level: impl Fn() -> f64 + Copy + 'static,
    id: &str,
    bars: usize,
    width: f32,
    height: f32,
    strong: bool,
) -> View {
    let mut row = view()
        .test_id(id)
        .accessibility_elements_hidden(true)
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap_1();
    for i in 0..bars {
        let shape = 0.3 + 0.7 * ((i as f32) * 1.7).sin().abs();
        row = row.child(view().w_1().rounded_full().style_with(move |s| {
            let reduced = reduce_motion();
            if let Some(hist) = levels() {
                let start = hist.len().saturating_sub(bars);
                let shown = &hist[start..];
                if let Some(&sample) = shown.get(i) {
                    let v = if reduced {
                        0.0
                    } else {
                        sample.clamp(0.0, 1.0) as f32
                    };
                    let h = 4.0 + (v * (height - 4.0)).round();
                    return s.h(px(h)).bg(if strong {
                        color::foreground()
                    } else {
                        color::muted_foreground()
                    });
                }
                return s.h(px(4.0)).bg(color::subtle_foreground().opacity(0.6));
            }
            let lvl = if reduced {
                0.0
            } else {
                level().clamp(0.0, 1.0) as f32
            };
            s.h(px(4.0 + lvl * (height - 4.0) * shape)).bg(if strong {
                color::foreground()
            } else {
                color::muted_foreground()
            })
        }));
    }
    row
}

/// The wave of the input's level: `bars` bars 4 points wide, 8 apart.
fn wave(voice: VoiceCx, id: &str, bars: usize, width: f32, height: f32, strong: bool) -> View {
    wave_bars(
        move || voice.levels(),
        move || voice.level(),
        id,
        bars,
        width,
        height,
        strong,
    )
}

/// Over the text while a take is on: the meter (the words not live), the
/// countdown, or the live words in the text's place (the TSX library's).
pub(super) fn above_text(c: ComposerCx) -> impl IntoElement {
    let voice = c.voice;
    let shows_meter = move || {
        !voice.held.get()
            && !voice.live_preview()
            && !matches!(voice.phase.get(), Phase::Idle | Phase::Starting)
    };
    let countdown = move || {
        if voice.phase.get() == Phase::Recording {
            voice.countdown()
        } else {
            None
        }
    };
    view()
        .flex_col()
        .child(when(shows_meter, move || meter(c, false)))
        .child(
            text(move || countdown().unwrap_or_default())
                .px_3()
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                .style_when(move || countdown().is_none(), |s| s.hidden()),
        )
        .child(when(move || voice.live_preview(), move || live_words(c)))
}

/// The draft as it will be: the text before, the words (those still
/// changing in grey), the text after; read only, up to eight lines.
fn live_words(c: ComposerCx) -> impl IntoElement {
    let voice = c.voice;
    let parts = move || {
        let (before, after) = voice.around.get();
        let (settled, interim) = voice.words();
        let joined = [settled.as_str(), interim.as_str()]
            .into_iter()
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let lead = spaced(before.chars().last(), joined.chars().next());
        let trail = spaced(joined.chars().last(), after.chars().next());
        let settled = if !settled.is_empty() && !interim.is_empty() {
            format!("{settled} ")
        } else {
            settled
        };
        (
            format!("{before}{lead}"),
            settled,
            interim,
            format!("{trail}{after}"),
        )
    };
    scroll()
        .test_id(&c.id("live"))
        .max_h(px(LINES * LINE + PAD))
        .child(
            text(move || parts().0)
                .px_3()
                .py_2()
                .text_size(px(crate::theme::number::text_base()))
                .line_height(nsh_core::LineHeight::Points(px(LINE)))
                .child(
                    text(move || {
                        let (s, i) = voice.words();
                        if s.is_empty() && i.is_empty() {
                            voice.labels().listening
                        } else {
                            SharedString::default()
                        }
                    })
                    .text_color(color::muted_foreground),
                )
                .child(text(move || parts().1))
                .child(text(move || parts().2).text_color(color::muted_foreground))
                .child(text(move || parts().3)),
        )
}

/// A long press on the text, while its keyboard is down (the TSX
/// library's `hold-editor`): over it, the press's.
pub(super) fn hold_cover(c: ComposerCx) -> impl IntoElement {
    let voice = c.voice;
    let shows = move || {
        idiom() != Idiom::Desktop
            && voice.read(|p| p.hold_to_talk.get()).unwrap_or(false)
            && !voice.keyboard_up()
    };
    when(shows, move || {
        hold_to_talk(view().test_id(&c.id("hold-editor")).absolute().inset_0(), c)
    })
}

/// Why a take would not start, or that its words failed, under the
/// composer; Dismiss while no take is on.
pub(super) fn error_line(c: ComposerCx) -> impl IntoElement {
    let voice = c.voice;
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .px_2()
        .py_2()
        .child(
            text(move || voice.error.get().unwrap_or_default())
                .role(AccessibilityRole::Alert)
                .flex_1()
                .min_w_0()
                .text_color(color::muted_foreground)
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite),
        )
        .child(when(
            move || voice.phase.get() == Phase::Idle,
            move || {
                button()
                    .variant(ButtonVariant::Ghost)
                    .on_press(move || {
                        voice.error.set(None);
                        c.focus();
                    })
                    .child(text(move || voice.labels().dismiss))
            },
        ))
}

/// A talk take held (the TSX library's `ComposerTalkOverlay`, agentui's
/// `TalkOverlay`): over the window, dimmed, a wide arc rising from its foot
/// with the time (or that it starts) and the wave; above it the targets,
/// Cancel and Edit, the one under the finger filled; above them what
/// letting go does, above that the words.
pub(super) fn talk_overlay(c: ComposerCx) -> impl IntoElement {
    let voice = c.voice;
    when(
        move || voice.held.get(),
        move || {
            let labels = move || voice.labels();
            let target = voice.target;
            let starting = move || voice.phase.get() == Phase::Starting || voice.queued.get();
            let win = move || window();
            let center = move || voice.center.get().unwrap_or_else(|| win().width.0 / 2.0);
            let shift = move || center() - win().width.0 / 2.0;
            let shape_width = move || win().width.0 * 2.0 + shift().abs() * 2.0;
            let arc_height = move || (win().height.0 - voice.top.get() + 48.0).max(96.0);
            let pad = |name: &'static str, i: usize, which: HoldTarget| {
                let at = element_ref();
                let on = move || target.get() == which;
                view()
                    .element_ref(&at)
                    .test_id(&format!("hold:{name}"))
                    .disabled(move || which == HoldTarget::Edit && starting())
                    .accessibility_state(move || AccessibilityState {
                        selected: on(),
                        ..Default::default()
                    })
                    .on_layout(move |_: &Bounds<Points>| {
                        spawn(async move {
                            if let Some(m) = at.measure().await {
                                voice.targets.with(|t| t[i] = Some((m.page, m.frame.size)));
                            }
                        });
                    })
                    .h_12()
                    .px_4()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .rounded_full()
                    .style_with(move |s| {
                        if on() {
                            s.bg(color::foreground())
                                .text_color(color::primary_foreground())
                        } else {
                            s.bg(color::muted()).text_color(color::foreground())
                        }
                    })
                    .child(
                        glyph_stroked(
                            move || {
                                if which == HoldTarget::Cancel {
                                    IconName::Cancel01
                                } else {
                                    IconName::PencilEdit01
                                }
                            },
                            None,
                            "2",
                        )
                        .size(px(20.0)),
                    )
                    .child(text(move || {
                        if which == HoldTarget::Cancel {
                            labels().cancel_held
                        } else {
                            labels().edit
                        }
                    }))
            };
            overlay()
                .test_id("hold:overlay")
                .absolute()
                .left_0()
                .top_0()
                .style_with(move |s| s.w(px(win().width.0)).h(px(win().height.0)))
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .flex_1()
                        .justify_end()
                        .items_center()
                        .bg(color::overlay)
                        .child(
                            view()
                                .items_center()
                                .gap_6()
                                .px_6()
                                .style_with(move |s| s.left(px(shift())))
                                .child(
                                    text(move || voice.all_words())
                                        .test_id("hold:words")
                                        .px_6()
                                        .max_w_96()
                                        .rounded(px(crate::theme::number::radius_lg()))
                                        .bg(color::muted),
                                )
                                .child(
                                    text(move || match target.get() {
                                        HoldTarget::Cancel => labels().release,
                                        HoldTarget::Edit => labels().release_to_edit,
                                        HoldTarget::Send => labels().release_to_send,
                                    })
                                    .test_id("hold:action")
                                    .rounded_full()
                                    .bg(color::muted)
                                    .px_3()
                                    .py_1()
                                    .accessibility_live_region(|| nsh_core::LiveRegion::Polite),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .gap_6()
                                        .child(pad("cancel", 0, HoldTarget::Cancel))
                                        .child(pad("edit", 1, HoldTarget::Edit)),
                                ),
                        )
                        .child(
                            view()
                                .test_id("hold:arc")
                                .self_stretch()
                                .items_center()
                                .gap_4()
                                .pt_6()
                                .mt_6()
                                .style_with(move |s| s.h(px(arc_height())))
                                .child(
                                    view()
                                        .test_id("hold:shape")
                                        .accessibility_elements_hidden(true)
                                        .absolute()
                                        .top_0()
                                        .rounded_full()
                                        .bg(color::popover)
                                        .style_with(move |s| {
                                            s.left(px(center() - shape_width() / 2.0))
                                                .w(px(shape_width()))
                                                .h(px(arc_height() * 2.0))
                                        }),
                                )
                                .child(
                                    view()
                                        .items_center()
                                        .gap_4()
                                        .style_with(move |s| s.left(px(shift())))
                                        .child(text(move || {
                                            if starting() {
                                                labels().starting
                                            } else {
                                                clock(voice.seconds()).into()
                                            }
                                        }))
                                        .child(
                                            text(move || voice.countdown().unwrap_or_default())
                                                .accessibility_live_region(|| {
                                                    nsh_core::LiveRegion::Polite
                                                })
                                                .style_when(
                                                    move || voice.countdown().is_none(),
                                                    |s| s.hidden(),
                                                ),
                                        )
                                        .child(wave(voice, "hold:wave", 16, 128.0, 32.0, true)),
                                ),
                        ),
                )
        },
    )
}

/// The selected slide target of [`ComposerTalkOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ComposerTalkTarget {
    /// Release sends the take (default).
    #[default]
    Send,
    /// Release cancels the take.
    Cancel,
    /// Release puts the words into the editor.
    Edit,
}

/// Window-space rectangle of a [`ComposerTalkOverlay`] slide target.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerTalkBounds {
    /// X coordinate in points.
    pub x: f64,
    /// Y coordinate in points.
    pub y: f64,
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
}

/// Target measurement reported by [`ComposerTalkOverlay`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ComposerTalkMeasure {
    /// Target name (`"cancel"` or `"edit"`).
    pub target: SharedString,
    /// Measured window-space bounds.
    pub bounds: ComposerTalkBounds,
}

/// Labels of [`ComposerTalkOverlay`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ComposerTalkOverlayLabels {
    /// Cancel target label (`"Cancel"`).
    #[prop(default = ComposerTalkOverlayLabels::default().cancel)]
    pub cancel: SharedString,
    /// Edit target label (`"Edit"`).
    #[prop(default = ComposerTalkOverlayLabels::default().edit)]
    pub edit: SharedString,
    /// Starting status text (`"Starting…"`).
    #[prop(default = ComposerTalkOverlayLabels::default().starting)]
    pub starting: SharedString,
    /// Action hint when target is send (`"Release to send"`).
    #[prop(default = ComposerTalkOverlayLabels::default().release_to_send)]
    pub release_to_send: SharedString,
    /// Action hint when target is cancel (`"Release to cancel"`).
    #[prop(default = ComposerTalkOverlayLabels::default().release_to_cancel)]
    pub release_to_cancel: SharedString,
    /// Action hint when target is edit (`"Release to edit"`).
    #[prop(default = ComposerTalkOverlayLabels::default().release_to_edit)]
    pub release_to_edit: SharedString,
}

impl Default for ComposerTalkOverlayLabels {
    fn default() -> Self {
        Self {
            cancel: "Cancel".into(),
            edit: "Edit".into(),
            starting: "Starting…".into(),
            release_to_send: "Release to send".into(),
            release_to_cancel: "Release to cancel".into(),
            release_to_edit: "Release to edit".into(),
        }
    }
}

/// The props of [`ComposerTalkOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerTalkOverlayProps {
    /// Active release target (`Send`, `Cancel`, or `Edit`).
    #[prop(default)]
    pub target: Prop<ComposerTalkTarget>,
    /// Whether the microphone is still starting.
    #[prop(default)]
    pub starting: Prop<bool>,
    /// Live transcript words shown above the targets.
    #[prop(default)]
    pub words: Prop<SharedString>,
    /// Elapsed recording time in seconds.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// Optional countdown label near the duration limit.
    pub countdown: Prop<Option<SharedString>>,
    /// Instantaneous input level from 0 to 1.
    #[prop(default)]
    pub level: Prop<f64>,
    /// Optional rolling level history samples from 0 to 1.
    pub levels: Prop<Option<Vec<f64>>>,
    /// Top Y coordinate of the composer frame in window space.
    #[prop(default)]
    pub top: Prop<f64>,
    /// Window-space horizontal center of the composer pane (defaults to window center).
    pub center: Prop<Option<f64>>,
    /// Overlay text labels.
    #[prop(default)]
    pub labels: Prop<ComposerTalkOverlayLabels>,
}

/// Events of [`ComposerTalkOverlay`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerTalkOverlayEvent {
    /// A slide target (`"cancel"` or `"edit"`) was measured in window space.
    #[args(measurement)]
    Measure(ComposerTalkMeasure),
}

/// Standalone full-window held-talk overlay (agentui's `TalkOverlay`): dimmed
/// backdrop, live transcript growing upward, Cancel/Edit slide targets, and
/// bottom arc with timer and waveform.
#[component]
pub fn ComposerTalkOverlay(
    props: ComposerTalkOverlayProps,
    cx: Scope<ComposerTalkOverlayEvent>,
) -> impl IntoElement {
    let win = move || window();
    let center = move || {
        props
            .center
            .get()
            .map(|c| c as f32)
            .unwrap_or_else(|| win().width.0 / 2.0)
    };
    let shift = move || center() - win().width.0 / 2.0;
    let shape_width = move || win().width.0 * 2.0 + shift().abs() * 2.0;
    let arc_height = move || (win().height.0 - props.top.get() as f32 + 48.0).max(96.0);
    let pad = move |name: &'static str, which: ComposerTalkTarget| {
        let at = element_ref();
        let on = move || props.target.get() == which;
        view()
            .element_ref(&at)
            .test_id(&format!("hold:{name}"))
            .disabled(move || which == ComposerTalkTarget::Edit && props.starting.get())
            .accessibility_state(move || AccessibilityState {
                selected: on(),
                ..Default::default()
            })
            .on_layout(move |_: &Bounds<Points>| {
                spawn(async move {
                    if let Some(m) = at.measure().await {
                        cx.emit(ComposerTalkOverlayEvent::Measure(ComposerTalkMeasure {
                            target: name.into(),
                            bounds: ComposerTalkBounds {
                                x: m.page.x.0 as f64,
                                y: m.page.y.0 as f64,
                                width: m.frame.size.width.0 as f64,
                                height: m.frame.size.height.0 as f64,
                            },
                        }));
                    }
                });
            })
            .h_12()
            .px_4()
            .flex_row()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded_full()
            .style_with(move |s| {
                if on() {
                    s.bg(color::foreground())
                        .text_color(color::primary_foreground())
                } else {
                    s.bg(color::muted()).text_color(color::foreground())
                }
            })
            .child(
                glyph_stroked(
                    move || {
                        if which == ComposerTalkTarget::Cancel {
                            IconName::Cancel01
                        } else {
                            IconName::PencilEdit01
                        }
                    },
                    None,
                    "2",
                )
                .size(px(20.0)),
            )
            .child(text(move || {
                if which == ComposerTalkTarget::Cancel {
                    props.labels.get().cancel
                } else {
                    props.labels.get().edit
                }
            }))
    };
    overlay()
        .test_id("hold:overlay")
        .absolute()
        .left_0()
        .top_0()
        .style_with(move |s| s.w(px(win().width.0)).h(px(win().height.0)))
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .flex_1()
                .justify_end()
                .items_center()
                .bg(color::overlay)
                .child(
                    view()
                        .items_center()
                        .gap_6()
                        .px_6()
                        .style_with(move |s| s.left(px(shift())))
                        .child(
                            text(move || props.words.get())
                                .test_id("hold:words")
                                .px_6()
                                .max_w_96()
                                .rounded(px(crate::theme::number::radius_lg()))
                                .bg(color::muted),
                        )
                        .child(
                            text(move || match props.target.get() {
                                ComposerTalkTarget::Cancel => props.labels.get().release_to_cancel,
                                ComposerTalkTarget::Edit => props.labels.get().release_to_edit,
                                ComposerTalkTarget::Send => props.labels.get().release_to_send,
                            })
                            .test_id("hold:action")
                            .rounded_full()
                            .bg(color::muted)
                            .px_3()
                            .py_1()
                            .accessibility_live_region(|| nsh_core::LiveRegion::Polite),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap_6()
                                .child(pad("cancel", ComposerTalkTarget::Cancel))
                                .child(pad("edit", ComposerTalkTarget::Edit)),
                        ),
                )
                .child(
                    view()
                        .test_id("hold:arc")
                        .self_stretch()
                        .items_center()
                        .gap_4()
                        .pt_6()
                        .mt_6()
                        .style_with(move |s| s.h(px(arc_height())))
                        .child(
                            view()
                                .test_id("hold:shape")
                                .accessibility_elements_hidden(true)
                                .absolute()
                                .top_0()
                                .rounded_full()
                                .bg(color::popover)
                                .style_with(move |s| {
                                    s.left(px(center() - shape_width() / 2.0))
                                        .w(px(shape_width()))
                                        .h(px(arc_height() * 2.0))
                                }),
                        )
                        .child(
                            view()
                                .items_center()
                                .gap_4()
                                .style_with(move |s| s.left(px(shift())))
                                .child(text(move || {
                                    if props.starting.get() {
                                        props.labels.get().starting
                                    } else {
                                        clock(props.seconds.get()).into()
                                    }
                                }))
                                .child(
                                    text(move || props.countdown.get().unwrap_or_default())
                                        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                                        .style_when(
                                            move || props.countdown.with(Option::is_none),
                                            |s| s.hidden(),
                                        ),
                                )
                                .child(wave_bars(
                                    move || props.levels.get(),
                                    move || props.level.get(),
                                    "hold:wave",
                                    16,
                                    128.0,
                                    32.0,
                                    true,
                                )),
                        ),
                ),
        )
}

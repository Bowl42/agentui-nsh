//! What agentui's `AgentTurn` reads of its parts (`src/components/agent-turn.tsx`
//! and the TSX library's `internal/turn-edits.ts`, `internal/turn-exploration.ts`):
//! its parts as data, the runs, explorations and merged edits they fold
//! into, the failures a later retry resolves, a run's line, a call's words,
//! a thought's line and the folds a part is under. No view lives here
//!.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::LazyLock,
};

use nsh_core::prelude::*;
use regex::Regex;

use super::describe_command::{DescribedCommand, describe_command};
use super::unified_diff::{DiffFile, parse_unified_diff};
use crate::func::Func;

/// What a part is (agentui's `type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentPartType {
    /// `"tool"`: a call the agent made (a read, an edit, a command…).
    #[default]
    Tool,
    /// `"reasoning"`: a thought, streamed.
    Reasoning,
    /// `"decision"`: what the reader decided when the agent asked.
    Decision,
    /// `"content"`: what the agent said or showed.
    Content,
    /// `"steer"`: what the user sent into the turn while it ran.
    Steer,
    /// `"superseded"`: an attempt cut off and replaced.
    Superseded,
    /// `"event"`: what came to the agent from outside.
    Event,
}

/// A part's state (a call's, a thought's, an event's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentPartStatus {
    /// `"done"`.
    #[default]
    Done,
    /// `"running"`.
    Running,
    /// `"waiting"`: for the reader (a permission).
    Waiting,
    /// `"error"`: a call that failed.
    Error,
    /// `"failed"`: an event's.
    Failed,
    /// `"stopped"`: an event's.
    Stopped,
}

/// Where the source cut a command's output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentOutputCut {
    /// `"start"`: what is given is its end.
    #[default]
    Start,
    /// `"end"`: what is given is its start.
    End,
}

/// How a call's media sits while folded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentMediaLayout {
    /// `"image"`: one image, a sixth of the column.
    #[default]
    Image,
    /// `"row"`: a collection or a video, a row of its own.
    Row,
}

/// Steps not here yet (a turn's or an attempt's `steps`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum AgentTurnSteps {
    /// `"deferred"`: loaded when opened.
    #[default]
    Deferred,
    /// `"loading"`.
    Loading,
    /// `"error"`: could not be loaded.
    Error,
}

/// A part of a turn: agentui's `AgentTurnPart` union as one record, its
/// `type` saying which fields it reads. What agentui takes as a
/// `ReactNode` (a title, an icon, an outcome, a call's details or media, a
/// content's body, a steer's words) is text here, or, named in `slots`, an
/// element the turn's `render_slot` makes (key `"<id>:<field>"`). The parts
/// of a superseded attempt follow it, each naming it in `attempt`.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentTurnPart {
    /// Its id, stable for its life (its row's key).
    pub id: SharedString,
    /// What it is.
    #[prop(rename = "type", default)]
    pub kind_of: AgentPartType,
    /// A call's, a thought's or an event's state.
    pub status: Option<AgentPartStatus>,
    /// A call's kind (`"read"`, `"command"`, an app's own) or an event's
    /// (`"monitor"`, `"task"`, `"wake"`).
    pub kind: Option<SharedString>,
    /// A thought's text; a content's, a steer's or a call's words as text.
    pub text: Option<SharedString>,
    /// How long it took, in the app's words.
    pub duration: Option<SharedString>,
    /// A shell command, as typed.
    pub command: Option<SharedString>,
    /// The agent's words for what a call does.
    pub description: Option<SharedString>,
    /// The file a call read, edited or wrote; the folder it listed.
    pub path: Option<SharedString>,
    /// What it searched for.
    pub pattern: Option<SharedString>,
    /// Lines an edit added.
    pub added: Option<f64>,
    /// Lines an edit removed.
    pub removed: Option<f64>,
    /// An edit's change, as unified text.
    pub diff: Option<SharedString>,
    /// An edit's change, as parsed files.
    pub diff_files: Option<Vec<DiffFile>>,
    /// What a command wrote.
    pub output: Option<SharedString>,
    /// Where the source cut its output.
    pub output_truncated: Option<AgentOutputCut>,
    /// Its output is being fetched.
    #[prop(default)]
    pub output_loading: bool,
    /// A command's exit code.
    pub exit_code: Option<f64>,
    /// A call's or a decision's words (an event's title).
    pub title: Option<SharedString>,
    /// What came of a call, at its line's end.
    pub outcome: Option<SharedString>,
    /// What a call is at now, under its line while closed.
    pub progress: Option<SharedString>,
    /// A decision's or an event's words at its line's end.
    pub meta: Option<SharedString>,
    /// Why an attempt was superseded.
    pub reason: Option<SharedString>,
    /// How a call's media sits while folded.
    pub media_layout: Option<AgentMediaLayout>,
    /// When a steer was sent (ms since the epoch).
    pub started_at: Option<f64>,
    /// The first steer's: how long the agent worked before it.
    pub before: Option<SharedString>,
    /// The superseded attempt this part is of.
    pub attempt: Option<SharedString>,
    /// An attempt's steps not here yet.
    pub steps: Option<AgentTurnSteps>,
    /// An event's source.
    pub source: Option<SharedString>,
    /// An event's time.
    pub time: Option<SharedString>,
    /// An event's words.
    pub event_labels: Option<crate::components::agent_event::AgentEventLabels>,
    /// Precomputed per-line output tones (when the caller supplies a custom
    /// `outputTone` formatter that cannot cross into Rust).
    pub output_tones: Option<Vec<OutputTone>>,
    /// The fields given as elements (`"title"`, `"icon"`, `"outcome"`,
    /// `"progress"`, `"details"`, `"media"`, `"content"`, `"meta"`,
    /// `"reason"`, `"source"`).
    #[prop(default)]
    pub slots: Vec<SharedString>,
}

impl AgentTurnPart {
    /// Whether `field` is an element the turn's renderer makes.
    pub fn slot(&self, field: &str) -> bool {
        self.slots.iter().any(|s| s == field)
    }

    /// Whether it is a call.
    pub fn is_tool(&self) -> bool {
        self.kind_of == AgentPartType::Tool
    }

    /// Its state, `done` when it has none.
    pub fn state(&self) -> AgentPartStatus {
        self.status.unwrap_or_default()
    }

    /// A call with media.
    pub fn has_media(&self) -> bool {
        self.is_tool() && self.slot("media")
    }

    fn described(&self) -> Option<DescribedCommand> {
        (self.kind.as_deref() == Some("command"))
            .then_some(())
            .and(self.command.as_deref())
            .map(|c| describe_command(c, None))
    }
}

/// A call's kind the turn words (agentui's `AgentToolKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolKind {
    /// Read a file.
    Read,
    /// Searched.
    Search,
    /// Listed a folder.
    List,
    /// Edited a file.
    Edit,
    /// Wrote a file.
    Write,
    /// Ran a command.
    Command,
}

impl ToolKind {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "read" => Self::Read,
            "search" => Self::Search,
            "list" => Self::List,
            "edit" => Self::Edit,
            "write" => Self::Write,
            "command" => Self::Command,
            _ => return None,
        })
    }

    /// Its canonical string key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Search => "search",
            Self::List => "list",
            Self::Edit => "edit",
            Self::Write => "write",
            Self::Command => "command",
        }
    }
}

/// A step's state, as its words say it (agentui's `AgentStepState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepState {
    /// Done.
    Done,
    /// Running.
    Running,
    /// Waiting for the reader.
    Waiting,
    /// Stopped while running.
    Stopped,
}

impl StepState {
    /// Its canonical string key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Stopped => "stopped",
        }
    }
}

/// What a run's calls did, counted for its line (agentui's `AgentWorkCount`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorkCount {
    /// Files read.
    pub read: usize,
    /// Searches.
    pub searched: usize,
    /// Listings.
    pub listed: usize,
    /// Files edited or written.
    pub edited: usize,
    /// Commands run.
    pub ran: usize,
    /// Calls of no kind the turn knows or `kinds` names.
    pub other: usize,
}

type Words1 = Func<dyn Fn(f64) -> SharedString>;
/// A run's line from its counts, the app's kinds' phrases and the rest.
pub type SummaryWords = Func<dyn Fn(WorkCount, &[SharedString], &str) -> SharedString>;
type WordsOpt = Func<dyn Fn(Option<SharedString>) -> SharedString>;

/// agentui's `AgentTurnLabels`: text labels, and functions (Rust's; TSX
/// keeps their defaults, crate::func).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AgentTurnLabels {
    /// Before a steer's words, for screen readers.
    #[prop(default = AgentTurnLabels::default().steer)]
    pub steer: SharedString,
    /// A superseded attempt's line.
    #[prop(default = AgentTurnLabels::default().superseded)]
    pub superseded: SharedString,
    /// After it, when a steer comes right after it.
    #[prop(default = AgentTurnLabels::default().cut_off_by_steer)]
    pub cut_off_by_steer: SharedString,
    /// Its title while it runs.
    #[prop(default = AgentTurnLabels::default().working)]
    pub working: SharedString,
    /// Its link to the agent lost, no longer trying.
    #[prop(default = AgentTurnLabels::default().offline)]
    pub offline: SharedString,
    /// Its title while it thinks.
    #[prop(default = AgentTurnLabels::default().thinking)]
    pub thinking: SharedString,
    /// After a command's verb, for one the agent did not describe.
    #[prop(default = AgentTurnLabels::default().script)]
    pub script: SharedString,
    /// A call of the app's kind with no title or description.
    #[prop(default = AgentTurnLabels::default().tool)]
    pub tool: SharedString,
    /// A failed call's end with nothing more to say.
    #[prop(default = AgentTurnLabels::default().error)]
    pub error: SharedString,
    /// A waiting call's end.
    #[prop(default = AgentTurnLabels::default().waiting)]
    pub waiting: SharedString,
    /// Where the source cut the start of its output.
    #[prop(default = AgentTurnLabels::default().output_truncated_start)]
    pub output_truncated_start: SharedString,
    /// Where the source cut the end of its output.
    #[prop(default = AgentTurnLabels::default().output_truncated_end)]
    pub output_truncated_end: SharedString,
    /// A finished command printed nothing.
    #[prop(default = AgentTurnLabels::default().no_output)]
    pub no_output: SharedString,
    /// Its output is being fetched.
    #[prop(default = AgentTurnLabels::default().loading_output)]
    pub loading_output: SharedString,
    /// Its steps are being fetched.
    #[prop(default = AgentTurnLabels::default().loading_steps)]
    pub loading_steps: SharedString,
    /// Its steps could not be loaded.
    #[prop(default = AgentTurnLabels::default().steps_failed)]
    pub steps_failed: SharedString,
    /// Tries to load its steps again.
    #[prop(default = AgentTurnLabels::default().retry)]
    pub retry: SharedString,
    /// The command's copy button.
    #[prop(default = AgentTurnLabels::default().copy)]
    pub copy: SharedString,
    /// After it copied.
    #[prop(default = AgentTurnLabels::default().copied)]
    pub copied: SharedString,
    /// The button that opens a call in the app's view.
    #[prop(default = AgentTurnLabels::default().expand)]
    pub expand: SharedString,
    /// Over what a subagent handed back.
    #[prop(default = AgentTurnLabels::default().result)]
    pub result: SharedString,
    /// A long steer's fold: "Show all".
    #[prop(default = AgentTurnLabels::default().steer_more)]
    pub steer_more: SharedString,
    /// A long steer's fold: "Show less".
    #[prop(default = AgentTurnLabels::default().steer_less)]
    pub steer_less: SharedString,
    /// A long steer's reading bar action.
    #[prop(default = AgentTurnLabels::default().steer_collapse)]
    pub steer_collapse: SharedString,
    /// A long steer's line count: "12 lines".
    #[prop(default = AgentTurnLabels::default().steer_lines)]
    pub steer_lines: Words1,
    /// A long steer's word count: "40 words".
    #[prop(default = AgentTurnLabels::default().steer_words)]
    pub steer_words: Words1,
    /// Reconnecting, try `attempt` of `attempts`.
    #[prop(default = AgentTurnLabels::default().reconnecting)]
    pub reconnecting: Func<dyn Fn(f64, Option<f64>) -> SharedString>,
    /// Its title once over, with the turn's duration.
    #[prop(default = AgentTurnLabels::default().worked)]
    pub worked: WordsOpt,
    /// Failed, after its duration.
    #[prop(default = AgentTurnLabels::default().failed)]
    pub failed: WordsOpt,
    /// Stopped, after its duration.
    #[prop(default = AgentTurnLabels::default().stopped)]
    pub stopped: WordsOpt,
    /// How long it has run, in seconds.
    #[prop(default = AgentTurnLabels::default().elapsed)]
    pub elapsed: Words1,
    /// A thought's line, once over.
    #[prop(default = AgentTurnLabels::default().thought)]
    pub thought: WordsOpt,
    /// A kind's verb in a state.
    #[prop(default = AgentTurnLabels::default().verb)]
    pub verb: Func<dyn Fn(ToolKind, StepState) -> SharedString>,
    /// "3 files".
    #[prop(default = AgentTurnLabels::default().files)]
    pub files: Words1,
    /// A run's line from its counts, the app's kinds' phrases and what it
    /// leaves out.
    #[prop(default = AgentTurnLabels::default().summary)]
    pub summary: SummaryWords,
    /// "6 other actions".
    #[prop(default = AgentTurnLabels::default().other_actions)]
    pub other_actions: Words1,
    /// The line over reads, searches and listings in a row.
    #[prop(default = AgentTurnLabels::default().looked)]
    pub looked: Func<dyn Fn(WorkCount) -> SharedString>,
    /// "4 steps".
    #[prop(default = AgentTurnLabels::default().steps)]
    pub steps: Words1,
    /// "1 failed".
    #[prop(default = AgentTurnLabels::default().failures)]
    pub failures: Words1,
    /// "4 edits".
    #[prop(default = AgentTurnLabels::default().edits)]
    pub edits: Words1,
    /// "+38 −12".
    #[prop(default = AgentTurnLabels::default().changes)]
    pub changes: Func<dyn Fn(f64, f64) -> SharedString>,
    /// "Exit 2".
    #[prop(default = AgentTurnLabels::default().exit)]
    pub exit: Words1,
    /// "Show 2 earlier lines".
    #[prop(default = AgentTurnLabels::default().earlier_lines)]
    pub earlier_lines: Words1,
    /// "Show all 50 lines".
    #[prop(default = AgentTurnLabels::default().all_lines)]
    pub all_lines: Words1,
}

fn plural(count: f64, one: &str) -> String {
    format!(
        "{count} {}",
        if count == 1.0 {
            one.to_string()
        } else {
            format!("{one}s")
        }
    )
}

fn times(count: usize) -> String {
    match count {
        1 => "once".into(),
        2 => "twice".into(),
        n => format!("{n} times"),
    }
}

fn capitalize(text: &str) -> String {
    let mut c = text.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn verbs(kind: ToolKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        ToolKind::Read => ("Read", "Reading", "read"),
        ToolKind::Search => ("Searched for", "Searching for", "search for"),
        ToolKind::List => ("Listed files in", "Listing files in", "list files in"),
        ToolKind::Edit => ("Edited", "Editing", "edit"),
        ToolKind::Write => ("Wrote", "Writing", "write"),
        ToolKind::Command => ("Ran", "Running", "run"),
    }
}

fn f<A: 'static>(g: impl Fn(A) -> String + 'static) -> Func<dyn Fn(A) -> SharedString> {
    Func(Rc::new(move |a| g(a).into()))
}

impl Default for AgentTurnLabels {
    fn default() -> Self {
        Self {
            steer: "You".into(),
            superseded: "Superseded attempt".into(),
            cut_off_by_steer: "Cut off by a steer".into(),
            working: "Working".into(),
            offline: "Disconnected".into(),
            thinking: "Thinking".into(),
            script: "a script".into(),
            tool: "Used a tool".into(),
            error: "Failed".into(),
            waiting: "Waiting for you".into(),
            output_truncated_start: "Earlier output not shown".into(),
            output_truncated_end: "Later output not shown".into(),
            no_output: "No output".into(),
            loading_output: "Loading output…".into(),
            loading_steps: "Loading steps".into(),
            steps_failed: "Could not load the steps".into(),
            retry: "Retry".into(),
            copy: "Copy command".into(),
            copied: "Copied".into(),
            expand: "Expand".into(),
            result: "Result".into(),
            steer_more: "Show all".into(),
            steer_less: "Show less".into(),
            steer_collapse: "Collapse".into(),
            steer_lines: f(|n: f64| plural(n, "line")),
            steer_words: f(|n: f64| plural(n, "word")),
            reconnecting: Func(Rc::new(|attempt: f64, attempts: Option<f64>| {
                match attempts {
                    Some(n) => format!("Reconnecting {attempt}/{n}"),
                    None => format!("Reconnecting {attempt}"),
                }
                .into()
            })),
            worked: f(|d: Option<SharedString>| {
                d.map_or("Worked".into(), |d| format!("Worked for {d}"))
            }),
            failed: f(|d: Option<SharedString>| {
                d.map_or("Failed".into(), |d| format!("Failed after {d}"))
            }),
            stopped: f(|d: Option<SharedString>| {
                d.map_or("Stopped".into(), |d| format!("Stopped after {d}"))
            }),
            elapsed: f(|s: f64| {
                if s < 60.0 {
                    format!("{s}s")
                } else {
                    format!("{}m {:02}s", (s / 60.0).floor(), s % 60.0)
                }
            }),
            thought: f(|d: Option<SharedString>| {
                d.map_or("Thought".into(), |d| format!("Thought for {d}"))
            }),
            verb: Func(Rc::new(|kind: ToolKind, state: StepState| {
                let (done, running, base) = verbs(kind);
                match state {
                    StepState::Running => running.into(),
                    StepState::Waiting => format!("Wants to {base}").into(),
                    StepState::Stopped => {
                        format!("Stopped while {}", running.to_lowercase()).into()
                    }
                    StepState::Done => done.into(),
                }
            })),
            files: f(|n: f64| plural(n, "file")),
            summary: Func(Rc::new(
                |count: WorkCount, kinds: &[SharedString], others: &str| {
                    let mut phrases: Vec<String> = Vec::new();
                    if count.read > 0 {
                        phrases.push(format!("explored {}", plural(count.read as f64, "file")));
                    } else if count.searched > 0 {
                        phrases.push(format!("searched {}", times(count.searched)));
                    } else if count.listed > 0 {
                        phrases.push("listed files".into());
                    }
                    if count.edited > 0 {
                        phrases.push(if !phrases.is_empty() {
                            format!("edited {}", count.edited)
                        } else if count.edited == 1 {
                            "edited a file".into()
                        } else {
                            format!("edited {} files", count.edited)
                        });
                    }
                    if count.ran > 0 {
                        phrases.push(if count.ran == 1 {
                            "ran a command".into()
                        } else {
                            format!("ran {} commands", count.ran)
                        });
                    }
                    phrases.extend(kinds.iter().map(|k| k.to_string()));
                    if count.other > 0 {
                        phrases.push(if count.other == 1 {
                            "used a tool".into()
                        } else {
                            format!("used {} tools", count.other)
                        });
                    }
                    if phrases.is_empty() {
                        return SharedString::default();
                    }
                    let tail = if others.is_empty() {
                        String::new()
                    } else {
                        format!(" and {others}")
                    };
                    capitalize(&(phrases.join(", ") + &tail)).into()
                },
            )),
            other_actions: f(|n: f64| plural(n, "other action")),
            looked: Func(Rc::new(|count: WorkCount| {
                let mut phrases: Vec<String> = Vec::new();
                if count.read > 0 {
                    phrases.push(format!("read {}", plural(count.read as f64, "file")));
                }
                if count.searched > 0 {
                    phrases.push(format!("searched {}", times(count.searched)));
                }
                if count.listed > 0 {
                    phrases.push(format!("listed {}", plural(count.listed as f64, "folder")));
                }
                capitalize(&phrases.join(", ")).into()
            })),
            steps: f(|n: f64| plural(n, "step")),
            failures: f(|n: f64| format!("{n} failed")),
            edits: f(|n: f64| plural(n, "edit")),
            changes: Func(Rc::new(|a: f64, r: f64| format!("+{a} −{r}").into())),
            exit: f(|n: f64| format!("Exit {n}")),
            earlier_lines: f(|n: f64| {
                format!(
                    "Show {n} earlier {}",
                    if n == 1.0 { "line" } else { "lines" }
                )
            }),
            all_lines: f(|n: f64| format!("Show all {}", plural(n, "line"))),
        }
    }
}

/// Words of the app's own kinds of call, by count: `words[n - 1]` for `n`
/// calls (agentui's `kinds: Record<string, (calls) => string>`, a table
/// because a TSX function cannot cross; the last stands for more).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentKindWords {
    /// The kind (`"agent"`, `"web"`).
    pub kind: SharedString,
    /// Its words for 1, 2, … calls.
    #[prop(default)]
    pub words: Vec<SharedString>,
}

fn kind_words(kinds: &[AgentKindWords], kind: &str, n: usize) -> Option<SharedString> {
    let k = kinds.iter().find(|k| k.kind == kind)?;
    k.words.get(n.saturating_sub(1)).or(k.words.last()).cloned()
}

/// A run of steps in a row (agentui's runs): its key is its first step's
/// id with `:run`.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// `"<first id>:run"`.
    pub key: SharedString,
    /// Its steps' indexes in the parts.
    pub parts: Vec<usize>,
}

/// Steps (calls, thoughts, decisions) in a row; an answer, a steer or an
/// event ends a run.
pub fn turn_runs(parts: &[AgentTurnPart]) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut open = false;
    for (i, part) in parts.iter().enumerate() {
        if !matches!(
            part.kind_of,
            AgentPartType::Tool | AgentPartType::Reasoning | AgentPartType::Decision
        ) {
            open = false;
            continue;
        }
        if !open {
            runs.push(Run {
                key: format!("{}:run", part.id).into(),
                parts: Vec::new(),
            });
            open = true;
        }
        runs.last_mut().expect("a run").parts.push(i);
    }
    runs
}

/// Failed calls no later successful retry of the same trimmed command
/// resolved (across steers and answers).
pub fn unresolved_failures(parts: &[AgentTurnPart]) -> HashSet<SharedString> {
    let mut successful = HashSet::new();
    let mut unresolved = HashSet::new();
    for part in parts.iter().rev() {
        if !part.is_tool() {
            continue;
        }
        let command = part.command.as_deref().map(str::trim);
        if part.state() == AgentPartStatus::Error && command.is_none_or(|c| !successful.contains(c))
        {
            unresolved.insert(part.id.clone());
        }
        if part.state() == AgentPartStatus::Done
            && let Some(c) = command
        {
            successful.insert(c.to_string());
        }
    }
    unresolved
}

/// A step kept in sight while its run or the work is folded: a decision,
/// a live or failed call, a running thought.
pub fn keep_step(part: &AgentTurnPart) -> bool {
    match part.kind_of {
        AgentPartType::Decision => true,
        AgentPartType::Tool => matches!(
            part.state(),
            AgentPartStatus::Running | AgentPartStatus::Waiting | AgentPartStatus::Error
        ),
        AgentPartType::Reasoning => part.state() == AgentPartStatus::Running,
        _ => false,
    }
}

/// Whether `id` is a part of `parts`, or of an attempt among them.
pub fn contains_part(parts: &[AgentTurnPart], id: &str) -> bool {
    parts.iter().any(|p| p.id == id)
}

/// Completed reads, searches and listings in a row (two or more): one
/// line, "Read 2 files, searched once" (the TSX library's explorations).
#[derive(Debug, Clone, PartialEq)]
pub struct Exploration {
    /// `"<first id>:look"`.
    pub key: SharedString,
    /// Its calls' indexes.
    pub parts: Vec<usize>,
    /// What they did.
    pub count: WorkCount,
}

/// The explorations among `parts`.
pub fn turn_explorations(parts: &[AgentTurnPart]) -> Vec<Exploration> {
    let mut groups: Vec<Exploration> = Vec::new();
    let mut open = false;
    let mut paths: HashSet<String> = HashSet::new();
    for (i, part) in parts.iter().enumerate() {
        let intent = part.described();
        let kind = intent
            .as_ref()
            .map(|d| d.kind().to_string())
            .or_else(|| {
                part.is_tool()
                    .then(|| part.kind.as_deref().unwrap_or("").to_string())
            })
            .unwrap_or_default();
        if !part.is_tool()
            || part.state() != AgentPartStatus::Done
            || part.has_media()
            || !matches!(kind.as_str(), "read" | "search" | "list")
        {
            open = false;
            continue;
        }
        if !open {
            paths.clear();
            groups.push(Exploration {
                key: format!("{}:look", part.id).into(),
                parts: Vec::new(),
                count: WorkCount::default(),
            });
            open = true;
        }
        let group = groups.last_mut().expect("a group");
        group.parts.push(i);
        match kind.as_str() {
            "read" => {
                match &intent {
                    Some(DescribedCommand::Read { paths: p }) => paths.extend(p.iter().cloned()),
                    _ => {
                        paths.insert(part.path.as_deref().unwrap_or(&part.id).to_string());
                    }
                }
                group.count.read = paths.len();
            }
            "search" => group.count.searched += 1,
            _ => group.count.listed += 1,
        }
    }
    groups.retain(|g| g.parts.len() > 1);
    groups
}

/// A file's completed edits in one run, merged under its first call
/// (the TSX library's `turnEdits`).
#[derive(Debug, Clone, PartialEq)]
pub struct EditGroup {
    /// The first call's id.
    pub key: SharedString,
    /// The file.
    pub path: SharedString,
    /// Its calls' indexes.
    pub calls: Vec<usize>,
}

/// The merged edits among `parts` (two or more calls on a file).
pub fn turn_edits(parts: &[AgentTurnPart]) -> Vec<EditGroup> {
    let mut groups: Vec<EditGroup> = Vec::new();
    let mut paths: HashMap<SharedString, usize> = HashMap::new();
    for (i, part) in parts.iter().enumerate() {
        if !matches!(
            part.kind_of,
            AgentPartType::Tool | AgentPartType::Reasoning | AgentPartType::Decision
        ) {
            paths.clear();
        }
        if !part.is_tool()
            || part.has_media()
            || !matches!(part.state(), AgentPartStatus::Done | AgentPartStatus::Error)
        {
            continue;
        }
        let path = match part.described() {
            Some(DescribedCommand::Edit { paths }) if paths.len() == 1 => {
                Some(SharedString::from(paths[0].clone()))
            }
            _ if part.kind.as_deref() == Some("edit") => part.path.clone(),
            _ => None,
        };
        let Some(path) = path else { continue };
        let at = *paths.entry(path.clone()).or_insert_with(|| {
            groups.push(EditGroup {
                key: part.id.clone(),
                path: path.clone(),
                calls: Vec::new(),
            });
            groups.len() - 1
        });
        groups[at].calls.push(i);
    }
    groups.retain(|g| g.calls.len() > 1);
    groups
}

/// A call's change as parsed files (a bare hunk read as `change`'s).
pub fn diff_files_of(part: &AgentTurnPart, name: &str) -> Vec<DiffFile> {
    if let Some(files) = &part.diff_files {
        return files.clone();
    }
    let Some(diff) = &part.diff else {
        return Vec::new();
    };
    static HEADED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^(diff |--- )").unwrap());
    if HEADED.is_match(diff) {
        parse_unified_diff(diff)
    } else {
        parse_unified_diff(&format!("--- a/{name}\n+++ b/{name}\n{diff}"))
    }
}

/// A file's edits merged: one file, its hunks in order of their new start,
/// each headed `@@ <start> <section>`.
pub fn merged_edit_diff(parts: &[AgentTurnPart], group: &EditGroup) -> Vec<DiffFile> {
    let files: Vec<DiffFile> = group
        .calls
        .iter()
        .flat_map(|&i| diff_files_of(&parts[i], &group.path))
        .collect();
    let Some(first) = files.first() else {
        return Vec::new();
    };
    let mut hunks: Vec<_> = files.iter().flat_map(|f| f.hunks.iter().cloned()).collect();
    hunks.sort_by_key(|h| h.new_start);
    for h in &mut hunks {
        h.header = match &h.section {
            Some(s) => format!("@@ {} {s}", h.new_start),
            None => format!("@@ {}", h.new_start),
        }
        .into();
    }
    vec![DiffFile {
        name: group.path.clone(),
        hunks,
        added: files.iter().map(|f| f.added).sum(),
        removed: files.iter().map(|f| f.removed).sum(),
        ..first.clone()
    }]
}

/// The call a merged edit shows `id` in (its group's key), else `id`.
pub fn edit_target(parts: &[AgentTurnPart], id: &str) -> SharedString {
    let top: Vec<AgentTurnPart> = parts
        .iter()
        .filter(|p| p.attempt.is_none())
        .cloned()
        .collect();
    for g in turn_edits(&top) {
        if g.calls.iter().any(|&i| top[i].id == id) {
            return g.key;
        }
    }
    for p in parts
        .iter()
        .filter(|p| p.kind_of == AgentPartType::Superseded)
    {
        let inner: Vec<AgentTurnPart> = parts
            .iter()
            .filter(|q| q.attempt.as_ref() == Some(&p.id))
            .cloned()
            .collect();
        for g in turn_edits(&inner) {
            if g.calls.iter().any(|&i| inner[i].id == id) {
                return g.key;
            }
        }
    }
    id.to_string().into()
}

/// A call's kind as the turn words it: a command read as a read, a
/// search, a listing or an edit is that; an unknown kind a command.
pub fn tool_kind(part: &AgentTurnPart) -> ToolKind {
    let described = part
        .command
        .as_deref()
        .map(|c| describe_command(c, part.description.as_deref()));
    if part.kind.as_deref() == Some("command")
        && let Some(k) = described.as_ref().and_then(|d| {
            ToolKind::of(d.kind()).filter(|k| *k != ToolKind::Command && *k != ToolKind::Write)
        })
    {
        return k;
    }
    part.kind
        .as_deref()
        .and_then(ToolKind::of)
        .unwrap_or(ToolKind::Command)
}

/// A call's words: its title, its description, or its kind's verb and
/// what it acted on ("Read app.ts", "Running acme check").
pub fn tool_title(part: &AgentTurnPart, labels: &AgentTurnLabels, ended: bool) -> SharedString {
    if let Some(t) = &part.title {
        return t.clone();
    }
    if let Some(d) = &part.description {
        return d.clone();
    }
    let value = part
        .command
        .as_deref()
        .map(|c| describe_command(c, part.description.as_deref()));
    let kind = tool_kind(part);
    let target: String = match &value {
        Some(DescribedCommand::Read { paths }) | Some(DescribedCommand::Edit { paths }) => {
            if paths.len() == 1 {
                paths[0].clone()
            } else {
                (labels.files)(paths.len() as f64).to_string()
            }
        }
        Some(DescribedCommand::Search { pattern, .. }) => pattern.clone(),
        Some(DescribedCommand::List { path }) => path.clone(),
        _ => part
            .path
            .as_ref()
            .or(part.pattern.as_ref())
            .or(part.command.as_ref())
            .map(|s| s.to_string())
            .unwrap_or_else(|| labels.script.to_string()),
    };
    let phase = match part.state() {
        AgentPartStatus::Running if ended => StepState::Stopped,
        AgentPartStatus::Running => StepState::Running,
        AgentPartStatus::Waiting => StepState::Waiting,
        _ => StepState::Done,
    };
    let visible = if matches!(kind, ToolKind::Read | ToolKind::Edit | ToolKind::Write) {
        target
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&target)
            .to_string()
    } else {
        target
    };
    format!("{} {visible}", (labels.verb)(kind, phase)).into()
}

/// A run's line: what its calls did, files once each, past three groups
/// the rest as "N other actions"; its steps' count where they say nothing.
pub fn summarize_run(
    parts: &[&AgentTurnPart],
    labels: &AgentTurnLabels,
    kinds: &[AgentKindWords],
) -> SharedString {
    let mut count = WorkCount::default();
    let mut read: HashSet<String> = HashSet::new();
    let mut edited: HashSet<String> = HashSet::new();
    let mut custom: Vec<(SharedString, usize)> = Vec::new();
    for part in parts {
        if !part.is_tool() {
            continue;
        }
        let described = part
            .command
            .as_deref()
            .filter(|_| part.kind.as_deref() == Some("command"))
            .map(|c| describe_command(c, None));
        let kind: Option<String> = match &described {
            Some(d) if d.kind() != "run" => Some(d.kind().into()),
            _ => part.kind.as_ref().map(|k| k.to_string()),
        };
        match kind.as_deref() {
            Some(k @ ("read" | "edit" | "write")) => {
                let fallback = vec![
                    part.path
                        .as_ref()
                        .map_or_else(|| format!("#{}", part.id), |p| p.to_string()),
                ];
                let paths = match &described {
                    Some(DescribedCommand::Read { paths })
                    | Some(DescribedCommand::Edit { paths }) => {
                        if paths.is_empty() {
                            vec![format!("#{}", part.id)]
                        } else {
                            paths.clone()
                        }
                    }
                    _ => fallback,
                };
                let set = if k == "read" { &mut read } else { &mut edited };
                set.extend(paths);
            }
            Some("search") => count.searched += 1,
            Some("list") => count.listed += 1,
            Some("command") => count.ran += 1,
            Some(k) if kinds.iter().any(|w| w.kind == k) => {
                match custom.iter_mut().find(|(c, _)| c == k) {
                    Some((_, n)) => *n += 1,
                    None => custom.push((k.to_string().into(), 1)),
                }
            }
            _ => count.other += 1,
        }
    }
    count.read = read.len();
    count.edited = edited.len();
    let mut kept = 0;
    let mut dropped = 0;
    let mut keep = |n: usize| {
        if n == 0 {
            return false;
        }
        kept += 1;
        if kept <= 3 {
            return true;
        }
        dropped += n;
        false
    };
    if !keep(count.edited) {
        count.edited = 0;
    }
    if !keep(count.ran) {
        count.ran = 0;
    }
    if !keep(count.read + count.searched + count.listed) {
        count.read = 0;
        count.searched = 0;
        count.listed = 0;
    }
    let mut phrases = Vec::new();
    for (kind, n) in &custom {
        if keep(*n)
            && let Some(w) = kind_words(kinds, kind, *n)
        {
            phrases.push(w);
        }
    }
    if !keep(count.other) {
        count.other = 0;
    }
    let others = if dropped > 0 {
        (labels.other_actions)(dropped as f64).to_string()
    } else {
        String::new()
    };
    let line = (labels.summary)(count, &phrases, &others);
    if line.is_empty() {
        (labels.steps)(parts.len() as f64)
    } else {
        line
    }
}

/// Key-value string override for a function label supplied from TSX.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentLabelPair {
    /// Lookup key (e.g. `"3"`, `"read:done"`, `""`).
    pub key: SharedString,
    /// Precomputed label string.
    pub value: SharedString,
}

/// Precomputed overrides for function fields of [`AgentTurnLabels`], allowing
/// TSX callers to pass arbitrary function labels without falling back to TSX.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AgentTurnLabelOverrides {
    /// Precomputed `reconnecting(attempt, attempts)`.
    pub reconnecting: Option<SharedString>,
    /// Precomputed `worked(duration)` keyed by duration (`""` for `None`).
    #[prop(default)]
    pub worked: Vec<AgentLabelPair>,
    /// Precomputed `failed(duration)`.
    #[prop(default)]
    pub failed: Vec<AgentLabelPair>,
    /// Precomputed `stopped(duration)`.
    #[prop(default)]
    pub stopped: Vec<AgentLabelPair>,
    /// Precomputed `elapsed(seconds)` keyed by integer seconds.
    #[prop(default)]
    pub elapsed: Vec<AgentLabelPair>,
    /// Precomputed `thought(duration)`.
    #[prop(default)]
    pub thought: Vec<AgentLabelPair>,
    /// Precomputed `verb(kind, state)` keyed by `"<kind>:<state>"`.
    #[prop(default)]
    pub verb: Vec<AgentLabelPair>,
    /// Precomputed `files(n)` keyed by integer `n`.
    #[prop(default)]
    pub files: Vec<AgentLabelPair>,
    /// Precomputed `other_actions(n)` keyed by integer `n`.
    #[prop(default)]
    pub other_actions: Vec<AgentLabelPair>,
    /// Precomputed `summary(count, kinds, others)` keyed by `"r,s,l,e,c,o|kinds|others"`.
    #[prop(default)]
    pub summary: Vec<AgentLabelPair>,
    /// Precomputed `looked(count)` keyed by `"r,s,l"`.
    #[prop(default)]
    pub looked: Vec<AgentLabelPair>,
    /// Precomputed `steps(n)`.
    #[prop(default)]
    pub steps: Vec<AgentLabelPair>,
    /// Precomputed `failures(n)`.
    #[prop(default)]
    pub failures: Vec<AgentLabelPair>,
    /// Precomputed `edits(n)`.
    #[prop(default)]
    pub edits: Vec<AgentLabelPair>,
    /// Precomputed `changes(added, removed)` keyed by `"<added>:<removed>"`.
    #[prop(default)]
    pub changes: Vec<AgentLabelPair>,
    /// Precomputed `exit(code)` keyed by integer `code`.
    #[prop(default)]
    pub exit: Vec<AgentLabelPair>,
    /// Precomputed `earlier_lines(n)`.
    #[prop(default)]
    pub earlier_lines: Vec<AgentLabelPair>,
    /// Precomputed `all_lines(n)`.
    #[prop(default)]
    pub all_lines: Vec<AgentLabelPair>,
    /// Precomputed `steerClamp.lines(n)`.
    #[prop(default)]
    pub steer_lines: Vec<AgentLabelPair>,
    /// Precomputed `steerClamp.words(n)`.
    #[prop(default)]
    pub steer_words: Vec<AgentLabelPair>,
}

fn pair_map(pairs: &[AgentLabelPair]) -> HashMap<SharedString, SharedString> {
    pairs
        .iter()
        .map(|p| (p.key.clone(), p.value.clone()))
        .collect()
}

fn override_n(base: Words1, pairs: &[AgentLabelPair]) -> Words1 {
    if pairs.is_empty() {
        return base;
    }
    let map = pair_map(pairs);
    Func(Rc::new(move |n: f64| {
        let key: SharedString = format!("{}", n as i64).into();
        map.get(&key).cloned().unwrap_or_else(|| (base)(n))
    }))
}

fn override_opt(base: WordsOpt, pairs: &[AgentLabelPair]) -> WordsOpt {
    if pairs.is_empty() {
        return base;
    }
    let map = pair_map(pairs);
    Func(Rc::new(move |d: Option<SharedString>| {
        let key = d.clone().unwrap_or_default();
        map.get(&key).cloned().unwrap_or_else(|| (base)(d))
    }))
}

impl AgentTurnLabelOverrides {
    /// Applies any non-empty overrides onto `base`.
    pub fn apply(&self, mut base: AgentTurnLabels) -> AgentTurnLabels {
        if let Some(ref s) = self.reconnecting {
            let s = s.clone();
            base.reconnecting = Func(Rc::new(move |_, _| s.clone()));
        }
        base.worked = override_opt(base.worked, &self.worked);
        base.failed = override_opt(base.failed, &self.failed);
        base.stopped = override_opt(base.stopped, &self.stopped);
        base.elapsed = override_n(base.elapsed, &self.elapsed);
        base.thought = override_opt(base.thought, &self.thought);
        if !self.verb.is_empty() {
            let map = pair_map(&self.verb);
            let orig = base.verb;
            base.verb = Func(Rc::new(move |kind: ToolKind, state: StepState| {
                let key: SharedString = format!("{}:{}", kind.as_str(), state.as_str()).into();
                map.get(&key)
                    .cloned()
                    .unwrap_or_else(|| (orig)(kind, state))
            }));
        }
        base.files = override_n(base.files, &self.files);
        base.other_actions = override_n(base.other_actions, &self.other_actions);
        if !self.summary.is_empty() {
            let map = pair_map(&self.summary);
            let orig = base.summary;
            base.summary = Func(Rc::new(
                move |count: WorkCount, kinds: &[SharedString], others: &str| {
                    let ks = kinds
                        .iter()
                        .map(|k| k.as_str())
                        .collect::<Vec<_>>()
                        .join("\x1f");
                    let key: SharedString = format!(
                        "{},{},{},{},{},{}|{}|{}",
                        count.read,
                        count.searched,
                        count.listed,
                        count.edited,
                        count.ran,
                        count.other,
                        ks,
                        others
                    )
                    .into();
                    map.get(&key)
                        .cloned()
                        .unwrap_or_else(|| (orig)(count, kinds, others))
                },
            ));
        }
        if !self.looked.is_empty() {
            let map = pair_map(&self.looked);
            let orig = base.looked;
            base.looked = Func(Rc::new(move |count: WorkCount| {
                let key: SharedString =
                    format!("{},{},{}", count.read, count.searched, count.listed).into();
                map.get(&key).cloned().unwrap_or_else(|| (orig)(count))
            }));
        }
        base.steps = override_n(base.steps, &self.steps);
        base.failures = override_n(base.failures, &self.failures);
        base.edits = override_n(base.edits, &self.edits);
        if !self.changes.is_empty() {
            let map = pair_map(&self.changes);
            let orig = base.changes;
            base.changes = Func(Rc::new(move |a: f64, r: f64| {
                let key: SharedString = format!("{}:{}", a as i64, r as i64).into();
                map.get(&key).cloned().unwrap_or_else(|| (orig)(a, r))
            }));
        }
        base.exit = override_n(base.exit, &self.exit);
        base.earlier_lines = override_n(base.earlier_lines, &self.earlier_lines);
        base.all_lines = override_n(base.all_lines, &self.all_lines);
        base.steer_lines = override_n(base.steer_lines, &self.steer_lines);
        base.steer_words = override_n(base.steer_words, &self.steer_words);
        base
    }
}

/// agentui's `agentOutputTone` as the TSX library's turn shows it: a
/// passing line faint, an error strong, the rest plain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum OutputTone {
    /// `"strong"`: an error line.
    Strong,
    /// `"plain"`: a plain line.
    #[default]
    Plain,
    /// `"faint"`: a passing line.
    Faint,
}

/// The tone of a line of output.
pub fn output_tone(line: &str) -> OutputTone {
    static FAINT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:[✓✔√]|PASS\b|ok\b|Tests?\b|Test Files\b|Found \d|Done\b|Duration\b|Time:)")
            .unwrap()
    });
    static STRONG: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:[✗✘×✖]|FAIL\b|fatal:|panic:)").unwrap());
    static ERROR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:error|[A-Z]\w*Error)(?: [A-Z]+\d+)?:|\bERR!").unwrap());
    let text = line.trim();
    if FAINT.is_match(text) {
        OutputTone::Faint
    } else if STRONG.is_match(text) || ERROR.is_match(text) {
        OutputTone::Strong
    } else {
        OutputTone::Plain
    }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// JS's `(^|[^\w])([*_])([^\s](?:.*?[^\s])?)\2(?!\w)` replaced by `$1$3`,
/// globally (a backreference and a lookahead, which `regex` lacks).
fn strip_emphasis(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let mut out = String::new();
    let mut i = 0;
    // Tries a match whose delimiter is at `d`; the content and the end.
    let at = |d: usize| -> Option<(usize, usize)> {
        let delim = *c.get(d)?;
        if delim != '*' && delim != '_' {
            return None;
        }
        let first = *c.get(d + 1)?;
        if first.is_whitespace() || first == '\n' {
            return None;
        }
        let ok_end =
            |k: usize| c.get(k) == Some(&delim) && c.get(k + 1).is_none_or(|x| !is_word(*x));
        // The optional group first (greedy), its `.*?` as short as can be.
        let mut k = d + 2;
        while k < n {
            if c[k - 1] == '\n' && k - 1 > d + 1 {
                break;
            }
            if !c[k].is_whitespace() && ok_end(k + 1) {
                return Some((k + 1, k + 2));
            }
            if c[k] == '\n' {
                break;
            }
            k += 1;
        }
        ok_end(d + 2).then_some((d + 2, d + 3))
    };
    while i < n {
        let mut matched = None;
        if i == 0
            && let Some((close, end)) = at(0)
        {
            matched = Some((None, 0, close, end));
        }
        if matched.is_none()
            && !is_word(c[i])
            && let Some((close, end)) = at(i + 1)
        {
            matched = Some((Some(c[i]), i + 1, close, end));
        }
        match matched {
            Some((lead, d, close, end)) => {
                if let Some(l) = lead {
                    out.push(l);
                }
                out.extend(&c[d + 1..close]);
                i = end;
            }
            None => {
                out.push(c[i]);
                i += 1;
            }
        }
    }
    out
}

fn clean_line(line: &str) -> String {
    static LEAD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:(?:>+\s*)|(?:#{1,6}\s+)|(?:(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s*)?))+")
            .unwrap()
    });
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"!?\[([^\]]*)\]\([^)]*\)").unwrap());
    static AUTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<(https?://[^>]+)>").unwrap());
    static TICKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`+").unwrap());
    static STRONG: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\*\*(.+?)\*\*|__(.+?)__|~~(.+?)~~").unwrap());
    static MARKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*|__|~~").unwrap());
    let s = line.trim_start();
    let s = LEAD.replace(s, "");
    let s = LINK.replace_all(&s, "$1");
    let s = AUTO.replace_all(&s, "$1");
    let s = TICKS.replace_all(&s, "");
    let s = STRONG.replace_all(&s, |m: &regex::Captures| {
        m.get(1)
            .or(m.get(2))
            .or(m.get(3))
            .map_or(String::new(), |g| g.as_str().to_string())
    });
    let s = strip_emphasis(&s);
    MARKS.replace_all(&s, "").into_owned()
}

fn clean(text: &str) -> String {
    let joined = text
        .split('\n')
        .map(clean_line)
        .collect::<Vec<_>>()
        .join(" ");
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A thought's newest line: its last bold heading, else its last
/// paragraph's first sentence, Markdown taken off.
pub fn thought_line(text: &str) -> String {
    static HEADING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^\s*(?:\*\*([^*\n]+)\*\*|__([^_\n]+)__)\s*$").unwrap());
    static PARAGRAPH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n\s*\n").unwrap());
    if let Some(h) = HEADING.captures_iter(text).last() {
        return clean(h.get(1).or(h.get(2)).map_or("", |g| g.as_str()));
    }
    let paragraphs: Vec<&str> = PARAGRAPH.split(text).collect();
    for paragraph in paragraphs.into_iter().rev() {
        let cleaned = clean(paragraph);
        if cleaned.is_empty() {
            continue;
        }
        return first_sentence(&cleaned).unwrap_or(cleaned);
    }
    String::new()
}

/// JS's `^.+?[.?!…]["'”’\])}]?(?=\s|$)`.
fn first_sentence(s: &str) -> Option<String> {
    let c: Vec<char> = s.chars().collect();
    let ends = |k: usize| c.get(k).is_none_or(|x| x.is_whitespace());
    for j in 1..c.len() {
        if !matches!(c[j], '.' | '?' | '!' | '…') {
            continue;
        }
        if c.get(j + 1).is_some_and(|x| "\"'”’])}".contains(*x)) && ends(j + 2) {
            return Some(c[..j + 2].iter().collect());
        }
        if ends(j + 1) {
            return Some(c[..j + 1].iter().collect());
        }
    }
    None
}

/// The folds to open so that part `part` shows: the work (or a steer's
/// continued work), its run, its exploration, its merged edit; an
/// attempt's and its own inside it. None for an answer after the work or
/// a steer.
pub fn agent_turn_folds(turn_id: &str, parts: &[AgentTurnPart], part: &str) -> Vec<SharedString> {
    let top: Vec<&AgentTurnPart> = parts.iter().filter(|p| p.attempt.is_none()).collect();
    folds_in(turn_id, &top, parts, part)
}

fn folds_in(
    turn_id: &str,
    parts: &[&AgentTurnPart],
    all: &[AgentTurnPart],
    part: &str,
) -> Vec<SharedString> {
    let mut groups: Vec<(SharedString, Vec<AgentTurnPart>)> =
        vec![(format!("{turn_id}:work").into(), Vec::new())];
    for item in parts {
        if item.kind_of == AgentPartType::Steer {
            if item.id == part {
                return Vec::new();
            }
            groups.push((format!("{}:continued", item.id).into(), Vec::new()));
        } else {
            groups.last_mut().expect("a group").1.push((*item).clone());
        }
    }
    for (key, section) in &groups {
        let Some(at) = section.iter().position(|p| p.id == part) else {
            let attempt = section.iter().find(|p| {
                p.kind_of == AgentPartType::Superseded
                    && all
                        .iter()
                        .any(|q| q.attempt.as_ref() == Some(&p.id) && q.id == part)
            });
            if let Some(a) = attempt {
                let inner: Vec<&AgentTurnPart> = all
                    .iter()
                    .filter(|q| q.attempt.as_ref() == Some(&a.id))
                    .collect();
                let mut keys = vec![key.clone(), a.id.clone()];
                keys.extend(folds_in(&a.id, &inner, all, part));
                return keys;
            }
            continue;
        };
        let last_work = section
            .iter()
            .rposition(|p| !matches!(p.kind_of, AgentPartType::Content | AgentPartType::Event));
        if last_work.is_none_or(|l| at > l) {
            return Vec::new();
        }
        let mut keys = vec![key.clone()];
        if let Some(run) = turn_runs(section)
            .into_iter()
            .find(|r| r.parts.contains(&at))
            && run.parts.len() > 1
            && !keep_step(&section[at])
        {
            keys.push(run.key);
        }
        if let Some(e) = turn_explorations(section)
            .into_iter()
            .find(|e| e.parts.contains(&at))
        {
            keys.push(e.key);
        }
        let target = edit_target(section, part);
        if target != part {
            keys.push(target);
        }
        return keys;
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(id: &str, kind: &str, status: AgentPartStatus) -> AgentTurnPart {
        AgentTurnPart {
            id: id.to_string().into(),
            kind: Some(kind.to_string().into()),
            status: Some(status),
            ..Default::default()
        }
    }

    #[test]
    fn thought_lines_as_the_tsx_library() {
        let cases = [
            ("**Old**\n\n__New `heading`__", "New heading"),
            (
                "Old thought.\n\nNewest thought! More detail.",
                "Newest thought!",
            ),
            (
                "Read [the docs](https://example.com) and ![diagram](image.png). Then test.",
                "Read the docs and diagram.",
            ),
            (
                "Read `vite.config.ts` first. Then test.",
                "Read vite.config.ts first.",
            ),
            ("> - **Bold** item", "Bold item"),
            ("**Two** bold **words**", "Two bold words"),
            ("> > 1) [x] ~~Done~~ item", "Done item"),
            ("## Step two", "Step two"),
            (
                "Keep snake_case_name and a * b",
                "Keep snake_case_name and a * b",
            ),
            ("*Emphasis* and _more_", "Emphasis and more"),
            ("**Plann", "Plann"),
            ("Previous thought.\n\n- ", "Previous thought."),
            ("Previous thought.\n\n**", "Previous thought."),
            ("…so the test fails. Then", "…so the test fails."),
            ("She said \"Done!\" Then left.", "She said \"Done!\""),
            ("Normal sentence? Another one.", "Normal sentence?"),
            (
                "See <https://example.com/docs>",
                "See https://example.com/docs",
            ),
            ("", ""),
            (" \n\t", ""),
        ];
        for (input, output) in cases {
            assert_eq!(thought_line(input), output, "{input:?}");
        }
    }

    #[test]
    fn runs_summaries_and_failures() {
        let labels = AgentTurnLabels::default();
        let mut cmd = tool("c", "command", AgentPartStatus::Done);
        cmd.command = Some("node check.js".into());
        let mut read = tool("r", "read", AgentPartStatus::Done);
        read.path = Some("src/app.ts".into());
        let mut again = read.clone();
        again.id = "r2".into();
        let mut edit = tool("e", "edit", AgentPartStatus::Done);
        edit.path = Some("src/app.ts".into());
        let parts = [
            read,
            again,
            edit,
            cmd,
            tool("a1", "agent", AgentPartStatus::Done),
            tool("a2", "agent", AgentPartStatus::Done),
            tool("o", "other", AgentPartStatus::Done),
        ];
        let refs: Vec<&AgentTurnPart> = parts.iter().collect();
        let kinds = [AgentKindWords {
            kind: "agent".into(),
            words: vec![
                "explored with 1 agent".into(),
                "explored with 2 agents".into(),
            ],
        }];
        assert_eq!(
            summarize_run(&refs, &labels, &kinds),
            "Explored 1 file, edited 1, ran a command and 3 other actions"
        );
        assert_eq!(turn_runs(&parts).len(), 1);
        assert_eq!(turn_explorations(&parts)[0].count.read, 1);
        let mut failed = tool("f", "command", AgentPartStatus::Error);
        failed.command = Some(" node check.js ".into());
        let mut retried = failed.clone();
        retried.id = "g".into();
        retried.status = Some(AgentPartStatus::Done);
        assert!(unresolved_failures(&[failed.clone()]).contains("f"));
        assert!(unresolved_failures(&[failed, retried]).is_empty());
    }

    #[test]
    fn titles_and_folds() {
        let labels = AgentTurnLabels::default();
        let mut c = tool("t", "command", AgentPartStatus::Running);
        c.command = Some("acme test".into());
        assert_eq!(tool_title(&c, &labels, false), "Running acme test");
        assert_eq!(
            tool_title(&c, &labels, true),
            "Stopped while running acme test"
        );
        let mut r = tool("r", "read", AgentPartStatus::Done);
        r.path = Some("src/app.ts".into());
        assert_eq!(tool_title(&r, &labels, false), "Read app.ts");
        let parts = vec![
            tool("first", "read", AgentPartStatus::Done),
            AgentTurnPart {
                id: "note".into(),
                kind_of: AgentPartType::Content,
                ..Default::default()
            },
            tool("next", "edit", AgentPartStatus::Done),
            AgentTurnPart {
                id: "steer".into(),
                kind_of: AgentPartType::Steer,
                ..Default::default()
            },
            tool("continued", "read", AgentPartStatus::Done),
            AgentTurnPart {
                id: "answer".into(),
                kind_of: AgentPartType::Content,
                ..Default::default()
            },
        ];
        assert_eq!(
            agent_turn_folds("search-turn", &parts, "note"),
            ["search-turn:work"]
        );
        assert_eq!(
            agent_turn_folds("search-turn", &parts, "continued"),
            ["steer:continued"]
        );
        assert!(agent_turn_folds("search-turn", &parts, "steer").is_empty());
        assert!(agent_turn_folds("search-turn", &parts, "answer").is_empty());
    }
}

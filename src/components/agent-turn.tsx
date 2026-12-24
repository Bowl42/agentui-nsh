import { editTarget } from "../internal/turn-edits";

import { turnExplorations } from "../internal/turn-exploration";

import { type JSX } from "nsh";

import type { DiffFile } from "./diff-block";

import { type AgentEventData, type AgentEventLabels } from "./agent-event";

import { type ClampLabels } from "./clamp";

export type AgentReasoning = {
  type: "reasoning";
  id: string;
  /** Streamed as it comes; its newest line is shown while it runs. */
  text: string;
  status: "running" | "done";
  /** How long it took, as the app words it ("12s"). */
  duration?: string;
};

export type AgentToolKind = "read" | "search" | "list" | "edit" | "write" | "command";

export type AgentToolCall = {
  type: "tool";
  id: string;
  /** "waiting": for the reader, e.g. a permission. */
  status: "running" | "waiting" | "done" | "error";
  /**
   * What it does: one of `AgentToolKind`, which the turn words, or the
   * app's own (a subagent's "agent", "web"), counted by `kinds`.
   */
  kind?: AgentToolKind | (string & {});
  /** A shell command, as the agent typed it: shown whole when opened. */
  command?: string;
  /** The agent's own words for what it does ("Type-check the app"). */
  description?: string;
  /** The file it read, edited or wrote; the folder it listed. */
  path?: string;
  /** What it searched for. */
  pattern?: string;
  /** The lines an edit or a write added and removed. */
  added?: number;
  removed?: number;
  /** An edit's or a write's change, as unified text or shared parsed files. */
  diff?: string | readonly DiffFile[];
  /** What a command wrote: its last lines are shown when opened. */
  output?: string;
  /**
   * The source cut its output: "start" when what is given is its end
   * (a tail kept), "end" when it is its start (a head kept). A line says so
   * where the cut was.
   */
  outputTruncated?: "start" | "end" | undefined;
  /** Its output is being fetched, as from a history without it. */
  outputLoading?: boolean;
  /** A command's exit code: "Exit 2" at its line's end if it failed. */
  exitCode?: number;
  /**
   * Its icon, in place of its kind's (a book for a read, a terminal for a
   * command); without either, a wrench. A spinner while it runs, a shield
   * while it waits for the reader.
   */
  icon?: JSX.Element;
  /**
   * Its words, in place of those the turn gives its kind: a subagent's
   * "Exploring the build scripts". What it acted on may be an
   * `AgentTurnTarget`.
   */
  title?: JSX.Element;
  /** How long it took, as the app words it ("0.2s"): on hover. */
  duration?: string;
  /**
   * What came of it, at the line's end, in place of the turn's ("Exit 1",
   * "+2 −2"): a subagent's "3 steps".
   */
  outcome?: JSX.Element;
  /**
   * What it is at now, a line under its words while it is closed: a
   * subagent's step ("Reading scripts/build.ts"). It shimmers while the
   * call runs.
   */
  progress?: JSX.Element;
  /**
   * Shown when it is opened, in place of the turn's (its command and
   * output, its diff): a subagent's `AgentTurn`, which shows its parts
   * under the call's words.
   */
  /** Defer nested native turns with a function so they acquire the detail context when opened. */
  details?: JSX.Element;
  /**
   * What it viewed or made for the reader to see, e.g. a `MediaGallery`
   * of the screenshots it took: under its line, opened or not, and kept
   * in sight after its run's line (or the work's title) while those are
   * folded.
   */
  /** Use a deferred MediaGallery for intrinsic retained-card sizing against the turn column. */
  media?: JSX.Element;
  /** Native media slots cannot be inspected: mark one image explicitly; collections and video use a full row. */
  mediaLayout?: "image" | "row";
};

export type AgentContent = {
  type: "content";
  id: string;
  /** The app renders it, e.g. Markdown, a `MediaGallery`. */
  content: JSX.Element;
};

export type AgentDecision = {
  type: "decision";
  id: string;
  /** In the app's words: "Allowed git push origin main", "Denied rm -rf dist". */
  title: JSX.Element;
  /** Before its words: a shield, a "?". */
  icon: JSX.Element;
  /** At the line's end: "Once · by you". */
  meta?: JSX.Element;
  /** Shown when it is opened: the request as it was. */
  details?: JSX.Element;
};

export type AgentStep = AgentReasoning | AgentToolCall | AgentDecision;

export type AgentSteer = {
  type: "steer";
  id: string;
  /** Their words, as the app renders them. */
  content: JSX.Element;
  /** When it was sent (ms since the epoch): the work after it counts from it. */
  startedAt?: number | undefined;
  /**
   * How long the agent worked after it, as the app words it from its own
   * timestamps ("40s"): the work after it is "Worked for 40s" once over.
   */
  duration?: string | undefined;
  /**
   * The first steer's: how long the agent worked before it, from the
   * turn's start ("2m 10s"): the work before it is "Worked for 2m 10s".
   */
  before?: string | undefined;
};

export type AgentSuperseded = {
  type: "superseded";
  id: string;
  /** Its parts, as a turn's (runs, what it said). */
  parts: AgentTurnPart[];
  /**
   * Why, in the app's words, after its line's title; without it,
   * `labels.cutOffBySteer` when a steer comes right after it, else nothing.
   */
  reason?: JSX.Element;
  /** Its parts are not here yet: as the turn's `steps`. */
  steps?: "deferred" | "loading" | "error" | undefined;
  /** Loads its parts: called when it is opened while "deferred", and by Retry. */
  onLoadSteps?: () => void;
};

export type AgentTurnEvent = AgentEventData & {
  type: "event";
  id: string;
  /** Its own words, over the turn's (`labels.event`). */
  labels?: Partial<AgentEventLabels> | undefined;
};

export type AgentTurnPart = AgentStep | AgentContent | AgentSteer | AgentSuperseded | AgentTurnEvent;

export type AgentWorkCount = {
  /** Files read. */
  read: number;
  /** Searches and listings. */
  searched: number;
  listed: number;
  /** Files edited or written. */
  edited: number;
  /** Commands run (not those read as reads, searches or edits). */
  ran: number;
  /** Calls of no kind the turn knows or `kinds` names. */
  other: number;
};

export type AgentStepState = "done" | "running" | "waiting" | "stopped";

export type AgentTurnLabels = {
  /**
   * Before a steer's words, for screen readers, and the bar over a long
   * one opened and scrolled past its start: "You".
   */
  steer: string;
  /** A long steer's fold: "Show all", "Show less", "N lines". */
  steerClamp: Partial<ClampLabels>;
  /** A superseded attempt's line: "Superseded attempt". */
  superseded: string;
  /** After it, when a steer comes right after it: "Cut off by a steer". */
  cutOffBySteer: string;
  /**
   * An event part's words (an `AgentEvent`'s): its kinds' sources and
   * "Failed", "Stopped".
   */
  event: Partial<AgentEventLabels>;
  /**
   * Its title while it runs, then how long it has run (from `startedAt`,
   * else the turn's `duration`) and the app's `metrics`.
   */
  working: string;
  /** Its link to the agent lost, trying again: "Reconnecting 2/5". */
  reconnecting: (attempt: number, attempts: number | undefined) => string;
  /** Its link to the agent lost, no longer trying. */
  offline: string;
  /** Its title once over, with the turn's `duration` if it has one. */
  worked: (duration: string | undefined) => string;
  failed: (duration: string | undefined) => string;
  stopped: (duration: string | undefined) => string;
  /** Its title while it thinks, in place of `working`. */
  thinking: string;
  /**
   * How long it has run, in its title while it runs (from `startedAt`):
   * "12s", "1m 05s".
   */
  elapsed: (seconds: number) => string;
  /** A thought's line, once it is over: "Thought for 12s". */
  thought: (duration: string | undefined) => string;
  /**
   * A kind's verb, before what it acted on: "Read", "Reading", "Wants to
   * run", "Stopped while running".
   */
  verb: (kind: AgentToolKind, state: AgentStepState) => string;
  /** After a verb, for several files: "3 files" ("Read 3 files"). */
  files: (files: number) => string;
  /** After a command's verb, for one the agent did not describe. */
  script: string;
  /** A call of the app's kind with no title or description. */
  tool: string;
  /**
   * A run's line, what its calls did: "Explored 6 files, edited 4, ran
   * 4 commands"; `kinds` is what the app's kinds say ("explored with 3
   * agents"). Past three groups, `count` and `kinds` keep three, dropped
   * in this order of priority: other tools, the app's kinds (the last
   * seen first), reads with searches and listings, commands, edits;
   * `others` is then `otherActions` of what the rest did ("6 other
   * actions"), else "". Empty if it did nothing to tell.
   */
  summary: (count: AgentWorkCount, kinds: string[], others: string) => string;
  /** What a run's line leaves out, at its end: "6 other actions". */
  otherActions: (actions: number) => string;
  /** The line over reads, searches and listings in a row: "Read 6 files, searched 3 times". */
  looked: (count: AgentWorkCount) => string;
  /** A run's line where its calls say nothing: "4 steps". */
  steps: (steps: number) => string;
  /** At a run's line's end: "1 failed" (on a phone, the number alone). */
  failures: (calls: number) => string;
  /** A file's edits, merged: "4 edits". */
  edits: (edits: number) => string;
  /** What an edit added and removed: "+38 −12". */
  changes: (added: number, removed: number) => string;
  /** A failed command's end: "Exit 2". */
  exit: (code: number) => string;
  /** A failed call's end with nothing more to say. */
  error: string;
  /** A waiting call's end. */
  waiting: string;
  /** Under a command's last lines: "Show 2 earlier lines". */
  earlierLines: (lines: number) => string;
  /** Under a diff cut short: "Show all 50 lines". */
  allLines: (lines: number) => string;
  /** Where the source cut the start of its output. */
  outputTruncatedStart: string;
  /** Where the source cut the end of its output. */
  outputTruncatedEnd: string;
  /** A finished command printed nothing. */
  noOutput: string;
  /** Its output is being fetched. */
  loadingOutput: string;
  /** Its steps are being fetched. */
  loadingSteps: string;
  /** Its steps could not be loaded. */
  stepsFailed: string;
  /** Tries to load its steps again. */
  retry: string;
  copy: string;
  copied: string;
  /** The button that opens a call in the app's view (`onExpand`). */
  expand: string;
  /** Over what a subagent handed back (`AgentTurnResult`). */
  result: string;
};

export type AgentOutputTone = "strong" | "plain" | "faint";

export function thoughtLine(text: string): string {
  const clean = (text: string) =>
    text
      .split("\n")
      .map((line) =>
        line
          .trimStart()
          .replace(/^(?:(?:>+\s*)|(?:#{1,6}\s+)|(?:(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s*)?))+/g, "")
          .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
          .replace(/<(https?:\/\/[^>]+)>/g, "$1")
          .replace(/`+/g, "")
          .replace(/\*\*(.+?)\*\*|__(.+?)__|~~(.+?)~~/g, (_, a, b, c) => a ?? b ?? c)
          .replace(/(^|[^\w])([*_])([^\s](?:.*?[^\s])?)\2(?!\w)/g, "$1$3")
          .replace(/\*\*|__|~~/g, ""),
      )
      .join(" ")
      .replace(/\s+/g, " ")
      .trim();
  const headings = [...text.matchAll(/^\s*(?:\*\*([^*\n]+)\*\*|__([^_\n]+)__)\s*$/gm)];
  const heading = headings.at(-1);
  if (heading) return clean(heading[1] ?? heading[2] ?? "");
  for (const paragraph of text.split(/\n\s*\n/).reverse()) {
    const cleaned = clean(paragraph);
    if (!cleaned) continue;
    return cleaned.match(/^.+?[.?!…]["'”’\])}]?(?=\s|$)/)?.[0] ?? cleaned;
  }
  return "";
}

export type AgentTurnHandle = {
  setFold(key: string, open: boolean): void;
  /** Opens containing folds and reveals a mounted match inside native Scroll ancestors. */
  revealPart(id: string): boolean;
};

export type AgentTurnProps = {
  ref?: (handle: AgentTurnHandle) => void;
  defaultFolds?: Record<string, boolean>;
  onFoldsChange?: (folds: Record<string, boolean>) => void;
  /** Lists own their scroll position; the host can scroll to the containing message here. */
  onRevealPart?: (id: string) => void;
  id: string;
  status: "running" | "done" | "error" | "stopped";
  parts: readonly AgentTurnPart[];
  duration?: string;
  startedAt?: number;
  metrics?: JSX.Element;
  steps?: "deferred" | "loading" | "error";
  onLoadSteps?: () => void;
  connection?: { attempt: number; attempts?: number } | "offline";
  kinds?: Record<string, (calls: number) => string>;
  outputTone?: (line: string, call: AgentToolCall) => AgentOutputTone;
  onExpand?: (call: AgentToolCall) => void;
  labels?: Partial<AgentTurnLabels>;
  class?: string;
  testID?: string;
  /** Host captures before layout changes and restores after automatic or explicit folds. */
  onBeforeFold?: () => void | Promise<void>;
  onAfterFold?: () => void;
};

export declare function AgentTurnStep(props: {
  part: AgentToolCall;
  labels?: Partial<AgentTurnLabels>;
}): import("nsh").JSX.Element;

export declare function AgentTurnTarget(props: { children?: JSX.Element; class?: string }): import("nsh").JSX.Element;

export declare function AgentTurnResult(props: {
  children?: JSX.Element;
  label?: JSX.Element;
  lines?: number | false;
  clampLabels?: Partial<ClampLabels>;
  class?: string;
}): import("nsh").JSX.Element;

function turnRuns(parts: readonly AgentTurnPart[]) {
  const runs: { key: string; parts: AgentStep[] }[] = [];
  let current: { key: string; parts: AgentStep[] } | undefined;
  for (const part of parts) {
    if (part.type !== "tool" && part.type !== "reasoning" && part.type !== "decision") {
      current = undefined;
      continue;
    }
    if (!current) {
      current = { key: `${part.id}:run`, parts: [] };
      runs.push(current);
    }
    current.parts.push(part);
  }
  return runs;
}

function keepStep(part: AgentTurnPart) {
  return (
    part.type === "decision" ||
    (part.type === "tool" && (part.status === "running" || part.status === "waiting" || part.status === "error")) ||
    (part.type === "reasoning" && part.status === "running")
  );
}

function containsPart(parts: readonly AgentTurnPart[], id: string): boolean {
  return parts.some((part) => part.id === id || (part.type === "superseded" && containsPart(part.parts, id)));
}

export function agentTurnFolds(
  turn: { id: string; status?: string; parts: readonly AgentTurnPart[] },
  part: string,
): string[] {
  let group = `${turn.id}:work`;
  let segment: AgentTurnPart[] = [];
  const groups: { key: string; parts: AgentTurnPart[] }[] = [{ key: group, parts: segment }];
  for (const item of turn.parts) {
    if (item.type === "steer") {
      if (item.id === part) return [];
      group = `${item.id}:continued`;
      segment = [];
      groups.push({ key: group, parts: segment });
    } else segment.push(item);
  }
  for (const section of groups) {
    const at = section.parts.findIndex((item) => item.id === part);
    if (at < 0) {
      const attempt = section.parts.find((item) => item.type === "superseded" && containsPart(item.parts, part));
      if (attempt?.type === "superseded")
        return [
          section.key,
          attempt.id,
          ...agentTurnFolds({ id: attempt.id, status: "done", parts: attempt.parts }, part),
        ];
      continue;
    }
    const lastWork = section.parts.findLastIndex((item) => item.type !== "content" && item.type !== "event");
    if (at > lastWork) return [];
    const run = turnRuns(section.parts).find((entry) => entry.parts.some((item) => item.id === part));
    const exploration = turnExplorations(section.parts).find((group) => group.parts.some((entry) => entry.id === part));
    return [
      section.key,
      ...(run && run.parts.length > 1 && !keepStep(section.parts[at]!) ? [run.key] : []),
      ...(exploration ? [exploration.key] : []),
      ...(editTarget(section.parts, part) !== part ? [editTarget(section.parts, part)] : []),
    ];
  }
  return [];
}

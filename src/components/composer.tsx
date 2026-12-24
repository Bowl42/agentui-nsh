import { type ComposerToolbarLayout } from "../internal/composer-toolbar";

export type { ComposerToolbarLayout };
export type { ComposerMessageProps } from "../internal/composer-message";

import { type JSX, type ViewRef, type ViewProps } from "nsh";

import { type IconName } from "../ui/icon";

import type { Markdown } from "./markdown";

import type { VoiceMode } from "./voice-mode";

import { type AttachmentLabels } from "../ui/attachment";

export type ComposerSecret = { text: string; name: string };

export type ComposerStatus = "ready" | "running" | "stopping";

export type ComposerAttachment = {
  type: "attachment";
  id: string;
  name: string;
  detail?: string;
  /** Local or application-owned image address for a row thumbnail. */
  preview?: string;
  mediaType?: string;
  /** Fraction uploaded, between zero and one. */
  progress?: number | null;
  /** Caller-owned upload lifecycle; busy titles shimmer without moving the row. */
  state?: "idle" | "uploading" | "processing" | "error" | "done";
};

export type ComposerMention = { type: "mention"; id: string; label: string; trigger: string };

export type ComposerSuggestion = ComposerMention & {
  /** Quieter trailing metadata, such as command cost or context percentage. */
  detail?: string;
  execute?: () => void;
  /**
   * Child choices; opening a group leaves the trigger and caret in place.
   * Re-read from `suggestions` by id while open, so children may arrive later.
   */
  opens?: ComposerSuggestion[];
  /** Before its label, muted. */
  icon?: IconName;
  /** A line under its label: what a command does. */
  description?: string;
  /** A heading over a run of items of one kind: "Files", "Agents". */
  group?: string;
};

export type ComposerLink = {
  type: "link";
  url: string;
  title?: string;
  /** Application metadata retained when the link is submitted. */
  detail?: string;
  preview?: boolean;
  /** App-provided page excerpt and timestamp for the link card. */
  description?: string;
  fetched?: string;
  kind?: string;
  image?: string;
  icon?: string;
  /** Pending application resolution; removed on completion. */
  state?: "resolving";
};

export type ComposerQuote = { type: "quote"; text: string; source?: string };

export type ComposerValue = (string | ComposerAttachment | ComposerMention | ComposerLink | ComposerQuote)[];

export type ComposerLabels = {
  uploading: string;
  resolvingLink: string;
  showAsUrl: string;
  fetched: (time: string) => string;
  secret: string;
  secretDetail: string;
  keepSecret: string;
  saveSecret: (name: string) => string;
  expand: string;
  collapse: string;
  draft: string;
  write: string;
  preview: string;
  words: (count: number) => string;
  message: string;
  history: (position: number, count: number) => string;
  suggestions: string;
  suggestionsLoading: string;
  suggestionsFailed: string;
  suggestionsEmpty: string;
  suggestionsCount: (count: number) => string;
  pastedFile: string;
  fileTypes: string;
  filePickerFailed: string;
  pasteAs: string;
  pasteLink: string;
  pastePlain: string;
  pastePreview: string;
  chipOpen: string;
  chipRemove: string;
  chipRetry: string;
  chipSelected: (name: string, detail: string) => string;
  suggestionBack: (label: string) => string;
  /** The suggestion list's footer keys: ↑↓ move, ↵ insert, esc close (← back in an opened list). */
  suggestionHints: { move: string; insert: string; close: string; back: string };
  submit: string;
  stop: string;
  attach: string;
  tools: string;
  upload: string;
  queue: string;
  steer: string;
  update: string;
  cancel: string;
  editing: string;
  moreAttachments: (count: number) => string;
  removeItem: (name: string) => string;
  retryItem: (name: string) => string;
  retry: string;
  followUpHint: (action: string, modifier: string, alternative: string) => string;
};

export type ComposerTool = {
  id: string;
  /** Leading sheet-row glyph, shared with its toolbar control. */
  icon?: IconName;
  label: string;
  /** The sheet's current setting, supplied by the caller. */
  value?: string;
  onPress?: () => void;
  /** A real picker rendered in the sheet instead of the default action row. */
  content?: JSX.Element;
  disabled?: boolean;
};

export type ComposerActions = {
  /** Inserts caller-supplied draft parts at the retained editor selection and returns focus. */
  insert: (value: ComposerValue) => void;
  focus: () => void;
  /** Opens the same caller-owned file picker as Attach, respecting disabled and maxFiles. */
  pickFiles: () => void;
  /** UTF-16 range in the plain editor; absent in rich mode. */
  setSelection?: (start: number, end?: number) => void;
};

export type ComposerVoiceInput = {
  /** The application starts its recorder; no audio is captured by this component. */
  onStart: () => void | Promise<void>;
  /** Finishes transcription; rejection retains the take for Retry. */
  onFinish: () => string | void | Promise<string | void>;
  onCancel?: () => void;
  /** Settled and interim words supplied by the application's recognizer. */
  transcript?: string;
  /** Show recognizer words in a read-only copy at the saved caret. */
  live?: boolean;
  interim?: string;
  /** The caller has already opened its microphone and can record immediately. */
  ready?: boolean;
  /** Caller-enumerated devices; an empty id selects the system default. */
  inputs?: { id: string; label: string }[];
  input?: string;
  onInputChange?: (id: string) => void;
  /** Refresh device names each time the chooser opens. */
  onInputsOpen?: () => void;
  /** Normalized live microphone level for the held take waveform. */
  level?: number;
  /** Optional caller clock, in seconds; otherwise elapsed recording time is used. */
  duration?: number;
  /** Automatically finishes at this many seconds; a held take submits. */
  maxDuration?: number;
  /** Send a completed microphone hold immediately; taps still finish into the draft. */
  submitOnFinish?: "hold";
  labels?: Partial<{
    start: string;
    starting: string;
    startingDescription: string;
    ready: string;
    secondsLeft: (seconds: number) => string;
    chooseInput: string;
    defaultInput: string;
    unnamedInput: (index: number) => string;
    recording: string;
    recordingStatus: string;
    done: string;
    cancel: string;
    retry: string;
    unavailable: string;
    denied: string;
    missing: string;
    dismiss: string;
    failed: string;
    cancelHeld: string;
    releaseToSend: string;
    releaseToCancel: string;
    releaseToEdit: string;
    edit: string;
  }>;
};

export type ComposerDrop = Parameters<NonNullable<ViewProps["onFileDrop"]>>[0];

export type ComposerProps = {
  value: ComposerValue;
  onValueChange: (value: ComposerValue) => void;
  onSubmit: (
    value: ComposerValue,
    options: { interrupt: boolean; followUp: "send" | "queue" | "steer"; talk: boolean },
  ) => void;
  status?: ComposerStatus;
  onStop?: () => void;
  disabled?: boolean;
  /** Prevents sending while the draft remains editable, e.g. pending uploads. */
  submitDisabled?: boolean;
  submitReason?: string;
  error?: string;
  /** Retries the failed submission without clearing the retained draft. */
  onRetry?: () => void;
  placeholder?: string;
  /** Previously sent messages, newest first; Up recalls from an empty editor. */
  history?: readonly ComposerValue[];
  /** Native rich text with ordered mention atoms; plain Textarea remains the default. */
  rich?: boolean;
  /** Rich mode can keep files as native atoms at their original text positions. */
  attachmentPlacement?: "row" | "inline";
  /** Opt-in compact overflow chips or image tiles; omitted retains the simple attachment rows. */
  attachmentVariant?: "chip" | "tiles";
  /** The app owns opening files and resolved links. */
  onOpenAttachment?: (attachment: ComposerAttachment) => void;
  onOpenLink?: (link: ComposerLink) => void;
  /** Application glyph for typed link kinds, shared by the inline chip and its card. */
  renderLinkIcon?: (link: ComposerLink) => JSX.Element;
  /** Opens the caller-owned source of a selected quote. */
  onOpenQuote?: (quote: ComposerQuote) => void;
  /** Offers a larger writing area for long drafts; enabled by default. */
  expandable?: boolean;
  /** Caller-owned detection and storage; saving returns replacement draft parts. */
  detectSecret?: (text: string) => ComposerSecret | null;
  onSaveSecret?: (secret: ComposerSecret) => ComposerValue | void;
  /** Optional language-aware word counter when the host lacks Intl.Segmenter. */
  countWords?: (text: string) => number;
  /** Preview renderer options, including heading nesting below the host page. */
  previewProps?: Omit<Parameters<typeof Markdown>[0], "children"> & { headingOffset?: number };
  /** Native rich suggestions for @, #, / and caller-supplied initial triggers. */
  suggestions?: ComposerSuggestion[];
  /** Caller-supplied ending, shown at the rich editor caret and accepted by Tab. */
  completion?: string;
  onCompletionAccepted?: () => void;
  /** Localized list titles by trigger, e.g. @ files and / commands. */
  suggestionTitles?: Record<string, string>;
  /** Active trigger query, or null when the suggestion list closes. */
  onSuggestionQueryChange?: (query: string | null) => void;
  onSuggestionPathChange?: (path: string[]) => void;
  /** Caller-owned asynchronous suggestion search status. */
  suggestionStatus?: "ready" | "loading" | "failed";
  labels?: Partial<ComposerLabels>;
  /** Forces compact layout; omitted measures this composer's width below 448pt. */
  oneLine?: boolean;
  /** Desktop defaults to Enter sending; touch defaults to a newline. */
  submitOnEnter?: boolean;
  /** Allows another message while running. The caller decides queue/steer behavior. */
  followUps?: boolean;
  followUp?: "send" | "queue" | "steer";
  /** Project and execution context above the editor, inside the composer frame. */
  context?: JSX.Element;
  /** Existing tool controls stay mounted when hidden in compact layout. */
  tools?: JSX.Element;
  /** Responsive replacement for tools and pinned; keeps selected controls visible as the row folds. */
  renderToolbar?: (layout: ComposerToolbarLayout) => JSX.Element;
  /** Controls retained on compact mode's second row. */
  pinned?: JSX.Element;
  /** Controls at the toolbar's end, before the options and send buttons (a context meter). */
  trailing?: JSX.Element;
  /** One settings-sheet row per tool; shares state with the caller's mounted controls. */
  toolItems?: ComposerTool[];
  /** Fold toolbar tools into the settings sheet below 448pt, even with oneLine=false. */
  foldTools?: boolean;
  /** Anchor desktop pickers above the composer, or directly above their trigger. */
  popups?: "composer" | "trigger";
  /** Caller reports popups opened from its tool slots to preserve the 150ms in-use rule. */
  popupOpen?: boolean;
  /** Caller owns file selection and adds attachment values; no upload business logic. */
  onAttach?: () => void;
  /** Optional app picker; omitted, nsh Picker opens the system file picker. */
  pickFiles?: () => Promise<File[]>;
  /** Native picker and paste inputs are validated before the app creates attachment values. */
  onAddFiles?: (
    accepted: File[],
    rejected: File[],
    uris?: string[],
  ) => ComposerAttachment[] | Promise<ComposerAttachment[]>;
  /** Comma-separated MIME types, wildcards, or extensions, e.g. image/*,.pdf. */
  accept?: string;
  /** Long pasted text becomes a text file only when the app accepts text files. */
  pasteAsFile?: { minLength: number };
  /** Resolves an entire pasted HTTP address; null or rejection leaves it as text (rich mode). */
  resolveLink?: (url: string) => Promise<ComposerLink | null>;
  /** Reads desktop dropped URLs under the application’s filesystem policy. Web drops already carry File objects. */
  readDroppedFiles?: (uris: string[], mimeTypes: string[]) => Promise<File[]>;
  /** Runs before file reading; preventDefault delegates the entire drop to the application. */
  onDrop?: (event: ComposerDrop & { preventDefault: () => void }) => void;
  /** Runs before port paste handling; preventDefault leaves the event to the app. */
  onPaste?: (event: { text: string; html: string; files: File[]; uris?: string[]; preventDefault: () => void }) => void;
  /** Limits additions through Attach; editing and sending remain available. */
  maxFiles?: number;
  /** Retries a failed attachment; the application updates its upload state. */
  onRetryAttachment?: (attachment: ComposerAttachment) => void;
  /** Localized attachment lifecycle descriptions. */
  attachmentLabels?: Partial<AttachmentLabels>;
  /** Optional idle microphone control; recording is supplied by the caller. */
  voice?: JSX.Element;
  /** Tap dictation for either editor; selection is restored before transcript insertion. */
  voiceInput?: ComposerVoiceInput;
  /** Touch-only hold on the editor or toolbar background, with slide-to-cancel/edit. */
  holdToTalk?: boolean;
  /** Milliseconds before a stationary touch starts a take; defaults to 600. */
  holdToTalkDelay?: number;
  /** Active caller-owned voice conversation replaces the editor without losing its draft. */
  voiceMode?: Parameters<typeof VoiceMode>[0];
  /** Shelves mounted directly above the composer frame. */
  shelves?: JSX.Element;
  /** Editing replaces send/stop with Update; Escape cancels before considering stop. */
  editing?: boolean;
  onCancelEdit?: () => void;
  actions?: (actions: ComposerActions) => void;
  class?: string;
  testID?: string;
};

export declare function Composer(props: ComposerProps): import("nsh").JSX.Element;

export type ComposerTakeoverLabels = { held: string; stop: string; setAside: string; resume: string };

export declare function ComposerTakeover(props: {
  request?: JSX.Element;
  /** Identity of the active request; replacing it restores focus within the new card. */
  requestId?: string;
  /** Focus target inside a newly revealed request; defaults to its containing group. */
  initialFocus?: () => Pick<ViewRef, "focus"> | undefined;
  status?: string;
  onStop?: () => void;
  aside?: boolean;
  onAsideChange?: (aside: boolean) => void;
  /** Typing pause before an arriving request shows; false reveals immediately. */
  holdWhileTyping?: number | false;
  labels?: Partial<ComposerTakeoverLabels>;
  children?: JSX.Element;
}): import("nsh").JSX.Element;

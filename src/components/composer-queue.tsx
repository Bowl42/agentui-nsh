import { type JSX } from "nsh";

import { type IconName } from "../ui/icon";

export type QueuedMessage = {
  id: string;
  text: string;
  /** Caller-rendered sender, including a link when appropriate. */
  from?: JSX.Element;
  /** Spoken sender text when from contains a link or custom element. */
  fromLabel?: string;
  icon?: IconName;
  attachments?: { id: string; name: string; kind?: "image" | "file"; src?: string }[];
  /** Commands cannot be edited. */
  editable?: boolean;
};

export type ComposerQueueLabels = {
  queued: (count: number) => string;
  /** Visible timing detail excluded from the shelf region name. */
  queuedDetail: string;
  more: (count: number) => string;
  select: (position: number) => string;
  selected: (count: number) => string;
  clearSelection: string;
  files: (count: number) => string;
  announceMoved: (position: number, count: number) => string;
  /** New queue entries are announced and briefly highlighted. */
  added: (text: string) => string;
  /** New-entry announcement; takes precedence over the legacy added label. */
  announceQueued: (text: string) => string;
  /** Temporary visible label on a newly queued row. */
  justQueued: string;
  move: (position: number) => string;
  paused: string;
  resume: string;
  clearAll: string;
  less: string;
  manage: string;
  title: string;
  filter: string;
  empty: string;
  edit: string;
  save: string;
  cancel: string;
  sendNow: string;
  remove: string;
  moveToTop: string;
  sending: string;
  editing: (position: number) => string;
  images: (count: number) => string;
  messages: (count: number) => string;
  shown: (shown: number, count: number) => string;
  announceRemoved: (count: number) => string;
  removed: string;
};

export type ComposerQueueProps = {
  /** Controlled order; this component never schedules or sends automatically. */
  items: QueuedMessage[];
  editing?: string | null;
  sending?: boolean;
  paused?: boolean;
  pausedReason?: string;
  onResume?: () => void;
  onClear?: () => void;
  onRemove?: (id: string) => void;
  onSendNow?: (id: string) => void;
  /** Loads the item into the caller's composer. */
  onEdit?: (id: string) => void;
  /** Saves an inline edit in the queue manager. */
  onUpdate?: (id: string, text: string) => void;
  onReorder?: (ids: string[]) => void;
  labels?: Partial<ComposerQueueLabels>;
};

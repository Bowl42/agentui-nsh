import { type MessageScrollerHandle } from "../ui/message-scroller";

export type ConversationFindItem = { id: string; text: string };

export type ConversationMatch = { id: string; start: number; end: number; text: string };

export type ConversationFindLabels = {
  find: string;
  previous: string;
  next: string;
  close: string;
  count: (current: number, total: number, more: boolean) => string;
  none: string;
};

export declare function ConversationFind(props: {
  items: readonly ConversationFindItem[];
  scroller?: MessageScrollerHandle;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** Expand folded ancestors before the keyed scroll. Async reveal may wait for mounted content. */
  onReveal?: (match: ConversationMatch) => void | Promise<void>;
  /** Reveal a nested source match after the enclosing message has been positioned. */
  onNavigate?: (match: ConversationMatch) => void;
  onMatchChange?: (match: ConversationMatch | null, query: string) => void;
  onClose?: () => void;
  labels?: Partial<ConversationFindLabels>;
  testID?: string;
}): import("nsh").JSX.Element;

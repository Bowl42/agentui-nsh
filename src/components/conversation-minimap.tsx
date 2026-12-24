import { type MessageScrollerHandle } from "../ui/message-scroller";

export type ConversationMinimapItem = {
  id: string;
  label: string;
  kind?: "message" | "mark" | "error";
  reply?: string;
  attachments?: string[];
  sections?: string[];
};

export type ConversationMinimapLabels = { title: string; previous: string; next: string; failed: string };

export declare function ConversationMinimap(props: {
  items: readonly ConversationMinimapItem[];
  activeId?: string;
  activeSection?: number;
  scrollable?: boolean;
  visible?: boolean;
  side?: "start" | "end";
  resting?: "full" | "quiet";
  scroller?: MessageScrollerHandle;
  onSelect?: (id: string, scrolled: boolean) => void;
  onSectionSelect?: (id: string, section: number) => void;
  labels?: Partial<ConversationMinimapLabels>;
  testID?: string;
}): import("nsh").JSX.Element;

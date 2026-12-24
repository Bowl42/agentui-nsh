import type { JSX } from "nsh/jsx-runtime";

import { type ButtonVariant } from "../ui/button";

import { type IconName } from "../ui/icon";

export type AgentRequestDecision = { summary: string; meta?: string };

export type AgentRequestLabels = { collapse: string; expand: string };

export type AgentRequestAction = {
  label: string;
  onPress: () => void;
  variant?: ButtonVariant;
  disabled?: boolean;
  loading?: boolean;
  testID?: string;
  /** Its key, shown after the label on a desktop ("Esc", "↵"); the app handles the key. */
  shortcut?: string;
};

type Part = { children?: JSX.Element; class?: string };

export type AgentRequestProps = Part & {
  /** Native naming and automatic compact layout replace DOM title discovery. */
  title: string;
  description?: string;
  icon?: IconName;
  header?: JSX.Element;
  actions?: readonly AgentRequestAction[];
  status?: JSX.Element;
  decision?: AgentRequestDecision;
  waiting?: AgentRequestDecision;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  collapsed?: boolean;
  defaultCollapsed?: boolean;
  onCollapsedChange?: (collapsed: boolean) => void;
  collapsible?: boolean;
  labels?: Partial<AgentRequestLabels>;
  testID?: string;
};

export type AgentRequestReviewItem = {
  id: string;
  title: string;
  meta?: readonly { label?: string; value: string }[];
  disabled?: boolean;
};

export type AgentRequestReviewLabels = {
  selectAll: string;
  count: (selected: number, total: number) => string;
  selected: string;
  notSelected: string;
  readOnly: string;
};

export declare function AgentRequestReview(props: {
  label: string;
  items: readonly AgentRequestReviewItem[];
  selected?: readonly string[];
  onSelectedChange?: (selected: string[]) => void;
  readOnly?: boolean;
  labels?: Partial<AgentRequestReviewLabels>;
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

import { type ViewRef, type JSX } from "nsh";

import { type IconName } from "../ui";

export type ComposerSelectOption = {
  value: string;
  label: string;
  description?: string;
  detail?: string;
  group?: string;
  disabled?: boolean;
  /** Explanation also disables the choice and is included in its accessible name. */
  disabledReason?: string;
  /** Custom row content inside the native selectable option; label remains its accessible name. */
  children?: JSX.Element;
  /** Remains in the result list while searching, before ordinary choices. */
  pinned?: boolean;
  /** Additional search terms, kept out of the visible and accessible label. */
  keywords?: string[];
  icon?: IconName;
  tone?: "destructive";
};

export type ComposerSelectProps = {
  /** Desktop frame the popup clears by eight points; otherwise use the containing composer. */
  boundary?: () => ViewRef | undefined;
  items: ComposerSelectOption[];
  value?: string | null;
  onValueChange?: (value: string) => void;
  title: string;
  label?: string;
  valueLabel?: string;
  field?: boolean;
  /** Whether a chevron follows the choice in a toolbar trigger; fields keep theirs. */
  chevron?: boolean;
  disabled?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean, reason: string) => void;
  searchFrom?: number;
  searchable?: boolean;
  /** Disable local matching when the caller supplies filtered results. */
  filterable?: boolean;
  query?: string;
  onQueryChange?: (query: string) => void;
  loading?: boolean;
  /** Requests another page when the final virtualized row is laid out. */
  onEndReached?: () => void;
  labels?: { search?: string; empty?: string; done?: string };
  footer?: JSX.Element;
  header?: JSX.Element;
  children?: JSX.Element;
  triggerEnd?: JSX.Element;
  class?: string;
  testID?: string;
};

export declare function ComposerModePicker(props: {
  modes: ComposerSelectOption[];
  value: string | null;
  onValueChange?: (value: string) => void;
  title?: string;
  label?: (mode: string) => string;
  doneLabel?: string;
  footer?: JSX.Element;
  /** Pass false to drop the toolbar chevron, as an icon-led mode control does. */
  chevron?: boolean;
  disabled?: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean, reason: string) => void;
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

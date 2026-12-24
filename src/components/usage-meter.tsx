import { type JSX } from "nsh";

export type UsageMeterProps = {
  value: number;
  min?: number;
  max?: number;
  variant?: "ring" | "bar";
  tone?: "default" | "quiet" | "warning" | "destructive";
};

export type UsageMeterListEntry = UsageMeterProps & { key?: string; label: string; valueText: string; detail?: string };

export type UsageMeterRow = { key?: string; label: string; value: string; amount?: number; separator?: boolean };

export type UsageMeterAction = {
  key?: string;
  label: string;
  shortcut?: string;
  onClick?: () => void;
  checked?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  disabled?: boolean;
};

export declare function UsageMeterBreakdown(
  props: Partial<UsageMeterProps> & {
    rings?: readonly UsageMeterListEntry[];
    label: string;
    valueText?: string;
    title?: string;
    description?: string;
    rows?: readonly UsageMeterRow[];
    actions?: readonly UsageMeterAction[];
    footer?: JSX.Element;
    children?: JSX.Element;
    open?: boolean;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    testID?: string;
    /** Layout of the popup, constrained by native available space. */
    contentClass?: string;
    /** Layout of its toolbar graphic; the standalone meter keeps its own size. */
    graphicClass?: string;
  },
): import("nsh").JSX.Element;

import { type JSX } from "nsh";

export type ClampLabels = {
  more: string;
  less: string;
  lines: (n: number) => string;
  words: (n: number) => string;
  collapse: string;
};

export declare function Clamp(props: {
  children: JSX.Element;
  /** Plain equivalent for word counts when children contain native controls. */
  text?: string;
  /** Lets native parents adapt their width without observing a DOM attribute. */
  onClampedChange?: (clamped: boolean) => void;
  lines?: number;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  labels?: Partial<ClampLabels>;
  actions?: JSX.Element;
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

import { type JSX, type ViewRef } from "nsh";

export type CoverPageProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  children: JSX.Element;
  /** Leading header action; defaults to the named Back button. */
  start?: JSX.Element;
  /** Replaces the complete navigation row for composed picker pages. */
  header?: JSX.Element;
  action?: JSX.Element;
  /** Search stays under the header while the body scrolls. */
  search?: JSX.Element;
  footer?: JSX.Element;
  /** Top/end host chrome applies to whole-window covers; bottom also respects pane bounds. */
  systemInsets?: { top?: number; end?: number; bottom?: number };
  /** Reactive pane bounds in window points; omitted covers the window. */
  container?: { x: number; y: number; width: number; height: number };
  /** Explicit native focus target; omitted keeps focus out of text fields. */
  initialFocus?: () => Pick<ViewRef, "focus"> | undefined;
  labels?: { back?: string };
  testID?: string;
};

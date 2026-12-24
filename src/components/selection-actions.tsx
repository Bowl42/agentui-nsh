import { type JSX, type Bounds, type ViewRef } from "nsh";

export type SelectionActionsSelection = { text: string; start?: number; bounds?: Bounds };

export type SelectionActionsLabels = { toolbar: string; tooLong: string };

export declare function SelectionActions(props: {
  children: JSX.Element;
  actions: JSX.Element;
  maxLength?: number;
  disabled?: boolean;
  labels?: Partial<SelectionActionsLabels>;
  class?: string;
  testID?: string;
  /** Native region ref, for application selection commands. */
  ref?: (region: ViewRef) => void;
}): import("nsh").JSX.Element;

import { type JSX, type ViewRef } from "nsh";

export type FieldDialogLabels = { save: string; cancel: string };

export type FieldDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  onSave: () => void;
  /** Save and the supplied submit action are unavailable when false. */
  canSave?: boolean;
  /** Prevents duplicate submission while the caller saves. */
  pending?: boolean;
  labels?: Partial<FieldDialogLabels>;
  /** Desktop focus target, usually the first field. Touch does not invoke it. */
  initialFocus?: () => Pick<ViewRef, "focus"> | undefined;
  /** Wire submit to the input's IME-safe onSubmit, with submitBehavior="submit". */
  children: (submit: () => void) => JSX.Element;
};

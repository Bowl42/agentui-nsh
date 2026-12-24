import { type ButtonProps as BaseButtonProps } from "nsh/base";

import { type IconName, type IconTone } from "./icon";

export type ButtonVariant = "default" | "outline" | "secondary" | "ghost" | "destructive" | "link";

export type ButtonSize = "xs" | "sm" | "default" | "lg";

type Common = Omit<BaseButtonProps, "class" | "style" | "children"> & {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** Its action is running: a spinner in place of the icon, presses refused. */
  loading?: boolean;
  /** Show activity without changing whether the action is enabled. */
  showSpinner?: boolean;
  /** Layout only (flex, margin, width, alignment). */
  class?: string;
  /** The icon's tone when it must differ from the variant's (a failed copy's destructive icon). */
  iconTone?: IconTone;
};

export type ButtonProps = Common & {
  children: string;
  /** An icon before the label. */
  icon?: IconName;
  /** Fills the leading icon (agentui's `fill-current`, a solid stop square). */
  iconFilled?: boolean;
  /** An icon after the label (a chevron). */
  iconEnd?: IconName;
  /** The label's weight: medium, as agentui's buttons; `normal` for a link in running text or a table. */
  weight?: "normal" | "medium";
  /** Its key after the label ("Esc", "↵"), in the label's ink, dimmed: agentui's `Kbd` in a button. A hint only; the app handles the key. */
  shortcut?: string;
};

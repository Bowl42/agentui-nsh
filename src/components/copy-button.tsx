import { type ButtonSize, type ButtonVariant } from "../ui/button";

export type CopyData = { type: string; data: () => Promise<Blob> };

export type CopyValue = string | CopyData | readonly CopyData[];

export type CopyButtonLabels = { copy: string; copied: string; failed: string };

export declare function CopyButton(props: {
  value: CopyValue;
  labels?: Partial<CopyButtonLabels>;
  showLabel?: boolean;
  size?: ButtonSize;
  variant?: ButtonVariant;
  disabled?: boolean;
  testID?: string;
}): import("nsh").JSX.Element;

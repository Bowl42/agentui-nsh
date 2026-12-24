import { type JSX } from "nsh";

export type OutlineHeading = { id: string; text: string; sub?: boolean };

export type MessageOutlineLabels = {
  title: string;
  previous: string;
  next: string;
  open: string;
  end: (screens: number) => string;
  position: (section: number, sections: number) => string;
};

export declare function MessageOutline(props: {
  /** With children, owns a scroll viewport and discovers descendant Markdown headings automatically. */
  children?: JSX.Element;
  headings?: readonly OutlineHeading[];
  active?: number;
  progress?: number;
  screens?: number;
  below?: number;
  minScreens?: number;
  side?: "auto" | "aside" | "pill";
  pill?: boolean;
  onSelect?: (id: string) => void;
  onOpen?: () => void;
  onEnd?: () => void;
  labels?: Partial<MessageOutlineLabels>;
  testID?: string;
}): import("nsh").JSX.Element;

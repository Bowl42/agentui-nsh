import { type JSX, type ViewRef } from "nsh";

import { type CopyButtonLabels } from "../components/copy-button";

export type CodeLineVariant = "default" | "added" | "removed" | "highlighted";

export type CodeBlockLabels = { more: string; less: string; lines: (lines: number) => string; collapse: string };

export declare function CodeBlock(props: {
  value: string;
  /** Ref for focusing or selecting the code region, excluding header actions. */
  contentRef?: (ref: ViewRef) => void;
  /** Auto uses native through 500 source lines and bounded chunks above; explicit modes override it. */
  renderer?: "auto" | "native" | "lines" | "chunks";
  /** Normalized search terms highlighted in code without changing copied source. */
  searchTerms?: readonly string[];
  /** Opens code and reveals this zero-based source line in chunk mode; wrapped numbered rows use measured bounds. */
  revealLine?: number;
  /** Space above a revealed chunk line; defaults to this header height for an enclosing scroller. */
  revealInset?: number;
  renderLine?: (line: string, index: number) => JSX.Element;
  /** Observes whether visual content is folded; useful for a surrounding layout that changes width. */
  onFoldChange?: (folded: boolean) => void;
  language?: string;
  title?: string;
  /** Plain code can omit the title and copy action. */
  showHeader?: boolean;
  /** Constrains the code viewport while leaving the header outside scrolling. */
  maxHeight?: number;
  lines?: number;
  /** Source-line numbers; visual-line folding remains independent of this offset. */
  lineNumbers?: boolean;
  /** Minimum numbered native/chunk text inset from the inside border, in points. */
  minCodeInset?: number;
  /** Explicit source-line styling; these lines render as plain selectable text. */
  lineVariants?: CodeLineVariant[];
  startLine?: number;
  wrap?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  variant?: "default" | "destructive";
  size?: "default" | "sm";
  labels?: Partial<CodeBlockLabels>;
  copyLabels?: Partial<CopyButtonLabels>;
  actions?: JSX.Element;
  testID?: string;
  class?: string;
}): import("nsh").JSX.Element;

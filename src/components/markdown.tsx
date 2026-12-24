import { type JSX } from "nsh";

import { type TextViewProps, type TextViewInline } from "nsh/base";

import { type CodeBlockLabels } from "../ui/code-block";

import { type TablePreviewLabels } from "./table-preview";

import { type DiagramRenderer, type DiagramLabels } from "../internal/markdown-diagram";

import { type MarkdownMatch } from "../internal/markdown-find";

import { type MarkdownHeading, type MarkdownHandle } from "../internal/markdown-headings";

export declare function Markdown(props: {
  children: string;
  document?: TextViewProps["document"];
  /** Source range selected by ConversationFind after its message jump; CodeBlock reserves its sticky header inset. */
  findMatch?: MarkdownMatch | null;
  /** Opt-in rendered heading registry; positions refresh after layout, not on every scroll frame. */
  onHeadings?: (headings: readonly MarkdownHeading[]) => void;
  ref?: (handle: MarkdownHandle) => void;
  streaming?: boolean;
  mode?: "static" | "streaming";
  isAnimating?: boolean;
  caret?: "block";
  math?: boolean;
  headingOffset?: number;
  /** Compact prose replaces React ancestor typography overrides. */
  proseSize?: "base" | "2sm";
  codeLines?: number;
  codeWrap?: boolean;
  tableLabels?: Partial<TablePreviewLabels>;
  labels?: Partial<CodeBlockLabels & DiagramLabels> & { wrap?: string; source?: string; formula?: string };
  /** A native-compatible SVG renderer supplied by the application. */
  renderDiagram?: DiagramRenderer;
  onOpenCode?: (code: { code: string; language?: string; title?: string }) => void;
  linkProtocols?: readonly string[];
  renderLink?: (link: { url: string; text: string; content: TextViewInline[] }) => JSX.Element;
  /** Optional decorative icon before native links; native link text keeps wrapping normally. */
  linkIcon?: (url: string) => JSX.Element;
  /** Select custom-rendered chip links whose following punctuation must remain in their inline box. */
  linkIsChip?: (url: string) => boolean;
  onLinkPress?: TextViewProps["onLinkPress"];
  links?: "open" | "report";
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

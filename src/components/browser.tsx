import { type JSX } from "nsh";

import {
  type BrowserWebContent,
  type BrowserWebPageProps,
  type BrowserElement,
  type BrowserPickOptions,
  type BrowserConsoleMessage,
  type BrowserWebView,
} from "./browser-web";

import type { BrowserRemoteCopy, BrowserRemoteInput } from "./browser-remote";

import { type ViewerPathSegment } from "./viewer";

import { type TableViewerSelection } from "./table-viewer";

import { type DiffFile } from "./diff-block";

import { type ViewerFile } from "./files-viewer";

import type { ImageMark, ImageSize } from "./image-editor";

import { type TerminalRef } from "nsh/base";

import { type MediaViewerProps } from "./media-viewer";

import { type PdfPage } from "./pdf-viewer";

import { type TerminalSession } from "./terminal-viewer";

export type BrowserFileFacts = { details?: readonly string[]; download?: () => void };

export type BrowserContent = (
  | BrowserWebContent
  | { type: "code"; code: string; language?: string }
  | { type: "diff"; diff: string | readonly DiffFile[] }
  | { type: "terminal"; output: string; live?: boolean; status?: string; sessions?: readonly TerminalSession[] }
  | ({ type: "image" | "video" | "audio"; src: string; alt?: string; markable?: boolean } & Pick<
      MediaViewerProps,
      "duration" | "peaks" | "transcript" | "width" | "height" | "poster"
    >)
  | { type: "pdf"; src?: string; pages?: readonly PdfPage[]; pageCount?: number }
  | {
      type: "files";
      files: readonly ViewerFile[];
      path?: readonly ViewerPathSegment[];
      view?: "list" | "grid" | "gallery" | "columns";
    }
  | { type: "table"; columns: readonly string[]; rows: readonly (readonly string[])[]; totalRows?: number }
  | { type: "custom"; element: JSX.Element }
  | { type: "start" }
) &
  BrowserFileFacts;

export type BrowserPage = {
  id: string;
  title: string;
  location?: string;
  count?: number;
  content: BrowserContent;
  toolbar?: boolean;
  preview?: JSX.Element;
};

export type BrowserTab = { id: string; pages: BrowserPage[]; index: number; pinned?: boolean; pane?: string };

export type BrowserState = {
  tabs: BrowserTab[];
  active: string | null;
  panes?: { id: string; active: string | null }[];
};

export type BrowserController = ReturnType<typeof useBrowser>;

export declare function useBrowser(options?: {
  value?: () => BrowserState;
  defaultValue?: BrowserState;
  onValueChange?: (state: BrowserState) => void;
}): {
  state: () => BrowserState;
  replaceState: (next: BrowserState) => void;
  moveTab: (id: string, delta: number) => void;
  open: (page: BrowserPage) => void;
  navigate: (page: BrowserPage, id?: string | null) => void;
  select: (id: string) => void;
  back: (id?: string | null) => void;
  forward: (id?: string | null) => void;
  update: (page: BrowserPage) => void;
  close: (id: string) => void;
};

export type BrowserLabels = {
  tabs: string;
  back: string;
  forward: string;
  reload: string;
  stop: string;
  address: string;
  addressPlaceholder: string;
  closeTab: (title: string) => string;
  newTab: string;
  moveLeft: string;
  moveRight: string;
  split: string;
  empty: string;
  suggested: string;
  recent: string;
};

export type BrowserStart = {
  actions?: readonly { id: string; label: string; shortcut?: string; onSelect: () => void }[];
  suggested?: readonly { page: BrowserPage }[];
  recent?: readonly { page: BrowserPage; description?: string; time?: string }[];
};

export type BrowserChatPart = { cell: TableViewerSelection } | { file: ViewerFile } | { session: TerminalSession };

export type BrowserProps = {
  /** Native movable tab groups; initial pane state also enables this mode. */
  docking?: boolean;
  onAddToChat?: (page: BrowserPage, part?: BrowserChatPart) => void;
  onNewTerminal?: (page: BrowserPage) => void;
  onStopTerminal?: (page: BrowserPage, session: TerminalSession) => void;
  onClearTerminal?: (page: BrowserPage, session: TerminalSession) => void;
  browser: BrowserController;
  class?: string;
  labels?: Partial<BrowserLabels>;
  actions?: JSX.Element;
  /** Wrap or place the flat browser tab bar; docking mode keeps its native DockArea bar. */
  renderTabBar?: (bar: () => JSX.Element) => JSX.Element;
  /** Opt-in window tab cards; use renderTabBar to supply a titlebar-height host. Line tabs remain the default. */
  tabAppearance?: "line" | "titlebar";
  start?: BrowserStart;
  resolveAddress?: (address: string) => BrowserPage | undefined;
  onReload?: (page: BrowserPage) => void;
  onPickElement?: (page: BrowserPage, element: BrowserElement, request: string, options: BrowserPickOptions) => void;
  onMarkImage?: (page: BrowserPage, marks: ImageMark[], size: ImageSize) => void | Promise<void>;
  terminalRef?: (page: BrowserPage, ref: TerminalRef) => void;
  onOpenFile?: (file: ViewerFile, options: { newTab: boolean }) => void;
  pageActions?: (page: BrowserPage) => JSX.Element;
  copyRemoteSelection?: (page: BrowserPage, action: "copy" | "cut") => BrowserRemoteCopy;
  /** Page-aware remote input; with docking, each page's input names its own page. */
  onRemoteInput?: (page: BrowserPage, input: BrowserRemoteInput) => void;
  onTakeOver?: (page: BrowserPage) => void;
  onAskAgent?: (page: BrowserPage, message: BrowserConsoleMessage) => void;
  onRefreshNetwork?: (page: BrowserPage) => void;
  onWebViewChange?: (page: BrowserPage, view: BrowserWebView) => void;
  notRunningActions?: (page: BrowserPage) => JSX.Element;
  web?: Omit<BrowserWebPageProps, "content" | "title" | "location" | "actionsRef" | "onNavigationChange" | "onReload">;
};

export const browserFileType = "application/x-agentui-browser-file";

export function browserFileFrom(data: {
  getData: (type: string) => string;
}): { name: string; path: string; directory: boolean } | undefined {
  try {
    const file: unknown = JSON.parse(data.getData(browserFileType));
    if (
      file &&
      typeof file === "object" &&
      "name" in file &&
      typeof file.name === "string" &&
      "path" in file &&
      typeof file.path === "string"
    )
      return { name: file.name, path: file.path, directory: "directory" in file && file.directory === true };
  } catch {
    /* Unrelated or malformed drag data. */
  }
  return undefined;
}

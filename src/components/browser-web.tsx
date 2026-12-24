import { type JSX, type WebViewNavigation, type KeyEvent } from "nsh";

import { type BrowserRemote, type BrowserRemoteInput, type BrowserRemoteCopy } from "./browser-remote";

export type BrowserConsoleMessage = {
  id: string;
  level: "error" | "warning" | "info" | "log";
  text: string;
  source?: string;
  count?: number;
};

export type BrowserNetworkRequest = {
  id: string;
  method: string;
  url: string;
  status?: number;
  time?: number;
  size?: number;
};

export type BrowserWebContent = {
  type: "web";
  url: string;
  html?: string;
  running?: boolean;
  error?: string | true;
  screenshot?: string;
  remote?: BrowserRemote;
  agent?: {
    action?: string;
    cursor?: { x: number; y: number; label?: string };
    target?: { x: number; y: number; width: number; height: number };
  };
  console?: readonly BrowserConsoleMessage[];
  network?: readonly BrowserNetworkRequest[];
};

export type BrowserElement = {
  selector: string;
  tag?: string;
  text?: string;
  box: { x: number; y: number; width: number; height: number };
};

export type BrowserPickOptions = { screenshot: boolean };

export type BrowserDevice = "fill" | "laptop" | "tablet" | "phone";

export type BrowserWebView = {
  dark: boolean;
  console: boolean;
  drawer?: "console" | "network";
  device?: BrowserDevice;
  rotated?: boolean;
};

export type BrowserRecent = { address: string; meta?: string };

export type BrowserWebLabels = {
  loading: string;
  console: (errors: number) => string;
  closeConsole: string;
  network: string;
  filter: string;
  noMessages: string;
  noRequests: string;
  askAgent: string;
  refreshNetwork: string;
  pending: string;
  failed: string;
  requestColumns: { method: string; url: string; status: string; time: string; size: string };
  duration: (ms: number) => string;
  bytes: (size: number) => string;
  retry: string;
  nothingRunning: (host: string) => string;
  loadFailed: (host: string) => string;
  loadFailedHint: string;
  openAnotherAddress: string;
  recent: string;
  agentUsing: string;
  takeOver: string;
  darkScheme: string;
};

export type BrowserWebActions = { reload: () => void; back: () => void; forward: () => void; stop: () => void };

export type BrowserWebPageProps = {
  page?: string;
  content: BrowserWebContent;
  title: string;
  location?: string;
  class?: string;
  testID?: string;
  labels?: Partial<BrowserWebLabels>;
  actionsRef?: (actions: BrowserWebActions) => void;
  onNavigationChange?: (navigation: WebViewNavigation) => void;
  onReload?: () => void;
  onLoaded?: () => void;
  onTakeOver?: () => void;
  inspectElement?: (point: {
    x: number;
    y: number;
  }) => BrowserElement | undefined | Promise<BrowserElement | undefined>;
  onPickElement?: (element: BrowserElement, request: string, options: BrowserPickOptions) => void;
  onAskAgent?: (message: BrowserConsoleMessage) => void;
  onRefreshNetwork?: () => void;
  onRemoteInput?: (input: BrowserRemoteInput) => void;
  copyRemoteSelection?: (action: "copy" | "cut") => BrowserRemoteCopy;
  remoteShortcut?: (event: KeyEvent) => boolean;
  recent?: readonly BrowserRecent[];
  onAddress?: (address: string) => void;
  onFocusAddress?: () => void;
  notRunningActions?: JSX.Element;
  onWebViewChange?: (view: BrowserWebView) => void;
  navigation?: JSX.Element;
};

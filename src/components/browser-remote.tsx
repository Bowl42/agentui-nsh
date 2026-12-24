import { Clipboard, type JSX, type ViewStyle } from "nsh";

export type BrowserRemoteBox = { x: number; y: number; width: number; height: number };

export type BrowserRemoteFrame = (
  { src: string; surface?: never; ready?: never } | { src?: never; surface: JSX.Element; ready: boolean }
) & { width: number; height: number };

export type BrowserRemoteOption = { label: string; value: string; disabled?: boolean; selected?: boolean };

export type BrowserRemoteSelect = {
  box: BrowserRemoteBox;
  options: readonly BrowserRemoteOption[];
  multiple?: boolean;
};

export type BrowserRemoteDialog = {
  type: "alert" | "confirm" | "prompt" | "beforeunload";
  message: string;
  defaultText?: string;
};

export type BrowserRemote = {
  frame?: BrowserRemoteFrame;
  cursor?: string;
  caret?: BrowserRemoteBox;
  select?: BrowserRemoteSelect;
  dialog?: BrowserRemoteDialog;
};

export type BrowserModifiers = { alt: boolean; ctrl: boolean; meta: boolean; shift: boolean };

export type BrowserRemoteInput =
  | {
      type: "pointer";
      action: "move" | "down" | "up";
      x: number;
      y: number;
      button: number;
      buttons: number;
      clickCount: number;
      pointerType: string;
      modifiers: BrowserModifiers;
    }
  | {
      type: "wheel";
      x: number;
      y: number;
      deltaX: number;
      deltaY: number;
      deltaMode: number;
      modifiers: BrowserModifiers;
    }
  | {
      type: "key";
      action: "down" | "up";
      key: string;
      code: string;
      repeat: boolean;
      text?: string;
      modifiers: BrowserModifiers;
    }
  | { type: "text"; text: string }
  | { type: "paste"; text: string; html?: string; files: File[] }
  | { type: "composition"; action: "start" | "update" | "end"; text: string }
  | { type: "resize"; width: number; height: number; devicePixelRatio: number }
  | { type: "select"; values: string[] }
  | { type: "select-cancel" }
  | { type: "dialog"; accept: boolean; text?: string };

export type BrowserRemoteCopy = {
  text: Promise<string | undefined>;
  formats?: Promise<{ html?: string; image?: Blob } | undefined>;
};

let copyGeneration = 0;

let clipboardQueue: Promise<unknown> = Promise.resolve();

export async function writeRemoteSelection(
  selection: BrowserRemoteCopy | undefined,
  clipboard: Pick<typeof Clipboard, "write" | "writeText"> = Clipboard,
) {
  const generation = ++copyGeneration;
  const formats = selection?.formats?.catch(() => undefined);
  const write = (operation: () => Promise<unknown>) => {
    const pending = clipboardQueue.then(() => (generation === copyGeneration ? operation() : undefined));
    clipboardQueue = pending.catch(() => undefined);
    return pending;
  };
  try {
    const text = await selection?.text;
    if (!text || generation !== copyGeneration) return;
    await write(() => clipboard.writeText(text));
    const rich = await formats;
    if (rich?.html) await write(() => clipboard.write({ text, html: rich.html }));
  } catch {
    // Read or rich-write failures leave the previous successful clipboard content intact.
  }
}

export function remotePoint(
  point: { x: number; y: number },
  roomWidth: number,
  frame: Pick<BrowserRemoteFrame, "width" | "height">,
) {
  if (roomWidth <= 0 || frame.width <= 0 || frame.height <= 0) return undefined;
  const x = (point.x * frame.width) / roomWidth;
  const y = (point.y * frame.width) / roomWidth;
  return x >= 0 && x <= frame.width && y >= 0 && y <= frame.height ? { x, y } : undefined;
}

export function remoteCursor(cursor?: string): ViewStyle["cursor"] {
  const allowed = [
    "auto",
    "default",
    "context-menu",
    "alias",
    "copy",
    "cell",
    "pointer",
    "text",
    "vertical-text",
    "wait",
    "progress",
    "help",
    "crosshair",
    "move",
    "all-scroll",
    "grab",
    "grabbing",
    "not-allowed",
    "no-drop",
    "zoom-in",
    "zoom-out",
    "col-resize",
    "e-resize",
    "w-resize",
    "ew-resize",
    "row-resize",
    "n-resize",
    "s-resize",
    "ns-resize",
    "ne-resize",
    "nw-resize",
    "se-resize",
    "sw-resize",
    "nesw-resize",
    "nwse-resize",
    "none",
  ];
  return allowed.includes(cursor ?? "") ? (cursor as ViewStyle["cursor"]) : "default";
}

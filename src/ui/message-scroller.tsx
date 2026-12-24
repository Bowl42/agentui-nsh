import { type ListProps, type ViewRef, type JSX } from "nsh";

export type MessageScrollerPosition = { id: string; offset: number };

export type MessageScrollerState = {
  position: MessageScrollerPosition | null;
  atEnd: boolean;
  atStart: boolean;
  distance: number;
  scrollOffset: number;
  contentHeight: number;
};

export type MessageScrollerHandle = {
  focus(): void;
  scrollToEnd(): void;
  scrollToStart(): void;
  scrollToMessage(
    id: string,
    options?: { offset?: number; animated?: boolean; part?: string; highlight?: boolean },
  ): boolean;
  registerPart(messageId: string, part: string, node: ViewRef): () => void;
  measureScrollPosition(): Promise<MessageScrollerPosition | null>;
  restore(position: MessageScrollerPosition): boolean;
};

export type MessageScrollerProps<T> = Pick<
  ListProps<T>,
  "each" | "keyExtractor" | "estimatedItemSize" | "header" | "footer" | "empty" | "class" | "testID"
> & {
  children: (item: () => T, index: () => number, scroller: MessageScrollerHandle) => JSX.Element;
  keyExtractor: (item: T, index: number) => string;
  ref?: (handle: MessageScrollerHandle) => void;
  initialPosition?: MessageScrollerPosition | "end" | "start";
  autoScroll?: boolean;
  /** A newly inserted row to place at the top, leaving room for the reply below it. */
  scrollAnchor?: string;
  label?: string;
  onLoadMoreAtStart?: () => void;
  loadingEarlier?: boolean;
  onPositionChange?: (state: MessageScrollerState) => void;
};

export declare function MessageScrollerNear(props: {
  onNearChange: (near: boolean, id: string | undefined) => void;
  id?: string;
  margin?: number;
  children?: JSX.Element;
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

export type MessageScrollerButtonLabels = { scrollToEnd: string; scrollToStart: string };

export declare function MessageScrollerButton(props: {
  scroller: MessageScrollerHandle | undefined;
  state: MessageScrollerState | null;
  direction?: "start" | "end";
  summary?: string;
  labels?: Partial<MessageScrollerButtonLabels>;
  class?: string;
}): import("nsh").JSX.Element;

export declare function MessageScrollerPart(props: {
  scroller: MessageScrollerHandle;
  messageId: string;
  part: string;
  children?: JSX.Element;
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

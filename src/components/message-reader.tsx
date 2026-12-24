import { type JSX } from "nsh";

import { type MessageOutlineLabels } from "./message-outline";

export type MessageReaderLabels = MessageOutlineLabels & {
  search: string;
  matches: (current: number, total: number) => string;
  noMatches: string;
  previousMatch: string;
  nextMatch: string;
  close: string;
  back: string;
  outline: string;
};

export declare function MessageReader(props: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  children: string;
  actions?: JSX.Element;
  menu?: JSX.Element;
  labels?: Partial<MessageReaderLabels>;
  testID?: string;
}): import("nsh").JSX.Element;

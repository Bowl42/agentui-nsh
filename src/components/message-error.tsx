import type { JSX } from "nsh/jsx-runtime";

export type MessageErrorStatus = "waiting" | "retrying" | "exhausted" | "failed" | "cancelled" | "unknown";

export type MessageErrorLabels = {
  retryNow: string;
  retryingIn: (seconds: number) => string;
  retrying: string;
  attempt: (attempt: number, attempts: number | undefined) => string;
  exhausted: (attempts: number | undefined) => string;
  cancelled: string;
  unknown: string;
};

export declare function MessageError(props: {
  title: JSX.Element;
  description?: JSX.Element;
  status?: MessageErrorStatus;
  retry?: { at?: number; attempt?: number; attempts?: number };
  onRetry?: () => void;
  action?: JSX.Element;
  labels?: Partial<MessageErrorLabels>;
  class?: string;
  testID?: string;
}): import("nsh").JSX.Element;

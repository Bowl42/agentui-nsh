import type { JSX } from "nsh/jsx-runtime";

import { type IconName } from "../ui/icon";

export type AgentEventKind = "monitor" | "task" | "wake";

export type AgentEventStatus = "done" | "failed" | "stopped";

export type AgentEventLabels = { monitor: string; task: string; wake: string; failed: string; stopped: string };

export type AgentEventData = {
  kind?: AgentEventKind;
  source?: JSX.Element;
  icon?: IconName;
  title: JSX.Element;
  time?: JSX.Element;
  status?: AgentEventStatus;
  meta?: JSX.Element;
  details?: JSX.Element;
};

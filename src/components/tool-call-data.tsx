import { type JSX } from "nsh";

import { type ClampLabels } from "./clamp";

export type ToolCallDataLabels = {
  raw: string;
  copy: string;
  copied: string;
  failed: string;
  empty: string;
  clamp?: Partial<ClampLabels>;
};

export type ToolCallDataProps = {
  value: unknown;
  title?: JSX.Element;
  language?: string;
  note?: JSX.Element;
  actions?: JSX.Element;
  raw?: boolean;
  defaultRaw?: boolean;
  onRawChange?: (raw: boolean) => void;
  labels?: Partial<ToolCallDataLabels>;
  class?: string;
  testID?: string;
};

export function mcpToolName(name: string): { server: string; tool: string } | undefined {
  const match = /^mcp__(.+?)__(.+)$/.exec(name);
  return match ? { server: match[1]!, tool: match[2]! } : undefined;
}

export declare function ToolCallData(props: ToolCallDataProps): import("nsh").JSX.Element;

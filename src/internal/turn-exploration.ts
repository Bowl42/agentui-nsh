import type { AgentToolCall, AgentTurnPart, AgentWorkCount } from "../components/agent-turn";

import { describeCommand } from "../lib/describe-command";

export type Exploration = { key: string; parts: AgentToolCall[]; count: AgentWorkCount };

export function turnExplorations(parts: readonly AgentTurnPart[]): Exploration[] {
  const groups: Exploration[] = [];
  let group: Exploration | undefined;
  let paths = new Set<string>();
  for (const part of parts) {
    const intent =
      part.type === "tool" && part.kind === "command" && part.command ? describeCommand(part.command) : undefined;
    const kind = intent?.kind ?? (part.type === "tool" ? part.kind : undefined);
    if (
      part.type !== "tool" ||
      part.status !== "done" ||
      part.media ||
      !["read", "search", "list"].includes(kind ?? "")
    ) {
      group = undefined;
      continue;
    }
    if (!group) {
      paths = new Set();
      group = {
        key: `${part.id}:look`,
        parts: [],
        count: { read: 0, searched: 0, listed: 0, edited: 0, ran: 0, other: 0 },
      };
      groups.push(group);
    }
    group.parts.push(part);
    if (kind === "read") {
      for (const path of intent?.kind === "read" ? intent.paths : [part.path ?? part.id]) paths.add(path);
      group.count.read = paths.size;
    } else if (kind === "search") group.count.searched++;
    else group.count.listed++;
  }
  return groups.filter((group) => group.parts.length > 1);
}

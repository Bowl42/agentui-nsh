import type { AgentToolCall, AgentTurnPart } from "../components/agent-turn";

import { diffFiles, type DiffFile } from "../components/diff-block";

import { describeCommand } from "../lib/describe-command";

export type EditGroup = { key: string; path: string; calls: AgentToolCall[] };

export function turnEdits(parts: readonly AgentTurnPart[]): EditGroup[] {
  const groups: EditGroup[] = [];
  let paths = new Map<string, EditGroup>();
  for (const part of parts) {
    if (!["tool", "reasoning", "decision"].includes(part.type)) paths = new Map();
    if (part.type !== "tool" || part.media || (part.status !== "done" && part.status !== "error")) continue;
    const intent = part.kind === "command" && part.command ? describeCommand(part.command) : undefined;
    const path =
      intent?.kind === "edit" && intent.paths.length === 1
        ? intent.paths[0]
        : part.kind === "edit"
          ? part.path
          : undefined;
    if (!path) continue;
    let group = paths.get(path);
    if (!group) {
      group = { key: part.id, path, calls: [] };
      paths.set(path, group);
      groups.push(group);
    }
    group.calls.push(part);
  }
  return groups.filter((group) => group.calls.length > 1);
}

export function mergedEditDiff(group: EditGroup): DiffFile[] {
  const files = group.calls.flatMap((call) => {
    if (call.diff === undefined) return [];
    const patch =
      typeof call.diff === "string" && !/^(diff |--- )/m.test(call.diff)
        ? `--- a/${group.path}\n+++ b/${group.path}\n${call.diff}`
        : call.diff;
    return diffFiles(patch);
  });
  if (!files.length) return [];
  return [
    {
      ...files[0]!,
      name: group.path,
      hunks: files
        .flatMap((file) => file.hunks)
        .sort((a, b) => a.newStart - b.newStart)
        .map((hunk) => ({ ...hunk, header: `@@ ${hunk.newStart}${hunk.section ? ` ${hunk.section}` : ""}` })),
      added: files.reduce((n, file) => n + file.added, 0),
      removed: files.reduce((n, file) => n + file.removed, 0),
    },
  ];
}

export function editTarget(parts: readonly AgentTurnPart[], id: string): string {
  const group = turnEdits(parts).find((entry) => entry.calls.some((call) => call.id === id));
  if (group) return group.key;
  for (const part of parts)
    if (part.type === "superseded") {
      const target = editTarget(part.parts, id);
      if (target !== id) return target;
    }
  return id;
}

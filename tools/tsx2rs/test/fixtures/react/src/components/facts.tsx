// A line of facts and a list of picks, for the back end's tests: a type
// guard keeping a list's present items, a span of spans laid out as one
// line (a dot between them, before each but the first), an
// `aria-current:` class of the element's own
// state, `text-start`, `pointer-coarse:`, children tested as present, a slot
// or text in its place, and an enum passed on read in a class (agentui's
// ConnectionStatus, ConnectionList and ConnectionListItem).
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

type Grade = "low" | "high";

export function FactLine({ level, note, stale = false }: { level: Grade; note?: string; stale?: boolean }) {
  const facts = [level === "low" ? "Low" : "High", note ? `Seen ${note}` : null, stale ? "Old" : null].filter((fact): fact is string => fact !== null);
  return (
    <span className="min-w-0 truncate">
      {facts.map((fact, index) => (
        <span key={fact} className={cn("not-first:before:mx-1 not-first:before:text-muted-foreground not-first:before:content-['·'_/_',_']", index === 0 && "text-foreground")}>
          {fact}
        </span>
      ))}
    </span>
  );
}

export function Pick({ label, level, current = false, note }: { label: string; level: Grade; current?: boolean; note?: string }) {
  return (
    <button
      type="button"
      aria-current={current ? "true" : undefined}
      className={cn("flex flex-col text-start aria-current:bg-muted pointer-coarse:min-h-11", level === "low" && "opacity-50")}
    >
      <span>{label}</span>
      <FactLine level={level} note={note} />
    </button>
  );
}

export function Picks({ isEmpty = false, empty, children }: { isEmpty?: boolean; empty?: ReactNode; children?: ReactNode }) {
  return (
    <div className="flex flex-col">
      {isEmpty || !children ? <p>{empty ?? "None"}</p> : <ul>{children}</ul>}
    </div>
  );
}

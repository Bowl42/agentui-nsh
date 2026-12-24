// Placeholder words, for the back end's tests: a prop whose default reads
// another prop, an element held in a local placed twice, an optional prop
// passed to another's prop that has a default and read as given or not,
// regions among a component's children, CSS's box-sizing and agentui's
// wait before showing.
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

function Line({ side = "start", width, children }: { side?: "start" | "end"; width: string; children?: ReactNode }) {
  return (
    <div data-side={side} className={cn("flex h-5 items-center data-[side=end]:justify-end", width)}>
      {children}
    </div>
  );
}

export function Words({ wide = false, label = wide ? "w-12" : "w-1/4", note, side }: { wide?: boolean; label?: string; note?: string; side?: "start" | "end" }) {
  const words = (
    <>
      <Line width={label} />
      {note && <Line width={note} />}
    </>
  );
  return (
    <Line width="w-full" side={side}>
      {wide ? <div className="flex flex-col">{words}</div> : words}
      {side && <span className={side === "end" ? "text-xs" : "text-sm"}>Side</span>}
      <span>End</span>
      <div className="box-content h-11 animate-wait-in border border-transparent data-[side=end]:h-12" data-side={side} />
    </Line>
  );
}

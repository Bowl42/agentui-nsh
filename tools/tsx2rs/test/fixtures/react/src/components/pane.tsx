// A collapsible pane, for the core's tests: a group owner among early
// returns whose data attributes are expressions, CSS variables a root's
// style sets from consts and its parts read (in calc() too), a context's
// function as a handler, HTML's tabIndex and title, a name before the
// caller's, and a default that null turns off.
import { createContext, useContext, useState, type ComponentProps, type ReactNode } from "react";

import { cn } from "@/lib/utils";

const PANE_WIDTH = "10rem";

type PaneState = { folded: boolean; toggle: () => void };

const PaneContext = createContext<PaneState | null>(null);

function usePane() {
  const context = useContext(PaneContext);
  if (!context) throw new Error("usePane must be used within a PaneProvider.");
  return context;
}

/** `paneWidth`: the variable its style sets, as a caller's `style` would. */
export function PaneProvider({ children }: { children?: ReactNode; paneWidth?: number }) {
  const [folded, setFolded] = useState(false);
  const value: PaneState = { folded, toggle: () => setFolded((f) => !f) };
  return (
    <PaneContext.Provider value={value}>
      <div style={{ "--pane-width": PANE_WIDTH }} className="flex">
        {children}
      </div>
    </PaneContext.Provider>
  );
}

export function Pane({ kind = "full", hidden = false, children }: { kind?: "full" | "slim"; hidden?: boolean; children?: ReactNode }) {
  const { folded } = usePane();
  if (hidden) return null;
  return (
    <div className="group flex" data-state={folded ? "folded" : "shown"} data-kind={folded ? kind : ""}>
      <div className="w-(--pane-width) group-data-[kind=slim]:w-[calc(var(--pane-width)/2+(--spacing(2)))] group-data-[state=folded]:w-0">{children}</div>
    </div>
  );
}

export function PaneLabel({ note = "Folds the pane.", className }: { note?: string | null; className?: string }) {
  return (
    <span className={cn("flex group-data-[state=folded]:hidden", className)}>
      <Dot />
      {note !== null && note}
    </span>
  );
}

/** Not exported: made by PaneLabel. */
function Dot() {
  return <span className="size-1 rounded-full bg-foreground" />;
}

export function PaneToggle({ label = "Fold", ...props }: ComponentProps<"button"> & { label?: string }) {
  const { toggle } = usePane();
  return <button type="button" aria-label={label} tabIndex={-1} onClick={toggle} title={label} {...props} />;
}

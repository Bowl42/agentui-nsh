// A provider of state with functions, for the core's tests: a controlled
// value giving way to state, a pack hook inside an expression, a value made
// by a memo, a window's keyboard shortcut, and a hook that throws outside
// the provider, read in this file.
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

import { useIsMobile } from "@/hooks/use-mobile";

const PANEL_SHORTCUT = "j";

type PanelState = {
  state: "shown" | "folded";
  open: boolean;
  setOpen: (open: boolean) => void;
  compact: boolean;
  toggle: () => void;
};

const PanelContext = createContext<PanelState | null>(null);

function usePanel() {
  const context = useContext(PanelContext);
  if (!context) {
    throw new Error("usePanel must be used within a PanelProvider.");
  }
  return context;
}

export function PanelProvider({
  open: openProp,
  onOpenChange,
  narrow = false,
  children,
}: {
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  narrow?: boolean;
  children?: ReactNode;
}) {
  const compact = useIsMobile() || narrow;
  const [own, setOwn] = useState(true);
  const open = openProp ?? own;
  const setOpen = useCallback(
    (value: boolean) => {
      setOwn(value);
      onOpenChange?.(value);
    },
    [onOpenChange]
  );
  const toggle = useCallback(() => setOpen(!open), [open, setOpen]);
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === PANEL_SHORTCUT && (event.metaKey || event.ctrlKey)) {
        event.preventDefault();
        toggle();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [toggle]);
  const state = open ? "shown" : "folded";
  const value = useMemo<PanelState>(() => ({ state, open, setOpen, compact, toggle }), [state, open, setOpen, compact, toggle]);
  return (
    <PanelContext.Provider value={value}>
      <div className="flex flex-col gap-2">{children}</div>
    </PanelContext.Provider>
  );
}

export function PanelToggle() {
  const { state, open, toggle, compact, setOpen } = usePanel();
  return (
    <div className="flex gap-2">
      <button type="button" onClick={() => toggle()}>
        {state === "shown" ? "Fold" : "Show"}
      </button>
      <button type="button" onClick={() => setOpen(true)}>
        Open
      </button>
      <span>{compact ? "Compact" : "Wide"}</span>
      <span>{open ? "Is open" : "Is closed"}</span>
    </div>
  );
}

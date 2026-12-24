// A context across files, for the back end's tests: a provider and the hook
// its readers in other files call (tone-label.tsx).
import { createContext, useContext, type ReactNode } from "react";

/** How loud the labels inside are. */
export type Tone = "plain" | "loud";

const ToneContext = createContext<Tone>("plain");

export function ToneProvider({ tone, children }: { tone: Tone; children?: ReactNode }) {
  return <ToneContext.Provider value={tone}>{children}</ToneContext.Provider>;
}

export const useTone = () => useContext(ToneContext);

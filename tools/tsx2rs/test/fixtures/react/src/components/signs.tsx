// Labels a context gives, for the back end's tests: a board merges its own
// over the ones around it and gives them to what it holds; a sign merges its
// own over the board's; a note reads the board's (agentui's ConnectionList,
// ConnectionStatus and ConnectionCredential).
import { createContext, useContext, type ReactNode } from "react";

type SignLabels = {
  open: string;
  shut: string;
  /** How many signs it holds: "2 signs". */
  count: (n: number) => string;
};

const defaultLabels: SignLabels = {
  open: "Open",
  shut: "Shut",
  count: (n) => `${n} signs`,
};

const SignContext = createContext<SignLabels>(defaultLabels);

function useLabels(own?: Partial<SignLabels>) {
  const inherited = useContext(SignContext);
  return own ? { ...inherited, ...own } : inherited;
}

export function SignBoard({ labels: labelsProp, children }: { labels?: Partial<SignLabels>; children?: ReactNode }) {
  const labels = useLabels(labelsProp);
  return (
    <SignContext value={labels}>
      <div data-slot="sign-board">
        <span>{labels.count(2)}</span>
        {children}
      </div>
    </SignContext>
  );
}

export function Sign({ open, labels: labelsProp }: { open: boolean; labels?: Partial<SignLabels> }) {
  const labels = useLabels(labelsProp);
  return <span data-slot="sign">{open ? labels.open : labels.shut}</span>;
}

export function SignNote() {
  const labels = useLabels();
  return <span data-slot="sign-note">{labels.shut}</span>;
}

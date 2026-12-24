// A context whose value holds functions, for the core's tests: the
// provider makes it from state, a setter, a closure and a callback prop;
// readers in this file and another (shelf-item.tsx) call them.
import { createContext, useContext, useState, type ReactNode } from "react";

type Shelf = {
  /** How many items are picked. */
  count: number;
  label: string;
  /** Picks one more. */
  pick: () => void;
  /** Sets the count. */
  setCount: (count: number) => void;
  /** Whether `n` items fit. */
  fits: (n: number) => boolean;
  /** Tells the app. */
  report: (label: string) => void;
};

const ShelfContext = createContext<Shelf | null>(null);

export const useShelf = () => useContext(ShelfContext);

export function ShelfProvider({ size, onReport, children }: { size: number; onReport?: (label: string) => void; children?: ReactNode }) {
  const [count, setCount] = useState(0);
  const fits = (n: number) => n <= size;
  const shelf: Shelf = {
    count,
    label: `${count} of ${size}`,
    pick: () => setCount((c) => c + 1),
    setCount,
    fits,
    report: (label) => onReport?.(label),
  };
  return (
    <ShelfContext.Provider value={shelf}>
      <div className="flex flex-col gap-2">{children}</div>
    </ShelfContext.Provider>
  );
}

/** The shelf, or one that holds nothing outside a provider. */
export function useShelfOrEmpty(): Shelf {
  const shelf = useContext(ShelfContext);
  return (
    shelf ?? {
      count: 0,
      label: "empty",
      pick: () => {},
      setCount: () => {},
      fits: () => false,
      report: () => {},
    }
  );
}

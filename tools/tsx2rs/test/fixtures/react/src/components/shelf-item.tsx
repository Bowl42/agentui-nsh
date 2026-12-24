// A reader of shelf.tsx's context in another file: reads its values and
// calls its functions.
import { useState } from "react";

import { useShelf, useShelfOrEmpty } from "./shelf";

/** The count, `step` at a time, past what was added here. */
function useSteps(step: number) {
  const { count } = useShelfOrEmpty();
  const [added] = useState(1);
  return count * step + added;
}

export function ShelfItem({ name }: { name: string }) {
  const shelf = useShelf();
  const full = shelf ? !shelf.fits(shelf.count + 1) : true;
  const { label } = useShelfOrEmpty();
  const steps = useSteps(10);
  return (
    <div className="flex gap-2">
      <span>
        {name}: {shelf ? shelf.label : "no shelf"}
      </span>
      <span>
        Shown {label}, steps {steps}
      </span>
      {!full && (
        <button type="button" onClick={() => shelf?.pick()}>
          Pick {name}
        </button>
      )}
      <button
        type="button"
        onClick={() => {
          if (shelf) {
            shelf.setCount(0);
            shelf.report(name);
          }
        }}
      >
        Clear {name}
      </button>
    </div>
  );
}

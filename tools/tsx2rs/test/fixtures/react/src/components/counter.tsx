// A small stateful component in plain React, for the core's tests: state,
// a derived value, an effect with deps and a cleanup, a list and a condition.
import { useEffect, useMemo, useState } from "react";

import { cn } from "@/lib/utils";

export function Counter({ start = 0, label, items }: { start?: number; label?: string; items: { id: string; name: string }[] }) {
  const [count, setCount] = useState(start);
  const doubled = useMemo(() => count * 2, [count]);
  const title = label ?? "Count";
  useEffect(() => {
    if (count === 0) return;
    const timer = setTimeout(() => setCount(0), 5000);
    return () => clearTimeout(timer);
  }, [count]);
  return (
    <div className={cn("flex flex-col gap-2 p-4", count > 9 && "bg-muted")}>
      <span className="text-sm font-medium">
        {title}: {count} ({doubled})
      </span>
      <button type="button" onClick={() => setCount((c) => c + 1)}>
        Add
      </button>
      {count > 0 ? <span>Counting</span> : <span>Idle</span>}
      {items.length > 0 && (
        <ul>
          {items.map((item) => (
            <li key={item.id}>{item.name}</li>
          ))}
        </ul>
      )}
    </div>
  );
}

// DOM measurement and focus, for the back end's tests: a width followed with
// ResizeObserver (nsh's on_layout) and a ref focused from a handler.
import { useEffect, useRef, useState } from "react";

export function Measured({ label }: { label: string }) {
  const ref = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLButtonElement>(null);
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const observer = new ResizeObserver(() => setWidth(el.clientWidth));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  return (
    <div ref={ref} className="w-full">
      <button type="button" ref={field} onClick={() => field.current?.focus()}>
        {label}
      </button>
      <span>{width > 200 ? "wide" : "narrow"}</span>
    </div>
  );
}

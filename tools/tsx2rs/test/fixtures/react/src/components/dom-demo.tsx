// DOM uses of each kind, for the primitive analysis's tests: a part found by
// a query (kind a), a size followed with ResizeObserver and a key listener
// (kind b), a timer (kind b).
import { useEffect, useRef, useState } from "react";

export function DomDemo({ onClose }: { onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const observer = new ResizeObserver(() => setWidth(el.clientWidth));
    observer.observe(el);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => {
      observer.disconnect();
      window.removeEventListener("keydown", onKey);
    };
  }, [onClose]);
  useEffect(() => {
    const title = ref.current?.querySelector("[data-slot=title]");
    const timer = setTimeout(() => title?.setAttribute("data-ready", ""), 100);
    return () => clearTimeout(timer);
  }, []);
  return (
    <div ref={ref}>
      <span data-slot="title">{width}</span>
    </div>
  );
}

// A box wide by its own width, for the back end's tests: a state its
// ResizeObserver sets from the element's width against the root's font size
// (nsh's on_layout), shown to the elements inside it as its group's
// `data-wide` (`group-data-wide/fold:`), and a struct's nodes (its `children`
// among them), as agentui's AuthPage is.
import { useLayoutEffect, useRef, useState, type ReactNode } from "react";

/** Its side's nodes, in data: a title and more (`children`, a field of its own). */
export type FoldSide = { title?: ReactNode; children?: ReactNode };

export function Fold({ side, children }: { side?: FoldSide; children?: ReactNode }) {
  const own = useRef<HTMLDivElement>(null);
  const [wide, setWide] = useState(false);
  useLayoutEffect(() => {
    const element = own.current;
    if (!element) return;
    const measure = () => {
      const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
      setWide(element.clientWidth >= 30 * rem);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return (
    <div data-wide={wide || undefined} className="group/fold w-full">
      <div ref={own} className="flex w-full flex-col group-data-wide/fold:flex-row">
        <div data-slot="fold-mark" className="h-8 w-8 group-data-wide/fold:w-16" />
        {side && (
          <div data-slot="fold-side">
            {side.title}
            {side.children}
          </div>
        )}
        {children}
      </div>
    </div>
  );
}

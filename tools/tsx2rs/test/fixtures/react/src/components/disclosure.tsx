// Ids relating two elements, for the back end's tests: a button's
// `aria-controls` naming what an `id` (useId) marks, on an element of no ref
// and on one with a ref of its own, from a host button and from another
// module's component (agentui's ConnectionTarget and panel triggers).
import * as React from "react";

export function Disclosure({ title, children }: { title: string; children?: React.ReactNode }) {
  const [open, setOpen] = React.useState(false);
  const id = React.useId();
  return (
    <div className="flex flex-col gap-1">
      <button type="button" aria-expanded={open} aria-controls={id} onClick={() => setOpen(!open)}>
        {title}
      </button>
      <div id={id} className="p-2">
        {children}
      </div>
    </div>
  );
}

export function Reveal({ words }: { words: string }) {
  const [whole, setWhole] = React.useState(false);
  const id = React.useId();
  const box = React.useRef<HTMLParagraphElement>(null);
  return (
    <div className="flex gap-1">
      <p ref={box} id={id} className="min-w-0 flex-1">
        {words}
      </p>
      <More aria-controls={id} onClick={() => setWhole(!whole)} />
    </div>
  );
}

export function More({ onClick }: { onClick?: () => void }) {
  return (
    <button type="button" onClick={onClick}>
      More
    </button>
  );
}

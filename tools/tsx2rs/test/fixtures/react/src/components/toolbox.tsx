// A toolbar frame and a caller giving it JSX, for the core's tests: an
// element given to a slot always, one given while a callback is given, and
// one while a value and a flag hold.
import type { ReactNode } from "react";

export function ToolFrame({ start, tools, controls }: { start?: ReactNode; tools?: ReactNode; controls?: ReactNode }) {
  return (
    <div className="flex flex-col">
      <div className="flex items-center gap-2">
        {start}
        {tools && <div className="flex gap-0.5 rounded-full px-1">{tools}</div>}
      </div>
      {controls && <div className="flex border-t">{controls}</div>}
    </div>
  );
}

export function Toolbox({ name, busy, onNew }: { name: string; busy?: boolean; onNew?: () => void }) {
  return (
    <ToolFrame
      start={<span className="font-medium">{name}</span>}
      tools={onNew && <button onClick={onNew}>New</button>}
      controls={busy && name !== "" && (
        <>
          <span>Busy</span>
          <span>{name}</span>
        </>
      )}
    />
  );
}

/** An image by its URL, decorative, covering its box; and one named. */
export function Thumb({ src, label }: { src: string; label?: string }) {
  return (
    <div className="flex size-12 overflow-hidden">
      <img src={src} alt="" draggable={false} className="size-full object-cover" />
      {label && <img src={src} alt={label} className="size-6 object-contain" />}
    </div>
  );
}

/** A menu that places what it is given in its own column. */
export function ToolMenu({ children }: { children?: ReactNode }) {
  return <div className="flex flex-col gap-1">{children}</div>;
}

/** An app's slot among other children given to another component (, "A slot among
 * another component's children"). */
export function ToolMore({ menu, count }: { menu?: ReactNode; count: number }) {
  return (
    <ToolMenu>
      {count > 0 && <span>{count}</span>}
      {menu}
    </ToolMenu>
  );
}

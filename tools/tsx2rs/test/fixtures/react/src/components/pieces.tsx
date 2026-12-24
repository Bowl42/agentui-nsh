// A list of elements built by statements during render, for the core's
// tests: a forEach pushing keyed rows (its return going on to the next
// item), a for-of pushing strings, an element pushed under a condition, a
// `let` the JSX reads, and a return among the statements. Its row is
// exported through `memo`, under the component's own name.
import { memo, type ReactNode } from "react";

import { cn } from "@/lib/utils";

type Task = { id: string; title: string; done: boolean };

function PiecesRow({ title, done }: { title: string; done: boolean }) {
  return (
    <div className={cn("flex gap-2", done && "opacity-50")}>
      <span>{title}</span>
    </div>
  );
}

const MemoPiecesRow = memo(PiecesRow);

export function Pieces({ tasks, heading }: { tasks: Task[]; heading?: string }) {
  const parts: ReactNode[] = [];
  let open = 0;
  if (heading) parts.push(<h2 key="heading">{heading}</h2>);
  tasks.forEach((task, index) => {
    if (task.done) return;
    open++;
    parts.push(<MemoPiecesRow key={task.id} title={`${index + 1}. ${task.title}`} done={task.done} />);
  });
  for (const task of tasks) {
    if (task.done) parts.push(task.title);
  }
  if (tasks.length === 0) return <span>Nothing yet</span>;
  return (
    <div className="flex flex-col gap-1">
      {parts}
      <span>{open} open</span>
    </div>
  );
}

export { MemoPiecesRow as PiecesRow };

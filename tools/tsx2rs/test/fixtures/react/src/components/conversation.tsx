// An unbounded list, for the back end's tests: rows keyed by id, which the
// target may make nsh's virtualized List.
import { cn } from "@/lib/utils";

export function Conversation({ messages }: { messages: { id: string; text: string; mine: boolean }[] }) {
  return (
    <div className="flex h-full flex-col gap-2 px-4 py-2">
      {messages.map((m) => (
        <div key={m.id} className={cn("px-3 py-2 text-sm", m.mine && "self-end bg-muted")}>
          {m.text}
        </div>
      ))}
    </div>
  );
}

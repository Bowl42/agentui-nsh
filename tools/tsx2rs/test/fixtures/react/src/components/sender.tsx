// HTML's form, for the core's tests: agentui's composer, composer-queue and
// model-picker submit a `<form onSubmit>` with Return in a field and with a
// `type="submit"` button, inside it or naming it with `form` from outside.
import { useState, type ReactNode } from "react";

export function Sender({ onSend, children }: { onSend?: () => void; children?: ReactNode }) {
  const [sent, setSent] = useState(0);
  return (
    <div className="flex flex-col gap-2">
      <form
        id="sender-form"
        className="flex gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          setSent((n) => n + 1);
          onSend?.();
        }}
      >
        <input aria-label="Message" />
        <button type="submit">Send</button>
        {children}
      </form>
      <button type="submit" form="sender-form">
        Send from outside
      </button>
      <button type="button">Not a submit</button>
      <span>Sent {sent}</span>
    </div>
  );
}

export function NestedForm({ onSend }: { onSend?: () => void }) {
  return (
    <div className="flex flex-col">
      <span>Before</span>
      <form onSubmit={() => onSend?.()}>
        <button type="submit">Go</button>
      </form>
    </div>
  );
}

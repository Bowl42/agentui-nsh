// Async work on plain React, for the core's tests: an async handler with
// try/catch/finally around an awaited promise, and a promise chain with
// then(ok, failed), both as nsh tasks that end with the component.
import { useState } from "react";

export function Copier({ text }: { text: string }) {
  const [state, setState] = useState<"idle" | "copied" | "failed">("idle");
  const [busy, setBusy] = useState(false);
  async function save() {
    setBusy(true);
    try {
      await navigator.clipboard.writeText(text);
      setState("copied");
    } catch {
      setState("failed");
    } finally {
      setBusy(false);
    }
  }
  return (
    <div className="flex flex-col gap-2">
      <button
        type="button"
        onClick={() => {
          Promise.resolve()
            .then(() => navigator.clipboard.writeText(text))
            .then(
              () => setState("copied"),
              () => setState("failed")
            );
        }}
      >
        Copy
      </button>
      <button type="button" onClick={save}>
        Save
      </button>
      {state === "copied" && <span>Copied</span>}
      {state === "failed" && <span>Failed</span>}
      {busy && <span>Busy</span>}
    </div>
  );
}

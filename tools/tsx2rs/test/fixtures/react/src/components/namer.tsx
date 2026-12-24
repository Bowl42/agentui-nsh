// Awaiting a callback prop, for the core's tests: agentui's folder picker
// awaits `onCreateFolder(parent, name)` (a promise the app returns), shows
// it pending, and shows a rejection's message.
import { useState } from "react";

export function Namer({ parent, onCreate }: { parent: string; onCreate?: ((parent: string, name: string) => Promise<void> | void) | undefined }) {
  const [name, setName] = useState(" untitled ");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [created, setCreated] = useState(false);
  async function create() {
    if (pending) return;
    setPending(true);
    try {
      await onCreate?.(parent, name.trim());
      setCreated(true);
    } catch (reason) {
      setError(reason instanceof Error && reason.message ? reason.message : "Could not create it");
    } finally {
      setPending(false);
    }
  }
  return (
    <div className="flex flex-col gap-2">
      <button type="button" onClick={create}>
        Create
      </button>
      <button type="button" onClick={() => setName(" notes ")}>
        Rename
      </button>
      {pending && <span>Creating</span>}
      {created && <span>Created</span>}
      {error && <span>{error}</span>}
    </div>
  );
}

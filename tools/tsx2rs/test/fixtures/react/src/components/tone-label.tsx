// Reads tone.tsx's context through its hook, from another file.
import { useTone } from "@/components/tone";

export function ToneLabel({ text }: { text: string }) {
  const tone = useTone();
  return <span>{tone === "loud" ? `${text}!` : text}</span>;
}

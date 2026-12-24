// Made-up conversations with messages of very different heights: one line,
// several paragraphs, and code blocks that fold open and closed.
import { type Signal, signal } from "nsh";

export type Message = {
  id: string;
  role: "user" | "assistant";
  /** Grows while a reply streams. */
  body: Signal<string>;
  /** Lines of a code block, if the message has one. */
  code: string[] | null;
  /** The code block shows all its lines (else the first three). */
  open: Signal<boolean>;
};

const words =
  "acme build deploy sam reviewed the config for example.com and the linux-box runner kept the cache warm while tests ran in ~/code/app".split(
    " ",
  );

// A small deterministic generator, so every run has the same heights.
function random(seed: number) {
  let s = seed >>> 0 || 1;
  return () => {
    s ^= s << 13;
    s ^= s >>> 17;
    s ^= s << 5;
    return (s >>> 0) / 4294967296;
  };
}

function sentence(next: () => number, count: number) {
  const out: string[] = [];
  for (let i = 0; i < count; i++) out.push(words[Math.floor(next() * words.length)]);
  return `${out.join(" ")}.`;
}

export function makeMessage(conversation: string, n: number): Message {
  const next = random(n * 7919 + conversation.length * 104729);
  const role = n % 2 === 0 ? "user" : "assistant";
  // Users write a line or two; replies run from a line to several paragraphs.
  const paragraphs = role === "user" ? 1 : 1 + Math.floor(next() * 4);
  const body: string[] = [];
  for (let p = 0; p < paragraphs; p++) body.push(sentence(next, 6 + Math.floor(next() * 40)));
  const hasCode = role === "assistant" && next() < 0.35;
  const code = hasCode
    ? Array.from({ length: 8 + Math.floor(next() * 10) }, (_, i) => `  step ${i + 1}: run acme --target linux-box`)
    : null;
  return {
    id: `${conversation}-${n}`,
    role,
    body: signal(`#${n} ${body.join("\n\n")}`),
    code,
    open: signal(false),
  };
}

/** Messages `from` to `to` (exclusive), oldest first. */
export function makeRange(conversation: string, from: number, to: number) {
  const out: Message[] = [];
  for (let n = from; n < to; n++) out.push(makeMessage(conversation, n));
  return out;
}

/** A conversation's store: what a backend would hand the view. */
export type Conversation = {
  name: string;
  messages: Signal<Message[]>;
  /** The number of the oldest message loaded. */
  oldest: number;
};

export function makeConversation(name: string, first: number, last: number): Conversation {
  return { name, messages: signal(makeRange(name, first, last)), oldest: first };
}

export const streamChunk = " streaming acme output for sam on linux-box";

// Class report: every class string a shadcn-style library uses, how each token
// maps to nsh's typed style methods, what nsh's own class parser says about
// it, and the CSS-only constructs with how each resolves.
import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Counts, Inventory } from "../../core/inventory.ts";
import type { ClassTokenInfo, Pack } from "../../core/pack.ts";

const tool = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** How each CSS-only construct resolves for nsh: the rule the back end applies. */
export const resolutions: Record<string, { rule: string; sound: "rule" | "partly" | "override" }> = {
  "arbitrary-selector": { rule: "Styles a descendant (`[&_svg]:size-4`, `*:`, `[a]:hover:`): moved onto that child: an icon slot's size/tone props, the link variant of the element (`[a]:` → the Link branch), a known child in the same JSX. A descendant passed in as children cannot be reached: override.", sound: "partly" },
  has: { rule: "The parent styled by what it contains (`has-data-[icon=inline-end]:pr-1`): a condition on the prop that renders that child (`props.iconEnd ? pr_1 : ..`), known in the same component.", sound: "rule" },
  "data-variant": { rule: "A primitive's state attribute (`data-open:`, `data-[side=top]:`, `data-disabled:`): the nsh-base element's own state variant (`.expanded(..)`, `.selected(..)`, `.disabled_style(..)`) or `style_when` on the state signal; `data-[slot=x]` is a part's identity, resolved to the part.", sound: "rule" },
  "aria-variant": { rule: "`aria-invalid:`, `aria-expanded:`, `aria-selected:`: the element's accessibility state, which nsh's states follow (`.expanded(..)`, `.selected(..)`; invalid via `style_when`).", sound: "rule" },
  "group-data": { rule: "A group's state (`group-data-[collapsible=icon]/sidebar:hidden`, `group-has-*`): the owner's state as a context or prop the part reads in `style_when`.", sound: "rule" },
  "pseudo-element": { rule: "`before:`/`after:` boxes and `content-[…]`: real child views (a hit area, a divider); `placeholder:` and `selection:` colors are Input props.", sound: "partly" },
  breakpoint: { rule: "`sm:`/`md:`/`max-sm:`: by `platform.idiom` (phone, pad, desktop), not window width; a true width condition reads `window_size()`.", sound: "rule" },
  "container-query": { rule: "`@container` / `@md:`: the container's width from `on_layout` into a signal, then `style_when`.", sound: "partly" },
  position: { rule: "`first:`/`last:`/`odd:`: the index of the `each` row, or the position known in the JSX.", sound: "rule" },
  media: { rule: "`motion-reduce:` → `reduce_motion()`; `pointer-coarse:`/`pointer-fine:` → `platform.idiom`; `forced-colors:`/`print:`/`supports-*` → dropped.", sound: "rule" },
  "pseudo-class": { rule: "`open:`, `invalid:`, `empty:`, `in-*`, `not-*`: the matching state signal; `empty:` is a condition on the content.", sound: "partly" },
  "css-variable": { rule: "`[--x:…]`, `bg-(--x)`, `origin-(--transform-origin)`: theme tokens (`theme().number(..)`/`.color(..)`); a primitive's variables (`--transform-origin`, `--available-height`, `--anchor-width`) are its nsh-base element's own placement; a variable set for children is a context.", sound: "partly" },
  "css-function": { rule: "`color-mix()`, `calc()` in a class: evaluated when the theme is generated (as scripts/theme.ts does) into a token, or computed in Rust.", sound: "rule" },
  "enter-exit-animation": { rule: "tw-animate-css (`animate-in fade-in-0 zoom-in-95 slide-in-from-top-2`): the overlay's entrance and exit motion (nsh's motions), which the nsh-base element owns.", sound: "rule" },
  "child-selector": { rule: "`space-x-*`/`divide-y`: `gap`, and separators between rows.", sound: "rule" },
  "intrinsic-size": { rule: "`w-fit` → `self_start` (no stretch); `h-screen`/`h-dvh`/`max-h-dvh` → `window_size()`; `min-w-max`/`w-max` → no flex shrink.", sound: "rule" },
  "sr-only": { rule: "Text for screen readers only: the element's `accessibility_label`, or a hidden text.", sound: "rule" },
  "touch-action": { rule: "`touch-none`/`touch-pan-*`: the gesture's own props (a pan responder claims the touch); else dropped.", sound: "partly" },
  "position-fixed": { rule: "`fixed`: an Overlay.", sound: "rule" },
  "display-contents": { rule: "`contents`: the element is dropped and its children placed in the parent.", sound: "rule" },
  "display-table": { rule: "`table`: nsh-base's Table.", sound: "rule" },
  "list-marker": { rule: "`list-disc`/`list-decimal`: a bullet or number text before each row.", sound: "rule" },
  "arbitrary-property": { rule: "`[prop:value]`: the typed method for that property when there is one, else dropped with a todo.", sound: "partly" },
  "background-image": { rule: "A CSS background pattern: an image asset or a Canvas.", sound: "override" },
  order: { rule: "`order-*`: the children placed in that order in the JSX (static), or by the condition that reorders them.", sound: "rule" },
  peer: { rule: "`peer-*:` (a sibling's state): a signal shared by the two siblings.", sound: "rule" },
};

export interface ParserVerdicts {
  verdict: Map<string, "known" | "ignored" | "unknown">;
  source: string;
}

/** nsh-core's own verdict for each token, from the classcheck binary (cargo build --release in tools/tsx2rs/classcheck). */
export function parserVerdicts(tokens: string[], theme?: string): ParserVerdicts | undefined {
  const bin = join(tool, "classcheck", "target", "release", "tsx2rs-classcheck");
  if (!existsSync(bin)) return undefined;
  const out = execFileSync(bin, theme ? [theme] : [], { input: tokens.join("\n"), encoding: "utf8", maxBuffer: 1 << 26 });
  const verdict = new Map<string, "known" | "ignored" | "unknown">();
  for (const line of out.split("\n")) {
    const [t, v] = line.split("\t");
    if (t) verdict.set(t, v as "known");
  }
  return { verdict, source: "nsh-core 0.8 tailwind::parse" };
}

const pct = (a: number, b: number) => (b ? `${((100 * a) / b).toFixed(1)}%` : "-");
const code = (s: string) => `\`${s.replace(/`/g, "'")}\``;

export function classesReport(source: string, inv: Inventory, packs: Pack[], key?: { constructTotals: { nsh: Counts } }, theme?: string): string {
  const analyzer = packs.find((p) => p.classToken)!.classToken!;
  const occurrences: Counts = {};
  for (const s of inv.classStrings) for (const t of s.value.split(/\s+/).filter(Boolean)) occurrences[t] = (occurrences[t] ?? 0) + 1;
  const unique = Object.keys(occurrences).sort();
  const infos = new Map<string, ClassTokenInfo>(unique.map((t) => [t, analyzer(t)]));
  const total = Object.values(occurrences).reduce((a, b) => a + b, 0);
  const byStatus: Record<string, { occ: number; uniq: number }> = {};
  for (const t of unique) {
    const s = infos.get(t)!.status;
    const e = (byStatus[s] ??= { occ: 0, uniq: 0 });
    e.occ += occurrences[t];
    e.uniq++;
  }
  const parser = parserVerdicts(unique, theme);
  const L: string[] = [];
  L.push("# Tailwind classes → nsh typed styles", "");
  L.push(`Generated by \`node tools/tsx2rs/src/cli.ts classes\` from ${source}. Do not edit by hand.`, "");
  L.push(
    "Every class string in the library (literals in JSX, `cn(...)` arguments, cva variants, class constants and the literal parts of templates) is split into tokens, and each token into its variants and utility. The utility maps to a method of nsh-core's `Styled` trait (the list is read from the crate by `scripts/nsh-styles.ts`), an element prop, nothing (accepted and ignored natively), or a CSS-only construct. Variants that nsh's builders type (`hover`, `active`, `focus-visible`, `dark`, `disabled`, `group-hover`, `aria-expanded`, ...) wrap the method (`.hover(|s| s.bg(..))`).",
    "",
  );
  L.push("## Headline", "");
  L.push(`- ${inv.classStrings.length} class strings, ${total} tokens, ${unique.length} distinct.`);
  L.push("", "| Status | Tokens | Share | Distinct | Meaning |", "|---|---:|---:|---:|---|");
  const meaning: Record<string, string> = {
    typed: "a typed style method",
    variant: "a typed method under a typed state (`.hover(|s| ..)`)",
    prop: "an element prop or element choice (a Scroll, a Text's line count)",
    ignored: "no effect natively (`block`, `isolate`, `antialiased`)",
    "css-only": "a construct nsh's typed styles lack (below)",
    unknown: "not mapped yet",
  };
  for (const s of ["typed", "variant", "prop", "ignored", "css-only", "unknown"]) {
    const e = byStatus[s] ?? { occ: 0, uniq: 0 };
    L.push(`| ${s} | ${e.occ} | ${pct(e.occ, total)} | ${e.uniq} | ${meaning[s]} |`);
  }
  L.push("");
  // nsh's parser.
  L.push("## nsh's own class parser", "");
  L.push(
    "nsh-core resolves the TSX `class` prop natively: `nsh_core::tailwind::parse(&Theme, &str) -> ClassList` is public, keeps the tokens it does not know in `ClassList::unknown()`, and is what `.app_class(..)` applies to a Rust element (after its typed styles, with the theme, `dark:` and the states). So the parser is reusable in two ways: as an oracle (tools/tsx2rs/classcheck asks it about every token, with the library's theme tokens), and as a fallback in the output (a token with no typed method but known to the parser can stay a class string on `.app_class(..)`). It is not a table that maps classes to typed methods: it lowers classes to the same internal rules the typed methods record, so the typed mapping is this tool's (checked against the parser).",
    "",
  );
  if (parser) {
    const cross: Record<string, Record<string, number>> = {};
    for (const t of unique) {
      const s = infos.get(t)!.status;
      const v = parser.verdict.get(t) ?? "unknown";
      (cross[s] ??= {})[v] = (cross[s]?.[v] ?? 0) + occurrences[t];
    }
    L.push(`Verdicts of ${parser.source} (token occurrences):`, "");
    L.push("| This tool | nsh: known | nsh: ignored | nsh: unknown |", "|---|---:|---:|---:|");
    for (const s of ["typed", "variant", "prop", "ignored", "css-only", "unknown"]) {
      const c = cross[s] ?? {};
      L.push(`| ${s} | ${c.known ?? 0} | ${c.ignored ?? 0} | ${c.unknown ?? 0} |`);
    }
    const typedUnknown = unique.filter((t) => ["typed", "variant"].includes(infos.get(t)!.status) && parser.verdict.get(t) === "unknown");
    const cssKnown = unique.filter((t) => infos.get(t)!.status === "css-only" && parser.verdict.get(t) === "known");
    const cssKnownOcc = cssKnown.reduce((n, t) => n + occurrences[t], 0);
    const cssOcc = byStatus["css-only"]?.occ ?? 0;
    L.push("");
    L.push(`- CSS-only tokens the parser knows (could stay on \`.app_class(..)\`): ${cssKnown.length} distinct, ${cssKnownOcc} of ${cssOcc} occurrences (${pct(cssKnownOcc, cssOcc)}).`);
    L.push(`- Tokens this tool types but the parser does not know (the library's own utilities, tokens the theme names differently, or a mapping to check): ${typedUnknown.length} distinct. First: ${typedUnknown.slice(0, 25).map(code).join(", ")}.`);
    L.push("");
  } else {
    L.push("_The classcheck binary is not built (`cargo build --release` in tools/tsx2rs/classcheck), so the parser's verdicts are left out._", "");
  }
  // Dynamic classes.
  L.push("## Static and dynamic class expressions", "");
  L.push("How `className` is given in JSX (each is lowered differently: a literal to a fixed chain, `cn(...)` with conditions to `.when(..)`/`style_when(..)`, a cva call to a `match` on the variant enum):", "");
  L.push("| Form | Count |", "|---|---:|");
  for (const [k, v] of Object.entries(inv.totals["class-expr"] ?? {}).sort((a, b) => b[1] - a[1])) L.push(`| ${k} | ${v} |`);
  L.push("");
  L.push(`Class strings inside templates (\`\${..}\` parts are dynamic): ${inv.classStrings.filter((s) => s.dynamic).length}. Tokens built at run time (\`w-[\${n}px]\`) cannot be typed: they become a typed method with a computed argument when the template is a single utility, else \`.app_class(format!(..))\`.`, "");
  // CSS-only constructs.
  const constructs: Record<string, { occ: number; tokens: Set<string>; known: number }> = {};
  for (const t of unique) {
    const i = infos.get(t)!;
    if (i.status !== "css-only" || !i.construct) continue;
    const e = (constructs[i.construct] ??= { occ: 0, tokens: new Set(), known: 0 });
    e.occ += occurrences[t];
    e.tokens.add(t);
    if (parser?.verdict.get(t) === "known") e.known += occurrences[t];
  }
  L.push("## CSS-only constructs", "");
  L.push("Constructs nsh's typed styles have no method for, by occurrences; \"nsh parser\" is the share of them `tailwind::parse` knows (an `.app_class` fallback); \"left in the port\" is how many of that construct remain in the TSX port's classes, which nsh resolves natively there. The rule is how the back end lowers it, read from the TSX port.", "");
  L.push("| Construct | Tokens | Distinct | nsh parser | Left in the port | Example | Resolution | Soundness |", "|---|---:|---:|---:|---:|---|---|---|");
  for (const [c, e] of Object.entries(constructs).sort((a, b) => b[1].occ - a[1].occ)) {
    const r = resolutions[c] ?? { rule: c.startsWith("variant:") ? "An unrecognised variant: manual." : "Manual.", sound: "override" as const };
    const ex = [...e.tokens].sort((a, b) => occurrences[b] - occurrences[a]).slice(0, 2).map(code).join(", ");
    L.push(`| ${c} | ${e.occ} | ${e.tokens.size} | ${parser ? pct(e.known, e.occ) : "-"} | ${key?.constructTotals.nsh[c] ?? 0} | ${ex} | ${r.rule} | ${r.sound} |`);
  }
  L.push("");
  // Unmapped.
  const unknownTokens = unique.filter((t) => infos.get(t)!.status === "unknown").sort((a, b) => occurrences[b] - occurrences[a]);
  L.push("## Unmapped tokens", "");
  L.push(`${unknownTokens.length} distinct tokens, ${byStatus.unknown?.occ ?? 0} occurrences, have no mapping yet. The most used:`, "");
  L.push(unknownTokens.slice(0, 80).map((t) => `${code(t)} ${occurrences[t]}`).join(", "), "");
  // Mapped examples.
  L.push("## Mapped: the most used tokens", "");
  L.push("| Token | Count | Rust |", "|---|---:|---|");
  for (const t of unique.filter((t) => ["typed", "variant"].includes(infos.get(t)!.status)).sort((a, b) => occurrences[b] - occurrences[a]).slice(0, 60)) {
    L.push(`| ${code(t)} | ${occurrences[t]} | ${infos.get(t)!.rust ? code(infos.get(t)!.rust!) : ""} |`);
  }
  L.push("");
  return `${L.join("\n")}\n`;
}

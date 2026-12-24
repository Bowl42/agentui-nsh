// Rule packs: what a library family adds to the generic React core. A pack is
// data first (pack.json beside it): module categories, class and variant
// helpers, primitives and the nsh element each lowers to, hooks of its own;
// code only where data cannot say it (a class string's analysis).

export interface PrimitiveRule {
  /** The nsh element or Rust constructor it lowers to (`nsh_base::dialog()`), or "" when it has no view (a Portal). */
  nsh: string;
  /** How: "element" (a one-to-one element), "merge" (folded into its parent's element), "drop" (no view, children kept), "manual". */
  how: "element" | "merge" | "drop" | "manual";
  note?: string;
}

export interface HookRule {
  /** The scheme it compiles to (see core/hooks.ts for React's own). */
  scheme: string;
  sound: boolean;
  note?: string;
}

export interface ClassTokenInfo {
  token: string;
  /** The utility without variants. */
  utility: string;
  variants: string[];
  /** typed: a typed style method; variant: a typed method under a state; token: a theme token; prop: an element prop, not a style; none: nothing natively (dropped); css: a CSS-only construct. */
  status: "typed" | "variant" | "prop" | "ignored" | "css-only" | "unknown";
  /** The Rust it lowers to (`.px_4()`, `.hover(|s| s.bg(..))`). */
  rust?: string;
  /** The CSS-only construct, when status is css-only (`arbitrary-selector`, `has`, `data-variant`, ...). */
  construct?: string;
}

export interface Pack {
  name: string;
  /** Module specifier (exact, or a prefix ending in "/" or "*") → category. */
  modules: Record<string, string>;
  /** Functions that join class strings (`cn`, `clsx`), as "module#name". */
  classHelpers: string[];
  /** Functions that make variant maps (`cva`), as "module#name". */
  variantHelpers: string[];
  /** "module#Export" or "module#Export.Part" → rule. */
  primitives: Record<string, PrimitiveRule>;
  /** "module#useName" → rule. */
  hooks: Record<string, HookRule>;
  /** Analyses one class token. */
  classToken?(token: string): ClassTokenInfo;
  /** CSS-only constructs that cannot be lowered by a rule (default: a rule can). */
  constructSeverity?: Record<string, "rule" | "override">;
}

/** The first pack's category for `module`, else "external" ("local" for relative and aliased paths). */
export function moduleCategory(packs: Pack[], module: string, localPrefixes: string[] = ["./", "../", "@/"]): string {
  if (localPrefixes.some((p) => module.startsWith(p))) return "local";
  for (const pack of packs) if (pack.modules[module]) return pack.modules[module];
  // The longest prefix wins, whichever pack has it.
  let best: [number, string] | undefined;
  for (const pack of packs) {
    for (const [pattern, category] of Object.entries(pack.modules)) {
      const prefix = pattern.replace(/\*$/, "");
      if ((pattern.endsWith("/") || pattern.endsWith("*")) && module.startsWith(prefix) && (!best || prefix.length > best[0])) best = [prefix.length, category];
    }
  }
  return best?.[1] ?? "external";
}

export function findPrimitive(packs: Pack[], module: string, path: string): PrimitiveRule | undefined {
  for (const pack of packs) {
    const exact = pack.primitives[`${module}#${path}`];
    if (exact) return exact;
    const head = path.split(".")[0];
    const any = pack.primitives[`${module}#${head}.*`] ?? pack.primitives[`${module}#*`];
    if (any) return any;
  }
  return undefined;
}

export function findHook(packs: Pack[], module: string, name: string): HookRule | undefined {
  for (const pack of packs) {
    const r = pack.hooks[`${module}#${name}`] ?? pack.hooks[`*#${name}`];
    if (r) return r;
  }
  return undefined;
}

export function isHelper(list: string[], module: string, name: string): boolean {
  return list.includes(`${module}#${name}`);
}

// Lowered class tokens → a typed style chain (docs/porting-rust.md,
// "Classes → typed styles"): element states outermost, refinement states
// (`dark`, `selected`, …) nested inside; static declarations as calls on the
// element, prop-dependent ones in `style_with`; within one state a static
// call that a bound one overrides moves into the same `style_with`.
import type { Arg, Call, Lowered } from "../../packs/shadcn/lower.ts";

/** How the target crate writes theme values. */
export interface ValueWriter {
  /** A color token: `color::muted` (static: a function) or `color::muted()` (bound: a value). */
  color(token: string, bound: boolean, opacity?: number): string;
  /** A number token as the argument of `method` (`rounded` → `radius_md()`). */
  number(token: string, method: string, bound: boolean): string;
  /** An enum's variant names, when the emitter knows it (an exhaustive `match` needs no `_`). */
  variantsOf?(enumName: string): string[] | undefined;
}

/** A part of an element's style: a lowered token, maybe under a condition (a Rust bool read in a binding). */
export interface StylePart {
  lowered: Lowered;
  when?: string;
}

/** A call into a method of a variant enum: `variant().style(s)` per element state. */
export interface VariantCall {
  /** Element state ("" for none) → the Rust expression that styles `s` (`props.variant.get().hover_style(s)`). */
  states: Record<string, string>;
  /** The same for its text classes, which an inner text element takes. */
  text?: Record<string, string>;
  /** The text size it sets, as an `Option` expression. */
  size?: string;
}

export function writeArgs(args: Arg[], method: string, bound: boolean, w: ValueWriter): string {
  return args
    .map((a) => {
      // A value read reactively (`move || px(..)`): inside a bound style, the value itself (the
      // binding reads it).
      if (a.k === "const") return bound ? a.rust.replace(/^move \|\| /, "") : a.rust;
      if (a.k === "color") return w.color(a.token, bound, a.opacity);
      return w.number(a.token, method, bound);
    })
    .join(", ");
}

export function writeCall(c: Call, bound: boolean, w: ValueWriter, then?: Call): string {
  return `.${c.method}(${writeArgs(c.args, c.method, bound, w)})${then ? writeCall(then, bound, w) : ""}`;
}

/** Calls nested under refinement states, consecutive runs with the same path merged. */
export function nest(items: { refine: string[]; call: string }[], clash: Set<string> = new Set()): string {
  let out = "";
  let i = 0;
  while (i < items.length) {
    const path = items[i].refine;
    if (!path.length) {
      out += items[i].call;
      i++;
      continue;
    }
    const head = path[0];
    const run: { refine: string[]; call: string }[] = [];
    while (i < items.length && items[i].refine[0] === head) {
      run.push({ refine: items[i].refine.slice(1), call: items[i].call });
      i++;
    }
    // A state the element also has as a prop setter (a checkbox's `checked`): nested in a refinement.
    // A named group's state carries its name first (`group_hover_named("x",`).
    if (head.endsWith(",")) out += `.${head} |s| s${nest(run)})`;
    else out += clash.has(head) ? `.style_with(|s| s.${head}(|s| s${nest(run)}))` : `.${head}(|s| s${nest(run)})`;
  }
  return out;
}

function boundBody(parts: StylePart[], variantExprs: string[], w: ValueWriter, base: StylePart[] = []): string {
  // Every part on one enum prop's value: a `match` on it.
  const eq = parts.map((p) => p.when?.match(/^(props\.\w+\.get\(\)) == ([\w:]+)$/));
  if (!variantExprs.length && !base.length && parts.length && eq.every((m) => m && m[1] === eq[0]![1])) {
    const arms = new Map<string, StylePart[]>();
    parts.forEach((p, i) => arms.set(eq[i]![2], [...(arms.get(eq[i]![2]) ?? []), p]));
    const text = [...arms].map(([v, ps]) => `${v} => s${nest(ps.map((p) => ({ refine: p.lowered.refine, call: writeCall(p.lowered.call!, true, w, p.lowered.then) })))},`);
    const enumName = eq[0]![2].split("::")[0];
    const all = w.variantsOf?.(enumName);
    const exhaustive = !!all && all.every((v) => arms.has(`${enumName}::${v}`));
    return `match ${eq[0]![1]} { ${text.join(" ")} ${exhaustive ? "" : "_ => s,"} }`;
  }
  // Group consecutive parts with the same condition.
  const lines: string[] = [];
  // The theme's values the element always takes: before the variants and conditions that override them.
  if (base.length) lines.push(`let s = s${nest(base.map((p) => ({ refine: p.lowered.refine, call: writeCall(p.lowered.call!, true, w, p.lowered.then) })))};`);
  for (const v of variantExprs) lines.push(`let s = ${v.replace(/\(s\)$/, "(s)")};`);
  let i = 0;
  while (i < parts.length) {
    const when = parts[i].when;
    const run: StylePart[] = [];
    while (i < parts.length && parts[i].when === when) run.push(parts[i++]);
    const chain = nest(run.map((p) => ({ refine: p.lowered.refine, call: writeCall(p.lowered.call!, true, w, p.lowered.then) })));
    lines.push(when ? `let s = if ${when} { s${chain} } else { s };` : `let s = s${chain};`);
  }
  if (!lines.length) return "s";
  // `let s = X; s` → `X`.
  const last = lines.pop()!;
  const tail = last.replace(/^let s = /, "").replace(/;$/, "");
  return lines.length ? `{ ${lines.join(" ")} ${tail} }` : tail;
}

/**
 * The style calls of one element: static calls first, then `style_with`,
 * then one block per element state.
 */
export function styleChain(parts: StylePart[], variants: VariantCall[], w: ValueWriter, clash: Set<string> = new Set()): string {
  const typed = parts.filter((p) => p.lowered.status === "typed" && p.lowered.call);
  const order = ["", "hover", "active", "focus", "focus_visible", "focus_within", "disabled_style"];
  const byState = new Map<string, StylePart[]>();
  for (const p of typed) {
    const k = p.lowered.element ?? "";
    if (!byState.has(k)) byState.set(k, []);
    byState.get(k)!.push(p);
  }
  for (const v of variants) for (const k of Object.keys(v.states)) if (!byState.has(k)) byState.set(k, []);
  let out = "";
  for (const state of [...byState.keys()].sort((a, b) => order.indexOf(a) - order.indexOf(b))) {
    const list = byState.get(state)!;
    const vexprs = variants.map((v) => v.states[state]).filter((x): x is string => !!x);
    let statics = list.filter((p) => !p.when);
    let bound = list.filter((p) => p.when);
    // A bound call overriding a static one of the same method: the static ones bind too, before
    // the variants and conditions (as the theme's values do), which override them as their
    // variants outrank a plain class in CSS.
    let forced: StylePart[] = [];
    if (vexprs.length || bound.length) {
      const boundMethods = new Set(bound.map((p) => p.lowered.call!.method));
      if (statics.some((p) => boundMethods.has(p.lowered.call!.method))) {
        // The element's run-time classes (`app_class`) are the element's, never a style's; a style
        // function (`style_with`, made once: its state is the element's) is never made again in one.
        const own = (p: StylePart) => p.lowered.call!.method === "app_class" || p.lowered.call!.method === "style_with";
        forced = statics.filter((p) => !own(p));
        statics = statics.filter(own);
      }
    }
    // Calls reading the theme (a color or number token) each need a binding of their own; one
    // binding for all of a state's (with its prop-dependent ones) costs less to mount (rows.rs).
    // A theme value a constant reads (a shadow's layers, which follow the appearance) binds too.
    const reads = (c?: Call) => !!c && c.args.some((a) => a.k === "color" || a.k === "number" || (a.k === "const" && /theme::shadow|style::shadow_/.test(a.rust)));
    let themed = [...forced, ...statics.filter((p) => reads(p.lowered.call) || reads(p.lowered.then))];
    // A static call overriding a property a themed one sets (`text-base leading-none`: the size's
    // leading, then none) binds with it, in class order: a static one would apply first.
    const methodsOf = (p: StylePart) => [p.lowered.call?.method, p.lowered.then?.method].filter(Boolean);
    const themedMethods = new Set(themed.flatMap(methodsOf));
    const overriding = statics.filter((p) => !themed.includes(p) && methodsOf(p).some((m) => themedMethods.has(m)));
    if (overriding.length) themed = list.filter((p) => themed.includes(p) || overriding.includes(p));
    statics = statics.filter((p) => !themed.includes(p));
    let body = nest(statics.map((p) => ({ refine: p.lowered.refine, call: writeCall(p.lowered.call!, false, w, p.lowered.then) })), state ? new Set() : clash);
    if (bound.length || vexprs.length || themed.length) body += `.style_with(move |s| ${boundBody(bound, vexprs, w, themed)})`;
    if (!body) continue;
    out += state ? `.${state}(|s| s${body})` : body;
  }
  return out;
}

// Tailwind class tokens → typed nsh style calls, as docs/porting-rust.md
// writes them: each token becomes one call (`.px_3()`, `.bg(<color>)`) under
// the states its variants name, with `hover:`/`active:`/`focus*:`/`disabled:`
// outermost and `dark:`, `selected:`, `group-hover:` … nested inside. Colors
// and theme numbers are left as structured arguments so the back end can
// write them for the context (a token function in a static chain, a value
// inside `style_with`). Which crate functions hold a theme's tokens is the
// target's business (`StyleTarget`), so this file names no library.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { splitVariants } from "./tailwind.ts";

const styles: { steps: Record<string, number>; helpers: string[]; states: string[]; methods: Record<string, string> } = JSON.parse(
  readFileSync(join(dirname(fileURLToPath(import.meta.url)), "nsh-styles.json"), "utf8"),
);
export const hasMethod = (m: string) => m in styles.methods;

/** A call's argument. */
export type Arg =
  | { k: "color"; token: string; opacity?: number }
  | { k: "const"; rust: string }
  /** A theme number in points (`--radius-md`), as a length. */
  | { k: "number"; token: string };

export interface Call {
  method: string;
  args: Arg[];
  /** A second call the utility makes (`motion-fade`: its duration, then its curve). */
  then?: Call;
}

/** Element state methods: always the outermost (porting-rust.md, "Variants nest as written"). */
export const elementStates: Record<string, string> = {
  hover: "hover",
  active: "active",
  focus: "focus",
  "focus-visible": "focus_visible",
  "focus-within": "focus_within",
  disabled: "disabled_style",
};
/** StyleRefinement state methods: nested inside the element states. */
export const refinementStates: Record<string, string> = {
  dark: "dark",
  "aria-selected": "selected",
  "aria-expanded": "expanded",
  "aria-pressed": "aria_pressed",
  "aria-checked": "checked",
  checked: "checked",
  indeterminate: "indeterminate",
  "group-hover": "group_hover",
  "group-active": "group_active",
  "group-focus-visible": "group_focus_visible",
  "group-focus-within": "group_focus_within",
};

export interface Lowered {
  token: string;
  /** typed: `call` under `states`; ignored: no effect natively; unsupported: no typed form (with the construct). */
  status: "typed" | "ignored" | "unsupported";
  /** Element state, if any (outermost). */
  element?: string;
  /** Refinement states, outer to inner. */
  refine: string[];
  /** Variants the caller must resolve to a condition (`data-horizontal`, `has-data-[icon=inline-end]`, `in-data-[slot=x]`). */
  conds: string[];
  call?: Call;
  /** A second call the utility makes (text-<size>'s line height). */
  then?: Call;
  /** For unsupported: what it is. */
  reason?: string;
}

const textSizes = new Set(["xs", "sm", "base", "lg", "xl", "2xl", "3xl", "4xl"]);
const weights: Record<string, string> = { thin: "THIN", extralight: "EXTRA_LIGHT", light: "LIGHT", normal: "NORMAL", medium: "MEDIUM", semibold: "SEMIBOLD", bold: "BOLD", extrabold: "EXTRA_BOLD", black: "BLACK" };

/** Keyword utilities with a typed call, beyond `snake(token)` when nsh has that method. */
const keywords: Record<string, Call | null> = {
  flex: { method: "flex_row", args: [] },
  "inline-flex": { method: "flex_row", args: [] },
  "flex-col": { method: "flex_col", args: [] },
  "shrink-0": { method: "flex_shrink_0", args: [] },
  shrink: { method: "flex_shrink", args: [{ k: "const", rust: "1.0" }] },
  grow: { method: "flex_grow", args: [{ k: "const", rust: "1.0" }] },
  "grow-0": { method: "flex_grow", args: [{ k: "const", rust: "0.0" }] },
  "flex-none": { method: "flex_none", args: [], then: { method: "basis", args: [{ k: "const", rust: "Length::Auto" }] } },
  border: { method: "border_1", args: [] },
  "border-t": { method: "border_t", args: [{ k: "const", rust: "px(1.0)" }] },
  "border-b": { method: "border_b", args: [{ k: "const", rust: "px(1.0)" }] },
  "border-l": { method: "border_l", args: [{ k: "const", rust: "px(1.0)" }] },
  "border-r": { method: "border_r", args: [{ k: "const", rust: "px(1.0)" }] },
  "border-s": { method: "border_s", args: [{ k: "const", rust: "px(1.0)" }] },
  "border-e": { method: "border_e", args: [{ k: "const", rust: "px(1.0)" }] },
  "w-px": { method: "w", args: [{ k: "const", rust: "px(1.0)" }] },
  "h-px": { method: "h", args: [{ k: "const", rust: "px(1.0)" }] },
  "max-w-full": { method: "max_w", args: [{ k: "const", rust: "relative(1.0)" }] },
  "pointer-events-none": { method: "pointer_events", args: [{ k: "const", rust: "PointerEvents::None" }] },
  "outline-none": { method: "outline_none", args: [] },
  "w-fit": { method: "self_start", args: [] },
  "aspect-square": { method: "aspect_square", args: [] },
  "aspect-video": { method: "aspect_ratio", args: [{ k: "const", rust: "16.0 / 9.0" }] },
  underline: { method: "underline", args: [] },
  // A view's reaches the texts in it, as CSS's `white-space` does.
  "whitespace-nowrap": { method: "whitespace_nowrap", args: [] },
};
/** Classes that do nothing natively (block layout, text rendering hints, CSS transitions the element owns). */
const ignoredUtilities = new Set([
  "block", "inline-block", "inline", "isolate", "antialiased", "transition-all", "transition-colors",
  "transition-[color,box-shadow]", "bg-clip-padding", "select-none", "font-sans", "flex-col", "text-balance", "break-words",
  "outline-hidden", "touch-manipulation", "wrap-break-word", "wrap-anywhere", "break-all", "text-pretty", "caption-bottom",
]);

/** A color name (`muted`, `primary/80`, `transparent`) → its argument. */
function color(name: string, tokens: Set<string>): Arg | undefined {
  let opacity: number | undefined;
  const slash = name.match(/^(.*)\/(\d+)$/);
  if (slash) {
    name = slash[1];
    opacity = Number(slash[2]) / 100;
  }
  if (name === "transparent") return { k: "const", rust: "AdaptiveColor::TRANSPARENT" };
  // Tailwind's white and black: the same in both appearances.
  if (name === "white" || name === "black") {
    const c = `AdaptiveColor::rgb(${name === "white" ? "0xffffff, 0xffffff" : "0x000000, 0x000000"})`;
    return { k: "const", rust: opacity === undefined ? c : `${c}.opacity(${opacity})` };
  }
  if (tokens.has(name)) return { k: "color", token: name, opacity };
  // CSS's relative color `oklch(from var(--x) L calc(c*K) h)`: the token's hue at that lightness.
  const rel = name.match(/^\[oklch\(from_var\(--([\w-]+)\)_([\d.]+)_calc\(c\*([\d.]+)\)_h\)\]$/);
  if (rel && tokens.has(rel[1])) return { k: "const", rust: `crate::style::oklch_from(crate::theme::color::${rel[1].replace(/-/g, "_")}(), ${Number(rel[2])}, ${Number(rel[3])})` };
  // `color-mix(in oklch, var(--a), var(--b) N%)`.
  const mix = name.match(/^\[color-mix\(in_okl(?:ch|ab),var\(--([\w-]+)\),var\(--([\w-]+)\)_([\d.]+)%\)\]$/);
  if (mix && tokens.has(mix[1]) && tokens.has(mix[2])) return { k: "const", rust: `crate::style::mix(crate::theme::color::${mix[1].replace(/-/g, "_")}(), crate::theme::color::${mix[2].replace(/-/g, "_")}(), ${Number(mix[3]) / 100})` };
  return undefined;
}

/** `x` as the shortest literal that is the same f32 (`1/3` → `0.33333334`). */
function f32Text(x: number): string {
  for (let d = 1; d <= 9; d++) {
    const t = Number(x.toPrecision(d));
    if (Math.fround(t) === Math.fround(x)) return String(t).includes(".") || String(t).includes("e") ? String(t) : `${t}.0`;
  }
  return String(x);
}

function spacing(helper: string, value: string): Call | undefined {
  const step = value.replace(".", "p");
  if (step in styles.steps && hasMethod(`${helper}_${step}`)) return { method: `${helper}_${step}`, args: [] };
  if (value === "full" && hasMethod(`${helper}_full`)) return { method: `${helper}_full`, args: [] };
  // `basis-full`: the whole of the parent (no `basis_full` method; a share of it).
  if (value === "full") return { method: helper, args: [{ k: "const", rust: "relative(1.0)" }] };
  if (value === "px") return { method: helper, args: [{ k: "const", rust: "px(1.0)" }] };
  if (value === "auto") return { method: helper, args: [{ k: "const", rust: "Length::Auto" }] };
  if (/^\d+(\.\d+)?$/.test(value)) return { method: helper, args: [{ k: "const", rust: `px(${(Number(value) * 4).toFixed(1)})` }] };
  const arb = value.match(/^\[(\d+(?:\.\d+)?)px\]$/);
  if (arb) return { method: helper, args: [{ k: "const", rust: `px(${Number(arb[1]).toFixed(1)})` }] };
  // `max-w-[80%]`: a share of the parent.
  const pct = value.match(/^\[(\d+(?:\.\d+)?)%\]$/);
  if (pct) return { method: helper, args: [{ k: "const", rust: `relative(${f32Text(Number(pct[1]) / 100)})` }] };
  // `ml-[calc(--spacing(2)-1px)]`: evaluated (a spacing step is 4pt).
  const calc = value.match(/^\[calc\(--spacing\(([\d.]+)\)([+-])([\d.]+)px\)\]$/);
  if (calc) return { method: helper, args: [{ k: "const", rust: `px(${(Number(calc[1]) * 4 + (calc[2] === "+" ? 1 : -1) * Number(calc[3])).toFixed(1)})` }] };
  const frac = value.match(/^(\d+)\/(\d+)$/);
  if (frac) return { method: helper, args: [{ k: "const", rust: `relative(${f32Text(Number(frac[1]) / Number(frac[2]))})` }] };
  const container: Record<string, number> = { "3xs": 64, "2xs": 72, xs: 80, sm: 96, md: 112, lg: 128, xl: 144, "2xl": 168, "3xl": 192, "4xl": 224, "5xl": 256, "6xl": 288, "7xl": 320 };
  if (/^(max_w|min_w|w)$/.test(helper) && container[value] && hasMethod(`${helper}_${container[value]}`)) return { method: `${helper}_${container[value]}`, args: [] };
  if (/^(max_w|min_w|w)$/.test(helper) && container[value]) return { method: helper, args: [{ k: "const", rust: `px(${(container[value] * 4).toFixed(1)})` }] };
  return undefined;
}

export interface LowerOptions {
  /** The theme's color tokens. */
  colors: Set<string>;
  /** The theme's number tokens (`radius-md`, `text-sm`). */
  numbers: Set<string>;
  /** A library's own utilities → their call (null: ignored). */
  utilities?: Record<string, Call | null>;
}

/** Tailwind's leading-<x> as nsh's LineHeight: keywords are multiples of the font size, numbers spacing steps. */
function leading(v: string): string | undefined {
  const words: Record<string, number> = { none: 1, tight: 1.25, snug: 1.375, normal: 1.5, relaxed: 1.625, loose: 2 };
  if (v in words) return `LineHeight::Multiple(${words[v]}.0)`.replace(/(\.\d+)\.0\)/, "$1)");
  if (/^\d+(\.\d+)?$/.test(v)) return `LineHeight::Points(px(${(Number(v) * 4).toFixed(1)}))`;
  return undefined;
}

/** The typed call of a utility (no variants), or why there is none. */
export function lowerUtility(u: string, o: LowerOptions): { call?: Call; then?: Call; ignored?: boolean; reason?: string } {
  u = u.replace(/^!|!$/g, "");
  if (o.utilities && u in o.utilities) {
    const c = o.utilities[u];
    return c ? { call: { method: c.method, args: c.args }, then: c.then } : { ignored: true };
  }
  if (u in keywords) {
    const c = keywords[u];
    return c ? { call: { method: c.method, args: c.args }, then: c.then } : { ignored: true };
  }
  if (ignoredUtilities.has(u)) return { ignored: true };
  let m: RegExpMatchArray | null;
  // A theme number: rounded-(--radius-md).
  if ((m = u.match(/^rounded-\(--([a-z0-9-]+)\)$/)) && o.numbers.has(m[1])) return { call: { method: "rounded", args: [{ k: "number", token: m[1] }] } };
  if ((m = u.match(/^rounded-(xs|sm|md|lg|xl|2xl)$/)) && o.numbers.has(`radius-${m[1]}`)) return { call: { method: "rounded", args: [{ k: "number", token: `radius-${m[1]}` }] } };
  if (u === "rounded-full" || u === "rounded-4xl") return { call: { method: "rounded_full", args: [] } };
  // One side's corners: rounded-t-xl.
  if ((m = u.match(/^rounded-([tblr])-(xs|sm|md|lg|xl|2xl)$/)) && o.numbers.has(`radius-${m[2]}`)) return { call: { method: `rounded_${m[1]}`, args: [{ k: "number", token: `radius-${m[2]}` }] } };
  if ((m = u.match(/^rounded-\[(\d+(?:\.\d+)?)px\]$/))) return { call: { method: "rounded", args: [{ k: "const", rust: `px(${Number(m[1]).toFixed(1)})` }] } };
  if ((m = u.match(/^rounded-([tblr])-none$/))) return { call: { method: `rounded_${m[1]}`, args: [{ k: "const", rust: "px(0.0)" }] } };
  // Grid placement and tracks (nsh's grid: typed lines and spans, CSS track lists).
  if ((m = u.match(/^(-?)(col|row)-(start|end)-(\d+)$/))) return { call: { method: `${m[2]}_${m[3]}`, args: [{ k: "const", rust: `${m[1]}${m[4]}` }] } };
  if ((m = u.match(/^(col|row)-span-(\d+)$/))) return { call: { method: `${m[1]}_span`, args: [{ k: "const", rust: m[2] }] } };
  if ((m = u.match(/^grid-(cols|rows)-(\d+)$/))) return { call: { method: `grid_${m[1]}`, args: [{ k: "const", rust: m[2] }] } };
  if ((m = u.match(/^grid-(cols|rows)-\[([^\]]+)\]$/))) return { call: { method: `grid_template_${m[1] === "cols" ? "columns" : "rows"}`, args: [{ k: "const", rust: JSON.stringify(m[2].replace(/_/g, " ")) }] } };
  // text-sm/relaxed: the size; the leading is the text element's.
  // text-sm/relaxed: the size with that leading.
  if ((m = u.match(/^text-([a-z0-9]+)\/([a-z0-9]+)$/)) && (o.numbers.has(`text-${m[1]}`) || textSizes.has(m[1]))) {
    const lh = leading(m[2]);
    return { call: { method: "text_size", args: [{ k: "number", token: `text-${m[1]}` }] }, then: lh ? { method: "line_height", args: [{ k: "const", rust: lh }] } : undefined };
  }
  if ((m = u.match(/^leading-([a-z0-9.]+)$/)) && leading(m[1])) return { call: { method: "line_height", args: [{ k: "const", rust: leading(m[1])! }] } };
  if ((m = u.match(/^text-(.+)$/))) {
    if (["left", "center", "right"].includes(m[1])) return { call: { method: `text_${m[1]}`, args: [] } };
    // The inline start and end: left and right (the crate lays out left to right; nsh's left and
    // right follow the writing direction).
    if (m[1] === "start" || m[1] === "end") return { call: { method: m[1] === "start" ? "text_left" : "text_right", args: [] } };
    const c = color(m[1], o.colors);
    if (c) return { call: { method: "text_color", args: [c] } };
    // Tailwind's text-<size> sets its line height too (--text-<size>--line-height): the theme's leading-<size>.
    if (o.numbers.has(`text-${m[1]}`) || textSizes.has(m[1])) return { call: { method: "text_size", args: [{ k: "number", token: `text-${m[1]}` }] }, then: o.numbers.has(`leading-${m[1]}`) ? { method: "line_height", args: [{ k: "number", token: `leading-${m[1]}` }] } : undefined };
  }
  if ((m = u.match(/^font-(.+)$/)) && weights[m[1]]) return { call: { method: "font_weight", args: [{ k: "const", rust: `FontWeight::${weights[m[1]]}` }] } };
  if ((m = u.match(/^(bg|border|ring|outline)-(.+)$/))) {
    const c = color(m[2], o.colors);
    const method: Record<string, string> = { bg: "bg", border: "border_color", ring: "ring_color", outline: "outline_color" };
    if (c) return { call: { method: method[m[1]], args: [c] } };
    const w = m[2].match(/^(\d+)$/) ?? m[2].match(/^\[(\d+)px\]$/);
    if (w && m[1] !== "bg") return { call: { method: m[1], args: [{ k: "const", rust: `px(${w[1]}.0)` }] } };
  }
  if ((m = u.match(/^border-([tblrse])-(\d+)$/))) return { call: { method: `border_${m[1]}`, args: [{ k: "const", rust: `px(${m[2]}.0)` }] } };
  // A uniform scale (`scale-95`), from the center.
  if ((m = u.match(/^scale-(\d+)$/))) return { call: { method: "scale", args: [{ k: "const", rust: (Number(m[1]) / 100).toString().replace(/^(\d+)$/, "$1.0") }] } };
  // A rotation (`rotate-45`, `-rotate-90`) about the center, in degrees.
  if ((m = u.match(/^(-?)rotate-(\d+)$/))) return { call: { method: "rotate", args: [{ k: "const", rust: `deg(${m[1]}${m[2]}.0)` }] } };
  // Transitions of a list of properties: nsh's typed transitions take one kind; several are all
  // (what else could change on such an element does not).
  if ((m = u.match(/^transition-\[([\w,-]+)\]$/))) {
    const kinds = new Set(m[1].split(",").map((x) => (/^(opacity)$/.test(x) ? "opacity" : /^(scale|rotate|translate|transform)$/.test(x) ? "transform" : /color$|^color$|^fill$|^stroke$/.test(x) ? "colors" : /shadow$/.test(x) ? "shadow" : "all")));
    return { call: { method: kinds.size === 1 && !kinds.has("all") ? `transition_${[...kinds][0]}` : "transition_all", args: [] } };
  }
  if ((m = u.match(/^opacity-(\d+)$/))) return { call: { method: "opacity", args: [{ k: "const", rust: (Number(m[1]) / 100).toFixed(2).replace(/0$/, "") }] } };
  if ((m = u.match(/^line-clamp-(\d+)$/))) return { call: { method: "number_of_lines", args: [{ k: "const", rust: m[1] }] } };
  if ((m = u.match(/^(-?)z-(\d+)$/))) return { call: { method: "z_index", args: [{ k: "const", rust: `${m[1]}${m[2]}` }] } };
  // A fraction of its own size: -translate-x-1/2.
  if ((m = u.match(/^(-?)translate-([xy])-(\d+)\/(\d+)$/))) return { call: { method: `translate_${m[2]}`, args: [{ k: "const", rust: `relative(${m[1]}${(Number(m[3]) / Number(m[4])).toString().replace(/^(\d+)$/, "$1.0")})` }] } };
  if ((m = u.match(/^translate-y-px$/))) return { call: { method: "translate_y", args: [{ k: "const", rust: "px(1.0)" }] } };
  // A spacing step: translate-y-0.5 is 2 points.
  if ((m = u.match(/^(-?)translate-([xy])-(\d+(?:\.\d+)?)$/))) return { call: { method: `translate_${m[2]}`, args: [{ k: "const", rust: `px(${m[1]}${(Number(m[3]) * 4).toFixed(1)})` }] } };
  // No maximum (`max-w-none`), undoing an earlier one.
  if ((m = u.match(/^max-([wh])-none$/))) return { call: { method: `max_${m[1]}`, args: [{ k: "const", rust: "Length::Auto" }] } };
  // A negative inset (`-bottom-4`): the spacing step's points, negated.
  if ((m = u.match(/^-(top|bottom|left|right)-(\d+(?:\.\d+)?|px)$/)) && hasMethod(m[1])) {
    const pts = m[2] === "px" ? 1 : Number(m[2]) * 4;
    return { call: { method: m[1], args: [{ k: "const", rust: `px(-${pts.toFixed(1)})` }] } };
  }
  // A negative margin (`-mx-4`): the spacing step's points, negated.
  if ((m = u.match(/^-(m[xytblrse]?)-(\d+(?:\.\d+)?|px)$/)) && hasMethod(m[1].replace(/^m([se])$/, (_, x) => (x === "s" ? "ml" : "mr")))) {
    const pts = m[2] === "px" ? 1 : Number(m[2]) * 4;
    return { call: { method: m[1].replace(/^m([se])$/, (_, x) => (x === "s" ? "ml" : "mr")), args: [{ k: "const", rust: `px(-${pts.toFixed(1)})` }] } };
  }
  // `inset-x-0`, `inset-y-3`: both sides' insets (nsh has one method per side).
  if ((m = u.match(/^inset-([xy])-(.+)$/))) {
    const a = spacing(m[1] === "x" ? "left" : "top", m[2]);
    const b = spacing(m[1] === "x" ? "right" : "bottom", m[2]);
    if (a && b) return { call: a, then: b };
  }
  // `start-3`, `end-3`: the inline start's and end's insets, left and right (nsh's insets are
  // physical; the crate lays out left to right).
  if ((m = u.match(/^(start|end)-(.+)$/))) {
    const c = spacing(m[1] === "start" ? "left" : "right", m[2]);
    if (c) return { call: c };
  }
  for (const prefix of [...styles.helpers].sort((a, b) => b.length - a.length)) {
    const tw = prefix.replace(/_/g, "-");
    if (u.startsWith(`${tw}-`)) {
      const c = spacing(prefix, u.slice(tw.length + 1));
      if (c) return { call: c };
      return { reason: `no typed value for ${u}` };
    }
  }
  const snake = u.replace(/[-.]/g, "_");
  if (hasMethod(snake) && styles.methods[snake] === "") return { call: { method: snake, args: [] } };
  return { reason: `no typed form for ${u}` };
}

/** One token, with its variants. */
export function lowerToken(token: string, o: LowerOptions): Lowered {
  const parts = splitVariants(token);
  const u = parts.pop() ?? "";
  const out: Lowered = { token, status: "typed", refine: [], conds: [] };
  for (const v of parts) {
    if (elementStates[v]) {
      if (out.element) return { ...out, status: "unsupported", reason: `two element states in ${token}` };
      out.element = elementStates[v];
    } else if (refinementStates[v]) out.refine.push(refinementStates[v]);
    // A named group's state (`group-hover/menu-item:`): nsh's named group variant, the name its
    // first argument (`nest` writes the closure after it).
    else if (/^group-(hover|active|focus-visible|focus-within)\/[\w-]+$/.test(v) && refinementStates[v.split("/")[0]])
      out.refine.push(`${refinementStates[v.split("/")[0]]}_named(${JSON.stringify(v.split("/")[1])},`);
    else out.conds.push(v);
  }
  const r = lowerUtility(u, o);
  if (r.ignored) return { ...out, status: "ignored" };
  if (!r.call) return { ...out, status: "unsupported", reason: r.reason };
  // dark: outranks the others (Variant::rank): it nests innermost.
  out.refine.sort((a, b) => (a === "dark" ? 1 : 0) - (b === "dark" ? 1 : 0));
  out.call = r.call;
  out.then = r.then;
  return out;
}

export function tokens(s: string): string[] {
  return s.split(/\s+/).filter(Boolean);
}

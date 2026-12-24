// Tailwind class tokens → nsh's typed style methods (nsh-core's `Styled`,
// listed in nsh-styles.json, generated from the crate). Each token is split
// into variants and a utility; the utility maps to a method that exists, an
// element prop (a Text's line count, a Scroll), nothing (accepted and
// ignored natively), or a CSS-only construct nsh has no equivalent for, named
// so class reports can count it and rules.md can document the mapping.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { ClassTokenInfo } from "../../core/pack.ts";

const styles: { steps: Record<string, number>; helpers: string[]; states: string[]; methods: Record<string, string> } = JSON.parse(
  readFileSync(join(dirname(fileURLToPath(import.meta.url)), "nsh-styles.json"), "utf8"),
);
const has = (m: string) => m in styles.methods;

/** shadcn/ui's theme tokens: `theme().primary` in Rust. */
export const shadcnTokens = [
  "background", "foreground", "card", "card-foreground", "popover", "popover-foreground", "primary", "primary-foreground",
  "secondary", "secondary-foreground", "muted", "muted-foreground", "accent", "accent-foreground", "destructive",
  "destructive-foreground", "border", "input", "ring", "chart-1", "chart-2", "chart-3", "chart-4", "chart-5", "sidebar",
  "sidebar-foreground", "sidebar-primary", "sidebar-primary-foreground", "sidebar-accent", "sidebar-accent-foreground",
  "sidebar-border", "sidebar-ring",
];
const paletteNames = ["slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia", "pink", "rose"];
const namedColors = new Set(["white", "black", "transparent", "current", "inherit"]);

/** Variant → the typed method that styles under it (`.hover(|s| ..)`), or the CSS-only construct it is. */
const stateVariants: Record<string, string> = {
  hover: "hover", active: "active", focus: "focus", "focus-visible": "focus_visible", "focus-within": "focus_within",
  disabled: "disabled_style", dark: "dark", "aria-selected": "selected", "aria-expanded": "expanded", "aria-pressed": "aria_pressed",
  "aria-checked": "checked", checked: "checked", indeterminate: "indeterminate", "group-hover": "group_hover", "group-active": "group_active",
  "group-focus-visible": "group_focus_visible", "group-focus-within": "group_focus_within",
};

/** CSS-only variants, by construct; how each resolves is in rules.md. */
function variantConstruct(v: string, own: Record<string, string>): string | undefined {
  if (own[v]) return own[v];
  if (/^\[@media/.test(v) || /^\[@supports/.test(v)) return "media";
  if (/^\[.*\]$/.test(v) || v === "*" || v === "**") return "arbitrary-selector";
  if (/^group-not-|^not-group-/.test(v)) return "group-data";
  if (/^(group-)?has-/.test(v) || /^has-/.test(v)) return "has";
  if (/^peer-/.test(v)) return "peer";
  if (/^group-data-|^group-aria-|^group-\[/.test(v) || /^group-(hover|focus|active|focus-visible|focus-within)\//.test(v)) return "group-data";
  if (/^data-|^not-data-/.test(v)) return "data-variant";
  if (/^aria-/.test(v)) return "aria-variant";
  if (/^(before|after|placeholder|selection|file|marker|first-letter|first-line|backdrop|details-content)$/.test(v)) return "pseudo-element";
  if (/^(xs|sm|md|lg|xl|2xl|max-xs|max-sm|max-md|max-lg|max-xl|max-2xl|min-\[.*\]|max-\[.*\])$/.test(v)) return "breakpoint";
  if (/^@/.test(v)) return "container-query";
  if (/^(first|last|odd|even|only|first-of-type|last-of-type|nth-.*)$/.test(v)) return "position";
  if (/^(motion-safe|motion-reduce|contrast-more|forced-colors|print|pointer-coarse|pointer-fine|any-pointer-.*|portrait|landscape|rtl|ltr|supports-.*|not-supports-.*|noscript)$/.test(v)) return "media";
  if (/^(open|closed|invalid|valid|required|placeholder-shown|read-only|empty|target|visited|enabled|default|optional|autofill|user-invalid|inert|starting|in-.*|not-.*|group|peer)$/.test(v)) return "pseudo-class";
  return undefined;
}

/** Splits `a:b:[&_x]:c` at colons outside brackets and parentheses. */
export function splitVariants(token: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let cur = "";
  for (const ch of token) {
    if (ch === "[" || ch === "(") depth++;
    else if (ch === "]" || ch === ")") depth--;
    if (ch === ":" && depth === 0) {
      out.push(cur);
      cur = "";
    } else cur += ch;
  }
  out.push(cur);
  return out;
}

const textSizes = new Set(["xs", "sm", "base", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl", "7xl", "8xl", "9xl"]);
const weights: Record<string, string> = { thin: "THIN", extralight: "EXTRA_LIGHT", light: "LIGHT", normal: "NORMAL", medium: "MEDIUM", semibold: "SEMIBOLD", bold: "BOLD", extrabold: "EXTRA_BOLD", black: "BLACK" };
const containerSizes: Record<string, number> = { "3xs": 256, "2xs": 288, xs: 320, sm: 384, md: 448, lg: 512, xl: 576, "2xl": 672, "3xl": 768, "4xl": 896, "5xl": 1024, "6xl": 1152, "7xl": 1280, prose: 65 * 8 };

/** Spacing-scale utilities: Tailwind prefix → Rust helper (`min-w` → `min_w`). */
const spacing: Record<string, string> = {};
for (const h of styles.helpers) spacing[h.replace(/_/g, "-")] = h;
Object.assign(spacing, { "inset-x": "inset_x", "inset-y": "inset_y", start: "left", end: "right", "space-x": "space_x", "space-y": "space_y" });

/** Keyword utilities whose Rust method has another name, or that are props or no-ops natively. */
const aliases: Record<string, { rust: string; status?: ClassTokenInfo["status"]; construct?: string }> = {
  "inline-flex": { rust: ".flex_row()", status: "typed" },
  flex: { rust: ".flex_row()", status: "typed" },
  "flex-col": { rust: "", status: "ignored" },
  "shrink-0": { rust: ".flex_shrink_0()" },
  shrink: { rust: ".flex_shrink(1.0)" },
  grow: { rust: ".flex_grow(1.0)" },
  "grow-0": { rust: ".flex_grow(0.0)" },
  block: { rust: "", status: "ignored" },
  "inline-block": { rust: "", status: "ignored" },
  "object-cover": { rust: ".object_fit(ResizeMode::Cover)" },
  "object-contain": { rust: ".object_fit(ResizeMode::Contain)" },
  "object-fill": { rust: ".object_fit(ResizeMode::Stretch)" },
  "object-none": { rust: ".object_fit(ResizeMode::Center)" },
  "object-scale-down": { rust: ".object_fit(ResizeMode::ScaleDown)" },
  inline: { rust: "", status: "ignored" },
  isolate: { rust: "", status: "ignored" },
  contents: { rust: "", status: "css-only", construct: "display-contents" },
  table: { rust: "", status: "css-only", construct: "display-table" },
  "inline-grid": { rust: ".grid()" },
  fixed: { rust: "", status: "css-only", construct: "position-fixed" },
  "sr-only": { rust: "", status: "css-only", construct: "sr-only" },
  "not-sr-only": { rust: "", status: "ignored" },
  "outline-hidden": { rust: ".outline_none()" },
  "pointer-events-none": { rust: ".pointer_events(PointerEvents::None)" },
  "pointer-events-auto": { rust: ".pointer_events(PointerEvents::Auto)" },
  "overflow-auto": { rust: "Scroll element", status: "prop" },
  "overflow-y-auto": { rust: "Scroll element", status: "prop" },
  "overflow-x-auto": { rust: "Scroll element (horizontal)", status: "prop" },
  "overflow-scroll": { rust: "Scroll element", status: "prop" },
  "overflow-y-scroll": { rust: "Scroll element", status: "prop" },
  "overflow-x-scroll": { rust: "Scroll element (horizontal)", status: "prop" },
  "overflow-visible": { rust: "", status: "ignored" },
  "overflow-clip": { rust: ".overflow_hidden()" },
  "overflow-x-hidden": { rust: ".overflow_hidden()" },
  "overflow-y-hidden": { rust: ".overflow_hidden()" },
  "font-mono": { rust: ".font_family(theme().font_mono)" },
  "font-sans": { rust: ".font_family(theme().font_sans)" },
  "text-balance": { rust: "", status: "ignored" },
  "break-words": { rust: "", status: "ignored" },
  "break-all": { rust: "", status: "ignored" },
  "wrap-break-word": { rust: "", status: "ignored" },
  "wrap-anywhere": { rust: "", status: "ignored" },
  "whitespace-pre-wrap": { rust: "", status: "ignored" },
  "whitespace-pre": { rust: ".whitespace_nowrap()" },
  "antialiased": { rust: "", status: "ignored" },
  "subpixel-antialiased": { rust: "", status: "ignored" },
  "transform-gpu": { rust: "", status: "ignored" },
  "appearance-none": { rust: "", status: "ignored" },
  "field-sizing-content": { rust: "Input's growing multiline", status: "prop" },
  "resize-none": { rust: "", status: "ignored" },
  "aspect-video": { rust: ".aspect_ratio(16.0 / 9.0)" },
  "touch-none": { rust: "", status: "css-only", construct: "touch-action" },
  "touch-manipulation": { rust: "", status: "ignored" },
  "touch-pan-y": { rust: "", status: "css-only", construct: "touch-action" },
  "touch-pan-x": { rust: "", status: "css-only", construct: "touch-action" },
  "select-all": { rust: ".select_text()" },
  "line-clamp-none": { rust: ".number_of_lines(0)" },
  "underline": { rust: ".underline()" },
  "border": { rust: ".border(px(1.0))" },
  "border-0": { rust: ".border(px(0.0))" },
  "border-2": { rust: ".border(px(2.0))" },
  "border-t": { rust: ".border_t(px(1.0))" },
  "border-b": { rust: ".border_b(px(1.0))" },
  "border-l": { rust: ".border_l(px(1.0))" },
  "border-r": { rust: ".border_r(px(1.0))" },
  "border-s": { rust: ".border_s(px(1.0))" },
  "border-e": { rust: ".border_e(px(1.0))" },
  "border-x": { rust: ".border_x(px(1.0))" },
  "border-y": { rust: ".border_y(px(1.0))" },
  "ring": { rust: ".ring(px(1.0))" },
  "outline": { rust: ".outline(px(1.0))" },
  "rounded": { rust: ".rounded_sm()" },
  "shadow": { rust: ".shadow_sm()" },
  "transition": { rust: ".transition()" },
  "will-change-transform": { rust: "", status: "ignored" },
  "will-change-[opacity]": { rust: "", status: "ignored" },
  "cursor-default": { rust: ".cursor(Cursor::Default)" },
  "cursor-text": { rust: ".cursor(Cursor::Text)" },
  "cursor-not-allowed": { rust: ".cursor(Cursor::NotAllowed)" },
  "cursor-grab": { rust: ".cursor(Cursor::Grab)" },
  "cursor-grabbing": { rust: ".cursor(Cursor::Grabbing)" },
  "cursor-col-resize": { rust: ".cursor(Cursor::ColResize)" },
  "cursor-row-resize": { rust: ".cursor(Cursor::RowResize)" },
  "cursor-zoom-in": { rust: ".cursor(Cursor::ZoomIn)" },
  "cursor-zoom-out": { rust: ".cursor(Cursor::ZoomOut)" },
  "cursor-move": { rust: ".cursor(Cursor::Move)" },
  "cursor-crosshair": { rust: ".cursor(Cursor::Crosshair)" },
  "cursor-help": { rust: ".cursor(Cursor::Help)" },
  "cursor-wait": { rust: ".cursor(Cursor::Wait)" },
  "cursor-inherit": { rust: "", status: "ignored" },
  "list-none": { rust: "", status: "ignored" },
  transform: { rust: "", status: "ignored" },
  "align-top": { rust: ".align_text_top()" },
  "align-middle": { rust: ".align_middle()" },
  "align-bottom": { rust: ".align_text_bottom()" },
  "align-baseline": { rust: ".align_baseline()" },
  "h-lh": { rust: "", status: "css-only", construct: "intrinsic-size" },
  "min-h-lh": { rust: "", status: "css-only", construct: "intrinsic-size" },
  "@container": { rust: "", status: "css-only", construct: "container-query" },
  "list-disc": { rust: "", status: "css-only", construct: "list-marker" },
  "list-decimal": { rust: "", status: "css-only", construct: "list-marker" },
  "list-inside": { rust: "", status: "css-only", construct: "list-marker" },
  "list-outside": { rust: "", status: "css-only", construct: "list-marker" },
};

/** The Rust color expression for a color name (`primary` → `theme().primary`). */
function colorExpr(name: string, tokens: Set<string>): string | undefined {
  let opacity: string | undefined;
  const slash = name.match(/^(.*)\/(\d+|\[[\d.]+\])$/);
  if (slash) {
    name = slash[1];
    opacity = slash[2].startsWith("[") ? slash[2].slice(1, -1) : String(Number(slash[2]) / 100);
  }
  let base: string | undefined;
  if (tokens.has(name)) base = shadcnTokens.includes(name) ? `theme().${name.replace(/-/g, "_")}` : `theme().color("${name}")`;
  else if (name === "white") base = "white()";
  else if (name === "black") base = "black()";
  else if (name === "transparent") base = "AdaptiveColor::TRANSPARENT";
  else if (name === "current" || name === "inherit") base = "current_color()";
  else if (/^\[(#|rgb|hsl|oklch|color-mix)/.test(name)) return undefined;
  else {
    const m = name.match(/^([a-z]+)-(\d{2,3})$/);
    if (m && paletteNames.includes(m[1])) base = `${m[1].toUpperCase()}.shade(${m[2]})`;
  }
  if (!base) return undefined;
  return opacity ? `${base}.opacity(${opacity})` : base;
}

function arbitraryLength(v: string): string | undefined {
  const m = v.match(/^\[(-?[\d.]+)(px|rem|%)?\]$/);
  if (!m) return undefined;
  const n = Number(m[1]);
  if (m[2] === "rem") return `px(${n * 16}.0)`.replace(/\.0\.0/, ".0");
  if (m[2] === "%") return `relative(${n / 100})`;
  return `px(${Number.isInteger(n) ? `${n}.0` : n})`;
}

/** A spacing value (`4`, `0.5`, `px`, `full`, `1/2`, `[22px]`) → the method call. */
function spacingCall(helper: string, value: string, negative: boolean): string | undefined {
  const sign = negative ? "-" : "";
  const step = value.replace(".", "p");
  if (!negative && step in styles.steps && has(`${helper}_${step}`)) return `.${helper}_${step}()`;
  if (/^\d+(\.\d+)?$/.test(value)) return `.${helper}(px(${sign}${Number(value) * 4}.0))`.replace(/\.(\d+)\.0\)/, ".$1)");
  if (value === "px") return `.${helper}(px(${sign}1.0))`;
  if (value === "full") return has(`${helper}_full`) ? `.${helper}_full()` : `.${helper}(relative(1.0))`;
  if (value === "auto") return `.${helper}(Length::Auto)`;
  const frac = value.match(/^(\d+)\/(\d+)$/);
  if (frac) return `.${helper}(relative(${Number(frac[1]) / Number(frac[2])}))`;
  if (/^(max|min)[-_]?w|^w$|^size$/.test(helper) && containerSizes[value]) return `.${helper}(px(${containerSizes[value]}.0))`;
  const arb = arbitraryLength(value);
  if (arb) return `.${helper}(${negative ? arb.replace("px(", "px(-") : arb})`;
  return undefined;
}

export interface AnalyzerOptions {
  /** Theme tokens beyond shadcn's (a library's own: `success`, `info`). */
  tokens?: string[];
  /** A library's own utilities (`@utility` in its CSS) → their lowering. */
  utilities?: Record<string, Omit<ClassTokenInfo, "token" | "utility" | "variants">>;
  /** A library's own variants (`@custom-variant`) → the CSS-only construct each is. */
  variants?: Record<string, string>;
}

export function makeClassAnalyzer(opts: AnalyzerOptions = {}) {
  const tokens = new Set([...shadcnTokens, ...(opts.tokens ?? [])]);
  const cache = new Map<string, ClassTokenInfo>();
  const utility = (u: string): Omit<ClassTokenInfo, "token" | "utility" | "variants"> => {
    const important = u.endsWith("!") || u.startsWith("!");
    u = u.replace(/^!|!$/g, "");
    const own = opts.utilities?.[u];
    if (own) return own;
    if (/^\[--[a-z0-9-]+:.+\]$/.test(u)) return { status: "css-only", construct: "css-variable" };
    if (/^\[[a-z-]+:.+\]$/.test(u)) return { status: "css-only", construct: "arbitrary-property" };
    const tokenVar = u.match(/^(-?[a-z-]+?)-\(--([a-z0-9-]+)\)$/);
    if (tokenVar && tokens.has(tokenVar[2])) return { status: "typed", rust: `${tokenVar[1]} ← theme token ${tokenVar[2]}` };
    if (/\(--[a-z0-9-]+\)|var\(--/.test(u)) return { status: "css-only", construct: "css-variable" };
    if (/color-mix|calc\(/.test(u)) return { status: "css-only", construct: "css-function" };
    if (/^(animate-in|animate-out|fade-(in|out)(-\d+)?|zoom-(in|out)(-\d+)?|slide-(in|out)-from-.*|slide-(in|out)-to-.*|spin-(in|out).*)$/.test(u)) return { status: "css-only", construct: "enter-exit-animation" };
    if (/^(space-[xy]|divide-[xy]?)(-|$)/.test(u) || /^divide-/.test(u)) return { status: "css-only", construct: "child-selector" };
    if (/^(content-\[|content-none)/.test(u)) return { status: "css-only", construct: "pseudo-element" };
    if (/^@container\//.test(u)) return { status: "css-only", construct: "container-query" };
    if (/^order-/.test(u)) return { status: "css-only", construct: "order" };
    const axis = u.match(/^(-?)inset-([xy])-(.+)$/);
    if (axis) {
      const [a, b] = axis[2] === "x" ? ["left", "right"] : ["top", "bottom"];
      const ca = spacingCall(a, axis[3], !!axis[1]);
      const cb = spacingCall(b, axis[3], !!axis[1]);
      if (ca && cb) return { status: "typed", rust: `${ca}${cb}` };
    }
    const sizeLeading = u.match(/^text-([a-z0-9]+)\/(\d+)$/);
    if (sizeLeading && (textSizes.has(sizeLeading[1]) || tokens.has(`text-${sizeLeading[1]}`))) return { status: "typed", rust: `${textSizes.has(sizeLeading[1]) ? `.text_${sizeLeading[1]}()` : `.text_size(theme().number("text-${sizeLeading[1]}"))`}.line_height(LineHeight::Points(${Number(sizeLeading[2]) * 4}.0))` };
    if (/^(scroll-|snap-|overscroll-|scrollbar-|no-scrollbar)/.test(u)) return { status: "prop", rust: "Scroll props (paging, snap, insets)" };
    const alias = aliases[u];
    if (alias) return { status: alias.status ?? "typed", rust: alias.rust || undefined, construct: alias.construct };
    if (important) return { status: "typed", rust: undefined };
    const neg = u.startsWith("-");
    const body = neg ? u.slice(1) : u;
    // Spacing-scale utilities.
    for (const prefix of Object.keys(spacing).sort((a, b) => b.length - a.length)) {
      if (body.startsWith(`${prefix}-`)) {
        const helper = spacing[prefix];
        if (helper === "space_x" || helper === "space_y") return { status: "css-only", construct: "child-selector" };
        if (!has(helper) && !["inset_x", "inset_y"].includes(helper)) break;
        const call = spacingCall(helper, body.slice(prefix.length + 1), neg);
        if (call) return { status: "typed", rust: call };
        const v = body.slice(prefix.length + 1);
        if (["fit", "min", "max", "screen", "dvh", "svh", "lvh", "prose"].includes(v) || /^(screen|dvh|svh)$/.test(v)) return { status: "css-only", construct: "intrinsic-size" };
        break;
      }
    }
    // Keyword utilities: `rounded-lg` → `.rounded_lg()`.
    const snake = body.replace(/[-.]/g, "_");
    if (!neg && has(snake) && styles.methods[snake] === "") return { status: "typed", rust: `.${snake}()` };
    let m: RegExpMatchArray | null;
    if ((m = body.match(/^text-(.+)$/))) {
      if (textSizes.has(m[1])) return { status: "typed", rust: `.text_${m[1]}()` };
      if (["left", "center", "right", "justify", "start", "end"].includes(m[1])) return { status: "typed", rust: `.text_${m[1] === "start" ? "left" : m[1] === "end" ? "right" : m[1]}()` };
      const sz = arbitraryLength(m[1]);
      if (sz) return { status: "typed", rust: `.text_size(${sz})` };
      if (tokens.has(m[1]) && /^(text-)?\d?(xs|sm|base|lg|xl)$/.test(m[1])) return { status: "typed", rust: `.text_size(theme().number("text-${m[1]}"))` };
      if (tokens.has(`text-${m[1]}`)) return { status: "typed", rust: `.text_size(px(theme().number("text-${m[1]}")))` };
      const c = colorExpr(m[1], tokens);
      if (c) return { status: "typed", rust: `.text_color(${c})` };
    }
    if ((m = body.match(/^font-(.+)$/)) && weights[m[1]]) return { status: "typed", rust: `.font_weight(FontWeight::${weights[m[1]]})` };
    if ((m = body.match(/^(bg|border|ring|outline|fill|stroke|from|via|to|decoration|shadow|accent|caret|placeholder|inset-ring|ring-offset|border-[tblrxyse])-(.+)$/))) {
      const c = colorExpr(m[2], tokens);
      const method: Record<string, string> = { bg: "bg", border: "border_color", ring: "ring_color", outline: "outline_color", fill: "fill_color", stroke: "stroke_color", from: "gradient_from", via: "gradient_via", to: "gradient_to", decoration: "text_decoration_color", shadow: "shadow_color", accent: "accent_color", "inset-ring": "inset_ring_color", "ring-offset": "ring_offset_color" };
      if (c && method[m[1]]) return { status: "typed", rust: `.${method[m[1]]}(${c})` };
      if (c && /^border-[tblrxyse]$/.test(m[1])) return { status: "typed", rust: `.${m[1].replace("-", "_")}_color(${c})` };
      if (c && m[1] === "caret") return { status: "prop", rust: `Input caret color ${c}` };
      if (c && m[1] === "placeholder") return { status: "prop", rust: `Input placeholder color ${c}` };
      // Widths: border-2, ring-[3px], outline-2, stroke-2.
      const width = /^\d+$/.test(m[2]) ? `px(${m[2]}.0)` : arbitraryLength(m[2]);
      const widthMethod: Record<string, string> = { border: "border", ring: "ring", outline: "outline", stroke: "stroke_width", "ring-offset": "ring_offset", "inset-ring": "inset_ring" };
      if (width && widthMethod[m[1]]) return { status: "typed", rust: `.${widthMethod[m[1]]}(${width})` };
      if (width && /^border-[tblrxyse]$/.test(m[1])) return { status: "typed", rust: `.${m[1].replace("-", "_")}(${width})` };
    }
    if ((m = body.match(/^opacity-(\d+)$/))) return { status: "typed", rust: `.opacity(${Number(m[1]) / 100})` };
    if ((m = body.match(/^z-(\d+)$/))) return { status: "typed", rust: `.z_index(${m[1]})` };
    if ((m = body.match(/^line-clamp-(\d+)$/))) return { status: "typed", rust: `.number_of_lines(${m[1]})` };
    if ((m = body.match(/^(duration|delay)-(\d+)$/))) return { status: "typed", rust: `.${m[1]}(Duration::from_millis(${m[2]}))` };
    if ((m = body.match(/^leading-(.+)$/))) return { status: "typed", rust: `.line_height(${/^\d/.test(m[1]) ? `LineHeight::Points(${Number(m[1]) * 4}.0)` : `LineHeight::${m[1]}`})` };
    if ((m = body.match(/^tracking-(.+)$/))) return { status: "typed", rust: `.letter_spacing(Tracking::${m[1]})` };
    if ((m = body.match(/^(rounded(?:-[tblrse]{1,2})?)-\[(.+)\]$/))) return { status: "typed", rust: `.${m[1].replace(/-/g, "_")}(${arbitraryLength(`[${m[2]}]`) ?? "todo"})` };
    if ((m = body.match(/^rounded(-[tblrse]{1,2})?-(\d?xl|xs|sm|md|lg|full|none|4xl)$/))) return { status: "typed", rust: `.rounded${m[1] ? m[1].replace("-", "_") : ""}(theme_radius("${m[2]}"))` };
    if ((m = body.match(/^(scale|rotate|translate-[xy]|scale-[xy])-(.+)$/))) return { status: "typed", rust: `.${m[1].replace("-", "_")}(${m[2]})` };
    if ((m = body.match(/^(blur|brightness|contrast|grayscale|saturate|backdrop-blur|drop-shadow)(-.*)?$/))) return { status: "typed", rust: `.${m[1].replace("-", "_")}(${m[2]?.slice(1) ?? ""})` };
    if ((m = body.match(/^(object)-(contain|cover|fill|none|scale-down)$/))) return { status: "typed", rust: `.object_fit(ObjectFit::${m[2]})` };
    if ((m = body.match(/^(transition|ease|animate|shadow|inset-shadow|text-shadow|origin|bg-linear|bg-radial|mask)-(.+)$/))) return { status: "typed", rust: `.${body.replace(/[-.]/g, "_")}()` };
    if ((m = body.match(/^(grid-cols|grid-rows|col-span|row-span|col-start|row-start|col-end|row-end)-(\d+)$/))) return { status: "typed", rust: `.${m[1].replace("-", "_")}(${m[2]})` };
    if ((m = body.match(/^(grid-cols|grid-rows)-\[(.+)\]$/))) return { status: "typed", rust: `.grid_template_${m[1] === "grid-cols" ? "columns" : "rows"}("${m[2].replace(/_/g, " ")}")` };
    if ((m = body.match(/^basis-(.+)$/))) return { status: "typed", rust: `.basis(${m[1]})` };
    if ((m = body.match(/^(flex|order)-(.+)$/))) return { status: "typed", rust: `.${m[1]}(${m[2]})` };
    if ((m = body.match(/^cursor-(.+)$/))) return { status: "typed", rust: `.cursor(Cursor::${m[1]})` };
    if ((m = body.match(/^(underline-offset|decoration)-(.+)$/))) return { status: "typed", rust: `.${m[1].replace("-", "_")}(${m[2]})` };
    if ((m = body.match(/^(aspect)-(.+)$/))) return { status: "typed", rust: `.aspect_ratio(${m[2].replace(/[[\]]/g, "").replace("/", " / ")})` };
    if (/^(group|peer)(\/.+)?$/.test(body)) return body.startsWith("group") ? { status: "typed", rust: body === "group" ? ".group()" : `.group_named("${body.slice(6)}")` } : { status: "css-only", construct: "peer" };
    return { status: "unknown" };
  };
  return (token: string): ClassTokenInfo => {
    const hit = cache.get(token);
    if (hit) return hit;
    const parts = splitVariants(token);
    const u = parts.pop() ?? "";
    const variants = parts;
    let base = utility(u);
    // Only methods nsh-core has: a mapping to anything else is not a mapping.
    const method = base.rust?.match(/^\.([a-z_0-9]+)\(/)?.[1];
    if (base.status === "typed" && method && !has(method) && !styles.states.includes(method)) base = { status: "unknown", rust: `no method ${method}` };
    let info: ClassTokenInfo = { token, utility: u, variants, ...base };
    if (base.status !== "unknown") {
      for (const v of variants) {
        const named = v.match(/^group-(hover|active|focus-visible|focus-within)\/(.+)$/);
        if (stateVariants[v] || named) {
          if (info.status === "typed" || info.status === "variant") {
            const method = named ? `group_${named[1].replace("-", "_")}_named` : stateVariants[v];
            info = { ...info, status: "variant", rust: `.${method}(${named ? `"${named[2]}", ` : ""}|s| s${info.rust ?? ""})` };
          }
          continue;
        }
        const construct = variantConstruct(v, opts.variants ?? {});
        info = { ...info, status: "css-only", construct: construct ?? `variant:${v}` };
        break;
      }
    }
    cache.set(token, info);
    return info;
  };
}

/** Splits a class string into tokens. */
export function tokensOf(s: string): string[] {
  return s.split(/\s+/).filter((t) => t && !t.includes("${"));
}

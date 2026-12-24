// Generates theme.json and Rust tokens from agentui's registry.json theme
// item: an evaluated static snapshot. Relative oklch,
// color-mix, var() and calc() are resolved here; an expression this script
// does not know fails it.
//
//   node scripts/theme.ts [path/to/agentui]   (default ../agentui)
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const agentui = process.argv[2] ?? "../agentui";
const registry = JSON.parse(readFileSync(join(agentui, "registry.json"), "utf8"));
const item = registry.items.find((i: { name: string }) => i.name === "theme");
if (!item) throw new Error("registry.json has no theme item");
const git = (...args: string[]) => execFileSync("git", ["-C", agentui, ...args], { encoding: "utf8" }).trim();
const source = { sha: git("rev-parse", "HEAD"), tag: git("describe", "--tags", "--always") };

// shadcn's base, which agentui's theme item sits on.
const base = { radius: "0.625rem" };

type Color = { l: number; c: number; h: number | null; a: number };

type Scope = Record<string, string>;

function fail(what: string, expr: string): never {
  throw new Error(`theme: cannot evaluate ${what}: ${expr}`);
}

/** Splits on top-level commas or spaces. */
function split(s: string, sep: "," | " "): string[] {
  const out: string[] = [];
  let depth = 0;
  let cur = "";
  for (const ch of s) {
    if (ch === "(") depth++;
    if (ch === ")") depth--;
    if (depth === 0 && (sep === "," ? ch === "," : /\s/.test(ch))) {
      if (cur.trim()) out.push(cur.trim());
      cur = "";
    } else cur += ch;
  }
  if (cur.trim()) out.push(cur.trim());
  return out;
}

function call(expr: string, name: string): string | null {
  const s = expr.trim();
  if (!s.startsWith(`${name}(`) || !s.endsWith(")")) return null;
  return s.slice(name.length + 1, -1).trim();
}

function num(s: string, percentOf = 1): number {
  const t = s.trim();
  if (t === "none") return Number.NaN;
  if (t.endsWith("%")) return (Number.parseFloat(t) / 100) * percentOf;
  const n = Number(t);
  if (Number.isNaN(n)) fail("number", s);
  return n;
}

function color(expr: string, scope: Scope, seen: string[] = []): Color {
  const e = expr.trim();
  if (e === "transparent") return { l: 0, c: 0, h: null, a: 0 };
  const v = call(e, "var");
  if (v !== null) {
    const name = v.replace(/^--/, "");
    if (seen.includes(name)) fail("a cycle", [...seen, name].join(" -> "));
    if (!(name in scope)) fail("an unknown variable", e);
    return color(scope[name], scope, [...seen, name]);
  }
  const ok = call(e, "oklch");
  if (ok !== null) {
    if (ok.startsWith("from ")) {
      // Only the identity form is used: oklch(from X l c h / alpha).
      const rest = ok.slice(5);
      const parts = split(rest, " ");
      const tail = parts.slice(1).join(" ");
      if (tail !== "l c h / alpha") fail("relative oklch other than the identity", e);
      return color(parts[0], scope, seen);
    }
    const [chan, alpha] = ok.split("/");
    const [l, c, h] = split(chan, " ");
    const hue = num(h);
    const cc = num(c, 0.4);
    return { l: num(l), c: cc, h: Number.isNaN(hue) || cc === 0 ? null : hue, a: alpha ? num(alpha) : 1 };
  }
  const mix = call(e, "color-mix");
  if (mix !== null) {
    const [space, a, b] = split(mix, ",");
    if (space !== "in oklch") fail("a color-mix outside oklch", e);
    const pa = split(a, " ");
    const pb = split(b, " ");
    let wa = pa[1] ? num(pa[1]) : Number.NaN;
    let wb = pb[1] ? num(pb[1]) : Number.NaN;
    if (Number.isNaN(wa) && Number.isNaN(wb)) wa = wb = 0.5;
    else if (Number.isNaN(wa)) wa = 1 - wb;
    else if (Number.isNaN(wb)) wb = 1 - wa;
    return mixOklch(color(pa[0], scope, seen), wa, color(pb[0], scope, seen), wb);
  }
  return fail("color", e);
}

// CSS Color 4: premultiplied interpolation, missing hues take the other's,
// the shorter hue arc.
function mixOklch(x: Color, wx: number, y: Color, wy: number): Color {
  const sum = wx + wy;
  const p = wx / sum;
  const q = wy / sum;
  const a = x.a * p + y.a * q;
  if (a === 0) return { l: 0, c: 0, h: null, a: 0 };
  // A fully transparent side is "missing" in every channel.
  const xl = x.a === 0 ? y.l : x.l;
  const xc = x.a === 0 ? y.c : x.c;
  const yl = y.a === 0 ? x.l : y.l;
  const yc = y.a === 0 ? x.c : y.c;
  const l = (xl * x.a * p + yl * y.a * q) / a;
  const c = (xc * x.a * p + yc * y.a * q) / a;
  let h: number | null = null;
  if (x.h !== null && y.h !== null) {
    let d = y.h - x.h;
    if (d > 180) d -= 360;
    if (d < -180) d += 360;
    h = (x.h + d * q + 360) % 360;
  } else h = x.h ?? y.h;
  return { l, c, h: c === 0 ? null : h, a: Math.min(sum, 1) * a };
}

const r = (n: number, d: number) => Number(n.toFixed(d));

function show(c: Color): string {
  const h = c.h === null ? 0 : r(c.h, 3);
  const body = `${r(c.l, 4)} ${r(c.c, 4)} ${h}`;
  return c.a >= 1 ? `oklch(${body})` : `oklch(${body} / ${r(c.a * 100, 2)}%)`;
}

/** A length in points: rem is 16, px is 1, calc() of * and / with numbers. */
function length(expr: string, scope: Scope): number {
  const e = expr.trim();
  const v = call(e, "var");
  if (v !== null) {
    const name = v.replace(/^--/, "");
    if (!(name in scope)) fail("an unknown variable", e);
    return length(scope[name], scope);
  }
  const c = call(e, "calc");
  if (c !== null) {
    const parts = split(c, " ");
    let value = length(parts[0], scope);
    for (let i = 1; i < parts.length; i += 2) {
      const n = num(parts[i + 1]);
      if (parts[i] === "*") value *= n;
      else if (parts[i] === "/") value /= n;
      else fail("calc other than * and /", e);
    }
    return value;
  }
  if (e.endsWith("rem")) return Number.parseFloat(e) * 16;
  if (e.endsWith("px")) return Number.parseFloat(e);
  return fail("length", e);
}

function ms(expr: string): number {
  const e = expr.trim();
  if (e.endsWith("ms")) return Number.parseFloat(e);
  if (e.endsWith("s")) return Number.parseFloat(e) * 1000;
  return fail("duration", e);
}

function bezier(expr: string): [number, number, number, number] {
  const b = call(expr, "cubic-bezier");
  if (b === null) fail("easing", expr);
  const n = split(b, ",").map((x) => num(x));
  if (n.length !== 4) fail("easing", expr);
  return n as [number, number, number, number];
}

const vars = item.cssVars;
const rootCss: Record<string, string> = item.css[":root"];
const rootVars = Object.fromEntries(
  Object.entries(rootCss)
    .filter(([k]) => k.startsWith("--"))
    .map(([k, v]) => [k.slice(2), v]),
);

// Colors and their derived state tokens, per appearance. Names follow
// agentui's semantics; the state tokens are the colors its classes mix.
const derived: Record<string, string> = {
  // Button secondary: hover:bg-[color-mix(in_oklch,var(--secondary),var(--foreground)_5%)]
  "secondary-hover": "color-mix(in oklch, var(--secondary), var(--foreground) 5%)",
  // Bubble muted: hover:bg-[color-mix(in_oklch,var(--muted),var(--foreground)_5%)]
  "muted-hover": "color-mix(in oklch, var(--muted), var(--foreground) 5%)",
  mark: rootVars.mark,
  "mark-current": rootVars["mark-current"],
  // ::selection
  selection: "color-mix(in oklch, var(--foreground) 18%, transparent)",
};

const shadowNames = new Set(["shadow-float", "shadow-raised", "shadow-dialog"]);

// The backdrop under dialogs, sheets and drawers: Dialog's bg-black/10, and in
// dark the theme's 35% black layered over it (one color: 1 - 0.9 * 0.65).
const overlay = { light: "oklch(0 0 0 / 10%)", dark: "oklch(0 0 0 / 41.5%)" };

// QR code: dark modules on a white plate in both appearances, for scanners
// (qr-code.tsx: bg-white text-black).
const qr = { "qr-background": "oklch(1 0 0)", "qr-foreground": "oklch(0 0 0)" };

// Bubble's tint variant: oklch(from var(--primary) L calc(c * k) h), its
// lightness by appearance (bubble.tsx).
const tint = {
  light: { tint: [0.93, 0.4], "tint-hover": [0.88, 0.5] },
  dark: { tint: [0.3, 0.4], "tint-hover": [0.35, 0.5] },
} as const;

function appearance(name: "light" | "dark") {
  const scope: Scope = { ...vars[name], ...derived, overlay: overlay[name], ...qr };
  const primary = color(scope.primary, scope);
  for (const [key, [l, k]] of Object.entries(tint[name])) {
    scope[key] = show({ l, c: primary.c * k, h: primary.h, a: 1 });
  }
  const colors: Record<string, string> = {};
  const shadows: Record<string, string> = {};
  for (const key of Object.keys(scope)) {
    if (shadowNames.has(key)) {
      // A list of shadows: offsets and blur stay, the color is evaluated.
      shadows[key] = split(scope[key], ",")
        .map((layer) => {
          const parts = split(layer, " ");
          const colorAt = parts.findIndex((p) => /^(var|oklch|color-mix)\(/.test(p));
          if (colorAt < 0) fail("shadow", layer);
          parts[colorAt] = show(color(parts[colorAt], scope));
          return parts.join(" ");
        })
        .join(", ");
      continue;
    }
    colors[key] = show(color(scope[key], scope));
  }
  return { colors, shadows };
}

const light = appearance("light");
const dark = appearance("dark");

// Lengths: the radius ladder, the type scale (as number tokens, so text can
// scale while the app runs), the mark line.
const lengthScope: Scope = { ...base, ...rootVars, ...vars.theme };
const radius = length(base.radius, lengthScope);
const ladder: Record<string, number> = {
  "radius-xs": radius * 0.4,
  "radius-sm": radius * 0.6,
  "radius-md": radius * 0.8,
  "radius-lg": radius,
  "radius-xl": radius * 1.4,
  "radius-2xl": radius * 1.8,
  "radius-composer": length(vars.theme["radius-composer"], lengthScope),
};
// Tailwind's own steps agentui uses, and agentui's named ones.
const type: Record<string, [string, string]> = {
  "2xs": [vars.theme["text-2xs"], vars.theme["text-2xs--line-height"]],
  xs: ["0.75rem", "1rem"],
  "2sm": [vars.theme["text-2sm"], vars.theme["text-2sm--line-height"]],
  sm: ["0.875rem", "1.25rem"],
  md: [vars.theme["text-md"], vars.theme["text-md--line-height"]],
  base: ["1rem", "1.5rem"],
  lg: ["1.125rem", "1.75rem"],
  display: [vars.theme["text-display"], vars.theme["text-display--line-height"]],
  readout: [vars.theme["text-readout"], vars.theme["text-readout--line-height"]],
};
const lengths: Record<string, string> = {
  radius: `${radius}px`,
  "line-mark": `${length(rootVars["line-mark"], lengthScope)}px`,
};
for (const [k, v] of Object.entries(ladder)) lengths[k] = `${r(v, 2)}px`;
for (const [k, [size, line]] of Object.entries(type)) {
  lengths[`text-${k}`] = `${length(size, lengthScope)}px`;
  lengths[`leading-${k}`] = `${length(line, lengthScope)}px`;
}

// agentui names "SF Mono" first for browsers; macOS does not install it by that
// name, so nsh falls back to the proportional system font with a warning. The
// generic ui-monospace is the system monospace font (SF Mono) in nsh.
function nativeMono(list: string): string {
  const families = split(list, ",").filter((f) => f.replace(/"/g, "") !== "SF Mono");
  const rest = families.filter((f) => f !== "ui-monospace");
  return ["ui-monospace", ...rest].join(", ");
}

const theme = {
  $comment: `Generated by scripts/theme.ts from agentui ${source.tag} (${source.sha}): do not edit. Apps copy this file next to their nsh.json.`,
  cssVars: {
    theme: {
      ...lengths,
      "font-sans": vars.theme["font-sans"],
      "font-mono": nativeMono(vars.theme["font-mono"]),
    },
    light: light.colors,
    dark: dark.colors,
  },
};
const themeJson = `${JSON.stringify(theme, null, 2)}\n`;
writeFileSync("theme.json", themeJson);
// The gallery and examples are apps: each takes the snapshot as any app does, a copy.
for (const copy of ["gallery/theme.json", "examples/chat-rs/theme.json", "examples/consumer-app/theme.json"]) {
  writeFileSync(copy, themeJson);
}

const motion = {
  hover: ms(rootVars["motion-hover"]),
  fade: ms(rootVars["motion-fade"]),
  size: ms(rootVars["motion-size"]),
  slide: ms(rootVars["motion-slide"]),
  mark: ms(rootVars["motion-mark"]),
  wait: ms(rootVars["motion-wait"]),
  pulse: ms(rootVars["motion-pulse"]),
};
const ease = {
  ui: bezier(rootVars["ease-ui"]),
  enter: bezier(rootVars["ease-enter"]),
  exit: bezier(rootVars["ease-exit"]),
  slide: bezier(rootVars["ease-slide"]),
  loop: bezier(rootVars["ease-loop"]),
};

// The same snapshot for the Rust crate (docs/porting-rust.md, "Theme"): a
// function per token, reading the app's theme (so a theme the app sets and
// font scaling reach every component) and falling back to this snapshot.
const rustName = (k: string) => k.replace(/-/g, "_").replace(/^(\d)/, "_$1");
const rustColors = Object.keys(light.colors)
  .map(
    (k) => `    /// \`${k}\`: ${light.colors[k]} in light, ${dark.colors[k]} in dark.
    pub fn ${rustName(k)}() -> AdaptiveColor {
        crate::theme::color_token("${k}")
    }`,
  )
  .join("\n\n");
const rustNumbers = Object.keys(lengths)
  .map(
    (k) => `    /// \`${k}\`: ${lengths[k]}.
    pub fn ${rustName(k)}() -> f32 {
        crate::theme::number_token("${k}")
    }`,
  )
  .join("\n\n");
const rustF32 = (n: number) => (Number.isInteger(n) ? `${n}.0` : `${n}`);
const rustMotion = Object.entries(motion)
  .map(([k, v]) => `    /// \`motion-${k}\`.\n    pub const ${k.toUpperCase()}: f32 = ${rustF32(v)};`)
  .join("\n");
const rustEase = Object.entries(ease)
  .map(
    ([k, v]) => `    /// \`ease-${k}\`.\n    pub const ${k.toUpperCase()}: [f32; 4] = [${v.map(rustF32).join(", ")}];`,
  )
  .join("\n");
const rustShadows = [...shadowNames]
  .map(
    (k) => `    /// \`${k}\`.
    pub const ${rustName(k.replace(/^shadow-/, "")).toUpperCase()}: Shadow = Shadow {
        light: ${JSON.stringify(light.shadows[k])},
        dark: ${JSON.stringify(dark.shadows[k])},
    };`,
  )
  .join("\n\n");
writeFileSync(
  "crates/agentui/src/theme/tokens.rs",
  `// Generated by scripts/theme.ts from agentui ${source.tag} (${source.sha}): do not edit.
//! The theme's tokens: a function per color and number, the motion scale and
//! the shadows. Colors and numbers read the app's theme and fall back to the
//! snapshot in [\`THEME_JSON\`].

use nsh_core::prelude::AdaptiveColor;

use super::Shadow;

/// The theme file (\`theme.json\`): apps copy it next to their \`nsh.json\`.
pub const THEME_JSON: &str = r#"${JSON.stringify(theme, null, 2)}
"#;

/// Colors, each with its light and dark value.
pub mod color {
    use super::AdaptiveColor;

${rustColors}
}

/// Lengths in points: the radius ladder, the type scale, the mark line.
pub mod number {
${rustNumbers}
}

/// Durations in milliseconds: a row's hover, a fade, a size change, a slide,
/// a mark fading, a wait before a loading state, a skeleton's pulse.
pub mod motion {
${rustMotion}
}

/// Cubic Bézier curves (x1, y1, x2, y2): in place, entering, exiting, a
/// finger's sheet, a loop.
pub mod ease {
${rustEase}
}

/// Box shadows, by appearance (CSS \`box-shadow\` lists).
pub mod shadow {
    use super::Shadow;

${rustShadows}
}
`,
);
// As cargo fmt leaves it, so the generated file and the formatted one agree.
execFileSync("rustfmt", ["--edition", "2024", "crates/agentui/src/theme/tokens.rs"]);
console.log("crates/agentui/src/theme/tokens.rs");

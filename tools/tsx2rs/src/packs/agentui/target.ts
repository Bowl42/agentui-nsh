// The agentui crate as the back end's target: where its theme tokens live
// (`crate::theme::color`, `crate::style::radius_md`), its own utilities, the
// platform mappings (lowering.json), the components of a file it generates (generate.json), and
// the generated header.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { FileIR } from "../../core/ir.ts";
import type { ElementRule, StateVariant, Target } from "../../core/rust/emit.ts";
import type { ValueWriter } from "../../core/rust/style.ts";
import { snake } from "../../core/types.ts";
import { type Call, lowerToken, type LowerOptions } from "../shadcn/lower.ts";
import { repoRoot } from "./project.ts";
import { viewersEffect, viewersHook, viewersElement, viewersLibCall, viewersLibFields, viewersLibName, viewersRewrite } from "../../core/rust/area-viewers.ts";
import { shellEffect, shellElement, shellFileRewrite, shellHook, shellRewrite } from "../../core/rust/area-shell.ts";

const here = dirname(fileURLToPath(import.meta.url));
const shadcn = JSON.parse(readFileSync(join(here, "..", "shadcn", "elements.json"), "utf8"));
const generate = JSON.parse(readFileSync(join(here, "generate.json"), "utf8"));
const own = JSON.parse(readFileSync(join(here, "lowering.json"), "utf8"));
const api = JSON.parse(readFileSync(join(here, "api.json"), "utf8"));

/** The style helpers of `crate::style` a theme number lowers to, per method. */
/** ui Text's sizes and tones by the Tailwind name. */
const textSizes: Record<string, string> = { "2xs": "Xs2", xs: "Xs", "2sm": "Sm2", sm: "Sm", md: "Md", base: "Base", lg: "Lg", display: "Display", readout: "Readout" };
const textTones: Record<string, string> = { foreground: "Default", "muted-foreground": "Muted", "subtle-foreground": "Subtle", destructive: "Destructive", success: "Success", warning: "Warning", info: "Info" };
let tUses = new Set<string>();

const radiusHelpers = new Set(["radius-xs", "radius-sm", "radius-md", "radius-lg"]);

export function agentuiTarget(rev: string, theme = join(repoRoot, "theme.json")): Target {
  const vars = JSON.parse(readFileSync(theme, "utf8")).cssVars;
  const opts: LowerOptions = {
    colors: new Set([...Object.keys(vars.light), ...Object.keys(vars.dark)]),
    numbers: new Set(Object.keys(vars.theme).filter((k) => !k.startsWith("font-"))),
    utilities: own.utilities as Record<string, Call | null>,
  };
  const cache = new Map<string, ReturnType<typeof lowerToken>>();
  // The theme's derived tokens (scripts/theme.ts: the colors agentui's classes mix): an arbitrary
  // value equal to one's definition is that token (`bg-[color-mix(in_oklch,var(--secondary),…)]`).
  const norm = (v: string) => v.replace(/_/g, " ").replace(/\s+/g, "").toLowerCase();
  const derived = new Map<string, string>();
  for (const m of readFileSync(join(repoRoot, "scripts", "theme.ts"), "utf8").matchAll(/^\s*"([\w-]+)":\s*"(color-mix\([^"]+\))",?$/gm)) derived.set(norm(m[2]), m[1]);
  const px = (v: string) => Number(v.replace(/px$/, ""));
  const resolve = (tok: string): string => {
    const parts = tok.split(":");
    let u = parts.pop()!;
    const arb = u.match(/^([a-z-]+)-\[(.+)\]$/);
    if (arb && derived.has(norm(arb[2]))) u = `${arb[1]}-${derived.get(norm(arb[2]))}`;
    // min(var(--radius-md),10px): evaluated against the theme, a token when it is the smaller.
    const mn = u.match(/^([a-z-]+)-\[min\(var\(--([\w-]+)\),(\d+)px\)\]$/);
    if (mn && vars.theme[mn[2]] && px(vars.theme[mn[2]]) <= Number(mn[3])) u = `${mn[1]}-(--${mn[2]})`;
    // calc(var(--radius)-3px): evaluated against the theme into points.
    const cv = u.match(/^([a-z-]+)-\[calc\(var\(--([\w-]+)\)-(\d+)px\)\]$/);
    if (cv && vars.theme[cv[2]]) u = `${cv[1]}-[${px(vars.theme[cv[2]]) - Number(cv[3])}px]`;
    return [...parts, u].join(":");
  };
  return {
    lowerToken: (tok) => {
      let l = cache.get(tok);
      if (!l) cache.set(tok, (l = { ...lowerToken(resolve(tok), opts), token: tok }));
      return l;
    },
    element: (module, tag) => {
      const key = `${module ?? "#host"}#${tag}`;
      const rule = (own.elements[key] ?? shadcn.elements[key]) as ElementRule | undefined;
      // agentui aliases both elevations to shadow-float. Resolve them on
      // the floating surfaces before the generic shadow utilities win.
      if (rule && (key === "@base-ui/react/popover#Popover.Popup" || key === "@base-ui/react/preview-card#PreviewCard.Popup")) {
        return { ...rule, classes: { ...rule.classes, "shadow-md": "shadow-float", "shadow-lg": "shadow-float" } };
      }
      // base-ui's ContextMenu parts are its Menu's (the same parts; a secondary press or a held
      // finger opens it): their rules.
      const cm = !rule && module === "@base-ui/react/context-menu" ? tag.match(/^ContextMenu\.(\w+)$/) : null;
      if (cm) return (own.elements[`@base-ui/react/menu#Menu.${cm[1]}`] ?? shadcn.elements[`@base-ui/react/menu#Menu.${cm[1]}`]) as ElementRule | undefined;
      // base-ui's NavigationMenu popup parts, each Item's Content its own held popup (area-shell.ts):
      // its Popover's.
      const nm = !rule && module === "@base-ui/react/navigation-menu" ? tag.match(/^NavigationMenu\.(Portal|Positioner|Popup|Trigger)$/) : null;
      if (nm) return shadcn.elements[`@base-ui/react/popover#Popover.${nm[1]}`] as ElementRule | undefined;
      return rule;
    },
    stateVariant: (v) => (own.stateVariants?.[v] ?? shadcn.stateVariants[v]) as StateVariant | undefined,
    writer: (uses): ValueWriter => (
      (tUses = uses),
      {
      color(token, bound, opacity) {
        uses.add("crate::theme::color");
        const f = `color::${snake(token)}`;
        if (opacity === undefined) return bound ? `${f}()` : f;
        const v = `${f}().opacity(${opacity})`;
        return bound ? v : `|| ${v}`;
      },
      number(token, method, bound) {
        // In a binding a value (a closure there would bind again on each run).
        if (method === "rounded" && bound) {
          uses.add("crate::theme::number");
          return `px(number::${snake(token)}())`;
        }
        if (method === "rounded" && radiusHelpers.has(token)) {
          const h = snake(token);
          uses.add(`crate::style::${h}`);
          return `${h}()`;
        }
        uses.add("crate::theme::number");
        if (method === "rounded") {
          uses.add("crate::style::radius");
          return `radius(number::${snake(token)})`;
        }
        if (method === "line_height") uses.add("nsh_core::LineHeight");
        const v = method === "line_height" ? `LineHeight::Points(px(number::${snake(token)}()))` : `px(number::${snake(token)}())`;
        return bound ? v : `move || ${v}`;
      },
    }),
    groupRead: (v) => (v === "$comment" ? undefined : own.groupReads?.[v]),
    slotClasses: (slot) => (slot === "$comment" ? undefined : own.slotClasses?.[slot]),
    only: (file) => generate.only[file],
    unregistered: (file) => generate.unregistered?.[file] ?? [],
    api: (file) => (file === "$comment" ? undefined : api[file]),
    rewriteComponent: (file, c, ir) =>
      shellRewrite(c, file === "$comment" ? undefined : api[file]?.rewrite?.[c.name], (n) => {
        const d = ir?.decls.find((x) => x.kind === "const" && x.name === n);
        return d?.kind === "const" ? d.init?.trim().match(/^["']([^"'\\]*)["']$/)?.[1] : undefined;
      }),
    hookBinds: (hook) => (hook === "$comment" ? undefined : own.hooks?.[hook]),
    // A CSS text run in a flex row shrinks (flex-shrink 1, down to its words): nsh's text does not by default.
    textRun: 'text("").flex_shrink(1.0).min_w_0()',
    linkForm: { tag: "a", button: "button", uses: ["crate::style::PartTestId"] },
    text: {
      ctor: "text()",
      uses: ["super::text::text"],
      tags: ["div", "p", "span", "label", "h1", "h2", "h3", "h4", "legend", "kbd"],
      methods: ["text_size", "font_weight", "text_color", "font_family", "text_center", "text_left", "text_right", "line_height"],
      prop(call) {
        const a = call.args[0];
        if (call.method === "text_size" && a?.k === "number") {
          const size = textSizes[a.token.replace(/^text-/, "")];
          if (!size) return undefined;
          tUses.add("super::text::TextSize");
          return `.size(TextSize::${size})`;
        }
        if (call.method === "font_weight" && a?.k === "const") {
          const w = { "FontWeight::NORMAL": "Normal", "FontWeight::MEDIUM": "Medium", "FontWeight::SEMIBOLD": "Semibold" }[a.rust];
          if (!w) return undefined;
          tUses.add("super::text::TextWeight");
          return `.weight(TextWeight::${w})`;
        }
        if (call.method === "text_color" && a?.k === "color" && a.opacity === undefined && textTones[a.token]) {
          tUses.add("super::text::TextTone");
          return `.tone(TextTone::${textTones[a.token]})`;
        }
        return undefined;
      },
      sizeType: "TextSize",
      inheritTone: ".tone(TextTone::Inherit)",
    },
    role: (aria) => shadcn.roles[aria] ?? undefined,
    iconName: (ref) => {
      const m = ref.match(/^(\w+?)Icon$/);
      if (!m) return undefined;
      tUses.add("super::icon::IconName");
      return `IconName::${m[1]}`;
    },
    baseBorderColor: shadcn.baseBorderColor,
    baseTextColor: shadcn.baseTextColor,
    breakpoint: (v) => (v === "$comment" ? undefined : shadcn.breakpoints[v]),
    typeUses: { IconName: "super::icon::IconName", IconSize: "super::icon::IconSize", IconTone: "super::icon::IconTone", TextSize: "super::text::TextSize", TextTone: "super::text::TextTone", TextWeight: "super::text::TextWeight", LinkOpenWith: "nsh_base::LinkOpenWith" },
    icon: {
      ctor: "icon()",
      uses: ["super::icon::icon", "super::icon::IconSize", "super::icon::IconTone"],
      size: (pt) => `.size(IconSize::${({ 8: "Xxs", 12: "Xs", 14: "Sm", 16: "Md", 20: "Lg", 24: "Xl", 32: "Xl2" } as Record<number, string>)[pt] ?? "Md"})`,
      tone: (t) => `.tone(${t?.replace("TextTone::", "IconTone::") ?? "IconTone::Default"})`,
      // The icon tones (ui Icon's) by the theme's text colors.
      toneOf: (token) => {
        const tones: Record<string, string> = { foreground: "Default", "muted-foreground": "Muted", "subtle-foreground": "Subtle", destructive: "Destructive", success: "Success", warning: "Warning", info: "Info", primary: "Primary", "primary-foreground": "PrimaryForeground", "secondary-foreground": "SecondaryForeground", "accent-foreground": "AccentForeground", "sidebar-foreground": "SidebarForeground" };
        return tones[token] ? `IconTone::${tones[token]}` : undefined;
      },
    },
    libCall: (module, fn, args, tx) => viewersLibCall(module, fn, args, tx),
    libFields: (type) => viewersLibFields(type),
    libName: (module, name) => viewersLibName(module, name),
    areaElement: (file, j, cx) => viewersElement(file, j, cx) ?? shellElement(file, j),
    rewriteFile: (ir) => { const v = viewersRewrite(ir) ?? ir; return shellFileRewrite(v) ?? v; },
    areaEffect: (file, component, h, tx) => viewersEffect(file, component, h, tx) ?? shellEffect(file, component, h, tx),
    libHook: (h, tx) => viewersHook(h, tx) ?? shellHook(h),
    // Lists api.json names unbounded (a terminal's lines): nsh's virtualized list.
    virtualList: (file, component, list) => !!(file !== "$comment" && api[file]?.virtual?.[component]?.includes(list)),
    header: (file: FileIR, names: string) => [
      `//! ${names}: generated by tsx2rs from agentui \`${file.file}\` (${rev}).`,
      "//! Do not edit: change the compiler (tools/tsx2rs) and regenerate.",
      `//! source-sha256: ${file.sha256}`,
    ],
  };
}

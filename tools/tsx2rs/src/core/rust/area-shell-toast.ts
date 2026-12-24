// App shell: agentui's Toaster on nsh-base's toast stack (api.json `native: "toast"`,
// "Toast"). base-ui's Toast parts and its manager are crate::shell::toast's runtime (nsh-base's
// ToastManager, ToastStack and Toast); what is generated is agentui's look, read from its parts'
// classes here: the toast's surface and content row, its title, description, action and close
// buttons, the kinds' icons, the viewport's place and gap, and the stack's motion variables.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { agentuiRoot } from "../../packs/agentui/project.ts";
import type { ClassIR, ComponentIR, JsxIR } from "../ir.ts";

type El = JsxIR & { k: "el" };

/** Class literals of a class expression, both arms of a condition included (`cond` → then, else). */
function lits(c: ClassIR | undefined, arm?: "then" | "else"): string[] {
  if (!c) return [];
  if (c.k === "lit") return c.v.split(/\s+/).filter(Boolean);
  if (c.k === "cn") return c.args.flatMap((a) => lits(a, arm));
  if (c.k === "cond" && arm) return lits(arm === "then" ? c.then : c.else, arm);
  return [];
}

/** The emitter's surface this lowering uses (emit.ts's Emitter). */
export interface ToastEmitter {
  c: ComponentIR;
  file: { file: string; decls: { kind: string; name?: string; source?: string }[] };
  fields: { tsName: string; field: string; attrs?: string[]; kind?: string; enumName?: string }[];
  events: { name: string; doc: string; args?: { name: string; rust: string }; fields?: { name: string; rust: string }[]; react?: string }[];
  enums: { name: string; doc: string; variants: { name: string; literal: string; doc: string; rename?: string }[]; default: string; methods: string[] }[];
  prelude: string[];
  needsChildren: boolean;
  moduleItems: Map<string, string>;
  uses: Set<string>;
  addField(a: { tsName: string; rust: string; doc: string; rename?: string }): ToastEmitter["fields"][number];
  findEl(j: JsxIR | null | undefined, test: (e: El) => boolean): El | undefined;
  nshClasses(tokens: string[]): string[];
  todo(what: string, where: string): string;
}

const pascal = (s: string) => s.replace(/(^|-)(\w)/g, (_, __, c: string) => c.toUpperCase());

export function nativeToast(em: ToastEmitter): string {
  const comp = (n: string) => em.file.decls.find((d) => d.kind === "component" && d.name === n) as ComponentIR | undefined;
  const rootEl = (n: string) => em.findEl(comp(n)?.returns[0]?.jsx, (e) => e.tagKind !== "fragment" && e.tagKind !== "provider");
  const cls = (e: El | undefined, arm?: "then" | "else") => lits(e?.attrs.find((a) => a.form === "class")?.class, arm);
  const str = (s: string) => JSON.stringify(s);
  const joined = (toks: string[]) => str(em.nshClasses(toks).join(" "));
  const toast = cls(rootEl("Toast"));
  const content = cls(rootEl("ToastContent"));
  const viewport = rootEl("ToastViewport");
  const vp = cls(viewport);
  if (!toast.length || !content.length || !vp.length) return em.todo("native toast: agentui's Toast parts", em.c.name);
  // The surface: the toast's own look (no variant: the state classes are base-ui's motion), and its
  // content's row; the content fills the toast (`h-full`).
  const plain = (t: string) => !t.includes(":") && !/^(group\/|\[|h-|w-|z-|origin-|absolute|relative|pointer-events|right-|bottom-|will-change|select-none|outline-none)/.test(t);
  const surface = [...toast.filter(plain), ...content.filter((t) => plain(t) && !/^(transition|motion-)/.test(t))];
  if (surface.includes("flex") && !surface.some((t) => /^flex-(row|col)/.test(t))) surface.push("flex-row");
  // The text color the toast gives its texts (nsh's text does not inherit a view's).
  const ink = toast.find((t) => /^text-[a-z-]+$/.test(t) && !/^text-(xs|sm|base|lg|xl|2xl)$/.test(t));
  const title = [...cls(rootEl("ToastTitle")), ...(ink ? [ink] : [])];
  const desc = cls(rootEl("ToastDescription"));
  // The texts' column: ToastList's `div` between the icon and the action.
  const listSrc = em.file.decls.find((d) => d.name === "ToastList")?.source ?? "";
  const texts = listSrc.match(/<div className="([^"]*)"/)?.[1].split(/\s+/) ?? [];
  // The buttons: the `render` default of ToastAction and ToastClose (a Button's variant and size).
  const renderOf = (n: string) => {
    const d = comp(n)?.props.find((p) => p.name === "render")?.default ?? "";
    const v = d.match(/variant="([\w-]+)"/)?.[1] ?? "default";
    const s = d.match(/size="([\w-]+)"/)?.[1] ?? "default";
    return `ButtonVariant::${pascal(v)}, ButtonSize::${pascal(s)}`;
  };
  const actionCls = cls(rootEl("ToastAction"));
  const closeEl = rootEl("ToastClose");
  const closeCls = cls(closeEl).filter((t) => !/^after:/.test(t));
  const closeLabel = closeEl?.attrs.find((a) => a.name === "aria-label")?.value?.replace(/^"|"$/g, "") ?? "Close";
  const closeIcon = em.findEl(closeEl, (e) => e.tag === "HugeiconsIcon")?.attrs.find((a) => a.name === "icon")?.value?.match(/^(\w+?)Icon$/)?.[1] ?? "Cancel01";
  const tones: Record<string, string> = { "muted-foreground": "Muted", foreground: "Default", destructive: "Destructive" };
  const closeTone = tones[closeCls.find((t) => /^text-[a-z-]+$/.test(t))?.slice(5) ?? ""] ?? "Muted";
  // The kinds' marks: ToastIcon's `if (type === "x") icon = <HugeiconsIcon icon={YIcon} className=".."/>`.
  const iconC = comp("ToastIcon");
  // (a `let` assigned in render: its statements read from the source).
  const marks: string[] = [];
  const lines = iconC ? readFileSync(join(agentuiRoot(), em.file.file), "utf8").split("\n").slice(iconC.loc.line - 1, iconC.loc.end).join("\n") : "";
  for (const m of lines.matchAll(/type === "(\w+)"\)\s*\{\s*icon = \(\s*<HugeiconsIcon icon=\{(\w+?)Icon\}([^>]*?)\/>/g)) {
    const c = m[3].match(/className="([^"]*)"/)?.[1].split(/\s+/) ?? [];
    const tone = c.map((t) => tones[t.replace(/^text-/, "")]).find(Boolean);
    marks.push(`crate::shell::toast::ToastKind::${pascal(m[1])} => Some((IconName::${m[2]}, ${tone ? `Some(IconTone::${tone})` : "None"}, ${c.includes("animate-spin")})),`);
  }
  const markCls = cls(em.findEl(iconC?.returns.at(-1)?.jsx, (e) => e.tag === "span")).filter((t) => !t.startsWith("[&"));
  // The viewport: its inset from the edges (`inset-x-4`), its width (`max-w-sm`), its gap (`gap-3`).
  const rem = (t: string | undefined, d: number) => (t ? Number(t) * 4 : d);
  const edge = rem(vp.map((t) => t.match(/^inset-x-([\d.]+)$/)?.[1]).find(Boolean), 16);
  const widths: Record<string, number> = { xs: 320, sm: 384, md: 448, lg: 512 };
  const width = widths[vp.map((t) => t.match(/^max-w-(\w+)$/)?.[1]).find(Boolean) ?? "sm"] ?? 384;
  const gap = rem(vp.map((t) => t.match(/^gap-([\d.]+)$/)?.[1]).find(Boolean), 12);
  // The end inset's variable (`--toast-inset-end`): a prop of its own.
  const insetVar = vp.join(" ").match(/var\(--([\w-]+),0px\)/)?.[1];
  // The stack's variables: `[--gap:0.75rem]`, `[--peek:0.75rem]`, `--toast-index)*0.1`.
  const all = toast.join(" ");
  const remVar = (n: string, d: number) => {
    const v = all.match(new RegExp(`\\[--${n}:([\\d.]+)rem\\]`))?.[1];
    return v ? Number(v) * 16 : d;
  };
  const step = Number(all.match(/--toast-index\)\*([\d.]+)\)/)?.[1] ?? 0.1);
  // base-ui's swipe directions by place (`swipeDirection={c ? [..] : [..]}`), each place's list.
  const swipeA = rootEl("Toast")?.attrs.find((a) => a.name === "swipeDirection")?.value ?? "";
  const arms = [...swipeA.matchAll(/\[([^\]]*)\]/g)].map((m) => [...m[1].matchAll(/"(\w+)"/g)].map((x) => x[1]));
  const swipe = (i: number) => `&[${(arms[i]?.length ? arms[i] : ["right"]).map((d) => `nsh_base::SwipeDirection::${pascal(d)}`).join(", ")}]`;
  const topArm = /=== "top-end"/.test(swipeA) ? [1, 0] : [0, 1];

  // Props: agentui's `position`, `pinned`, `toastManager` and the end inset.
  em.fields = em.fields.filter((f) => f.tsName === "children");
  const posName = "ToastPosition";
  const posDflt = em.c.props.find((p) => p.name === "position")?.default?.replace(/^"|"$/g, "") ?? "bottom-end";
  if (!em.enums.some((e) => e.name === posName))
    em.enums.push({ name: posName, doc: "Where toasts show (agentui's `ToastPosition`): the window's bottom or top end.", variants: ["bottom-end", "top-end"].map((v) => ({ name: pascal(v), literal: v, doc: `\`"${v}"\`.`, rename: v })), default: posDflt, methods: [] });
  const pos = em.addField({ tsName: "position", rust: posName, doc: "Where the toasts show: the window's bottom end, or its top end (under a titlebar and the status bar)." });
  pos.kind = "enum";
  pos.enumName = posName;
  pos.attrs = ["#[prop(default)]"];
  const pinned = em.addField({ tsName: "pinned", rust: "Option<Slot>", doc: "A card that stays where the toasts show, not a toast (asking to allow notifications), the toasts beside it, away from the window's edge." });
  const mgr = em.addField({ tsName: "toastManager", rust: "Option<crate::shell::toast::ToastManager>", doc: "The manager whose toasts it shows (base-ui's `toastManager`): the app's [`toast`] without one." });
  const inset = insetVar
    ? em.addField({ tsName: insetVar.replace(/^toast-/, "").replace(/-(\w)/g, (_, c: string) => c.toUpperCase()), rust: "f32", doc: `What the app keeps at the window's end (agentui's \`--${insetVar}\`, a native view the toasts cannot cover), in points.` })
    : undefined;
  if (inset) inset.attrs = ["#[prop(default)]"];
  const items = em.addField({ tsName: "items", rust: "Option<Vec<crate::shell::toast::JsToastItem>>", doc: "Toasts driven from JS (`toast()` bridge); `None` uses the Rust toast manager." });
  const renderAction = em.addField({ tsName: "renderAction", rust: "Option<Renderer<SharedString>>", doc: "Renders a JS toast's action element by toast id." });
  if (!em.events.some((e) => e.name === "Dismiss")) {
    em.events.push({ name: "Dismiss", doc: "A toast closed by button, swipe, Escape, or timeout (`onDismiss`).", args: { name: "id", rust: "SharedString" } });
  }
  em.needsChildren = true;
  for (const u of ["super::icon::IconName", "super::icon::IconTone", "super::button::ButtonVariant", "super::button::ButtonSize"]) em.uses.add(u);
  em.moduleItems.set(
    "toast-api",
    [
      "/// agentui's toast manager (base-ui's): `toast()` is the app's (agentui's `toast`), `create_toast_manager` a new one, `use_toast_manager` the Toaster's around the caller.",
      "pub use crate::shell::toast::{ToastAction, ToastId, ToastKind, ToastManager, ToastOptions, create_toast_manager, toast, use_toast_manager};",
    ].join("\n"),
  );
  const look = [
    "crate::shell::toast::ToastLook {",
    `surface: ${joined(surface)},`,
    `texts: ${joined(texts)},`,
    `title: ${joined(title)},`,
    `description: ${joined(desc)},`,
    `action: (${renderOf("ToastAction")}, ${joined(actionCls)}),`,
    `close: (${renderOf("ToastClose")}, ${joined(closeCls.filter((t) => !/^(text-|hover:text-)/.test(t)))}, IconName::${closeIcon}, IconTone::${closeTone}, ${str(closeLabel)}),`,
    `mark: ${joined(markCls)},`,
    `marks: |k| match k { ${marks.join(" ")}${marks.length < 5 ? " _ => None" : ""} },`,
    `edge: ${edge.toFixed(1)}, width: ${width.toFixed(1)}, gap: ${gap.toFixed(1)},`,
    `stack: (${remVar("gap", 12).toFixed(1)}, ${remVar("peek", 12).toFixed(1)}, ${step}),`,
    `swipe: (${swipe(topArm[0])}, ${swipe(topArm[1])}),`,
    "}",
  ].join(" ");
  em.prelude.push(
    `let look = ${look};`,
    `let place = move || match props.${pos.field}.get() { ${posName}::BottomEnd => crate::shell::toast::ToastPlace::BottomEnd, ${posName}::TopEnd => crate::shell::toast::ToastPlace::TopEnd };`,
  );
  return `crate::shell::toast::toaster_with(look, untracked(|| props.${mgr.field}.get()), place, move || ${inset ? `props.${inset.field}.get()` : "0.0"}, props.${pinned.field}, props.children, Some(crate::shell::toast::JsToastBridge { items: props.${items.field}, render_action: props.${renderAction.field}, on_dismiss: std::rc::Rc::new(move |id| cx.emit(${em.c.name}Event::Dismiss(id))) }))`;
}

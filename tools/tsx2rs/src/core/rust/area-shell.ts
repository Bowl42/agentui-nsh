// App shell, navigation, and pages: rewrites of a component's IR before it is emitted
//. Called through the Target (`Target.rewrite`), so the generic emitter keeps no
// area code. Each rewrite is plain IR in, IR out.
import type { AttrIR, ClassIR, ComponentIR, FileIR, HookUseIR, JsxIR } from "../ir.ts";
import type { Attach } from "./dom.ts";
import type { Tx } from "./stmt.ts";

/** What api.json's `rewrite` names for a component: React machinery nsh's own shapes do (the
 * held hint's open state, its pointer handlers), not generated. */
export interface ShellRewrite {
  /** Locals, hooks (by a name they bind, or `useEffect#n`) and attributes (`onPointerEnter`) not
   * generated. A JSX `x && <A/>` whose `x` is dropped is `<A/>`; an attribute reading a dropped
   * name is dropped. */
  drop?: string[];
  /** Attributes the root takes beside agentui's (an expression each): what nsh's accessibility
   * needs said where agentui's DOM says it another way (a busy mark's state). */
  add?: Record<string, string>;
  /** A hook (by a name it binds) or local whose source is a browser's machinery around what it
   * does: its argument (a hook's) or initializer (a local's) as nsh does it, in TS the translator
   * compiles (a setter without the cookie it also writes). */
  replace?: Record<string, string>;
  /** Class tokens as nsh lays them out (`fixed` inside the shell: `absolute`; `h-svh`: none,
   * its insets give the height); an empty string drops the token. */
  classes?: Record<string, string>;
  /** JSX children `c && <A/>` removed, by their condition's text (a screen reader's text the
   * element's name says instead, given in `add`). */
  remove?: string[];
  /** Props the component takes beside agentui's, by name and TS type: a number named as a CSS
   * variable its root's style sets (`sidebarWidth` for `--sidebar-width`) sets it, as a caller's
   * `style` does in agentui (AgentApp's resizable width). */
  props?: Record<string, string>;
  /** Expressions of its JSX (conditions, attribute values) as nsh says them, by their text: React's
   * `React.Children.toArray(children).length === 0` the app's own `isEmpty` (nsh's children only
   * tell whether there are any). */
  exprs?: Record<string, string>;
  /** Elements (by `data-slot`) that are one text, their content inline: a span cut to its line
   * (`truncate`) holding the caller's label, which a view's `truncate` would not reach. */
  texts?: string[];
}

const TOOLTIP = "@/components/ui/tooltip";

/** The component as the emitter takes it: agentui's Tooltip parts held by their trigger, and the
 * names api.json drops gone. */
export function shellRewrite(c: ComponentIR, rw: ShellRewrite | undefined, consts: (name: string) => string | undefined = () => undefined): ComponentIR {
  let out = c;
  out = boundRender(out);
  if (rw?.drop?.length) out = dropNames(out, new Set(rw.drop));
  if (rw?.replace) out = replaced(out, rw.replace);
  if (rw?.exprs) out = { ...out, returns: out.returns.map((r) => ({ ...r, jsx: r.jsx && mapExprs(r.jsx, rw.exprs!) })) };
  if (rw?.texts?.length) out = { ...out, returns: out.returns.map((r) => ({ ...r, jsx: r.jsx && asTexts(r.jsx, new Set(rw.texts)) })) };
  if (rw?.remove?.length) out = { ...out, returns: out.returns.map((r) => ({ ...r, jsx: r.jsx && removeAnd(r.jsx, new Set(rw.remove)) })) };
  if (rw?.classes) out = { ...out, returns: out.returns.map((r) => ({ ...r, jsx: r.jsx && mapJsxClasses(r.jsx, (t) => rw.classes![t] ?? t) })) };
  if (rw?.props) {
    const rust = (ts: string) => (ts === "number" ? "f64" : ts === "boolean" ? "bool" : "SharedString");
    // A prop the component has is retyped (a node taken as text: `label: "string"`); others are added.
    const props = out.props.map((p) => (rw.props![p.name] !== undefined && p.role !== "value" ? { ...p, ts: rw.props![p.name], type: { rust: rust(rw.props![p.name]) }, role: "value" as const } : p));
    out = { ...out, props: [...props, ...Object.entries(rw.props).filter(([n]) => !out.props.some((p) => p.name === n)).map(([name, ts]) => ({ name, ts, type: { rust: rust(ts) }, optional: true, role: "value" as const }))] };
  }
  const add = Object.entries(rw?.add ?? {}).map(([name, value]): AttrIR => ({ name, form: "aria", value }));
  if (add.length) out = { ...out, returns: out.returns.map((r) => (r.jsx?.k === "el" ? { ...r, jsx: { ...r.jsx, attrs: [...r.jsx.attrs, ...add] } } : r)) };
  return { ...out, returns: out.returns.map((r) => ({ ...r, jsx: r.jsx && heldDialogs(heldTooltips(r.jsx), consts) })) };
}

function replaced(c: ComponentIR, by: Record<string, string>): ComponentIR {
  const hooks = c.hooks.map((h) => {
    const b = h.binds.find((x) => by[x] !== undefined);
    return b ? { ...h, args: [by[b], ...(h.args ?? []).slice(1)] } : h;
  });
  const locals = c.locals.map((l) => (by[l.name] !== undefined ? { ...l, init: by[l.name], text: `${l.name} = ${by[l.name]}` } : l));
  return { ...c, hooks, locals };
}

/** The elements of these slots as one text each (`nsh-text`, lowering's `text("")`). */
function asTexts(j: JsxIR, slots: Set<string>): JsxIR {
  if (j.k === "expr") return { ...j, then: j.then && asTexts(j.then, slots), else: j.else && asTexts(j.else, slots), body: j.body && asTexts(j.body, slots) };
  if (j.k !== "el") return j;
  const slot = j.attrs.find((a) => a.name === "data-slot")?.value;
  const tag = j.tagKind === "host" && slot && slots.has(slot) ? "nsh-text" : j.tag;
  return { ...j, tag, children: j.children.map((c) => asTexts(c, slots)) };
}

/** Each expression's text with `by`'s texts replaced (whole texts or parts of one). */
function mapExprs(j: JsxIR, by: Record<string, string>): JsxIR {
  const sub = (t: string) => Object.entries(by).reduce((acc, [k, v]) => acc.split(k).join(v), t);
  if (j.k === "expr") return { ...j, text: sub(j.text), then: j.then && mapExprs(j.then, by), else: j.else && mapExprs(j.else, by), body: j.body && mapExprs(j.body, by) };
  if (j.k !== "el") return j;
  const attrs = j.attrs.map((a) => ({ ...a, value: a.value !== undefined && !a.str ? sub(a.value) : a.value, jsx: a.jsx && mapExprs(a.jsx, by) }));
  return { ...j, attrs, children: j.children.map((c) => mapExprs(c, by)) };
}

const reads = (text: string | undefined, names: Set<string>) => !!text && [...names].some((n) => new RegExp(`(^|[^\\w.])${n.replace(/[#$]/g, "\\$&")}\\b`).test(text));

function dropNames(c: ComponentIR, names: Set<string>): ComponentIR {
  const ordinal = new Map<string, number>();
  const hooks = c.hooks.filter((h) => {
    const n = (ordinal.get(h.hook) ?? 0) + 1;
    ordinal.set(h.hook, n);
    return !(names.has(`${h.hook}#${n}`) || h.binds.some((b) => names.has(b)));
  });
  // A state's setter goes with its value.
  for (const h of c.hooks) if (!hooks.includes(h)) for (const b of h.binds) names.add(b);
  const locals = c.locals.filter((l) => !names.has(l.name));
  const walk = (j: JsxIR): JsxIR | null => {
    if (j.k === "expr") {
      if (j.form === "and" && j.then && /^\w+$/.test(j.text.split("&&")[0].trim()) && names.has(j.text.split("&&")[0].trim())) return walk(j.then);
      return { ...j, then: j.then && (walk(j.then) ?? undefined), else: j.else && (walk(j.else) ?? undefined), body: j.body && (walk(j.body) ?? undefined) };
    }
    if (j.k !== "el") return j;
    const attrs = j.attrs.filter((a) => !names.has(a.name) && !(a.form !== "class" && reads(a.value, names))).map((a) => (a.jsx ? { ...a, jsx: walk(a.jsx) ?? undefined } : a));
    return { ...j, attrs, children: j.children.map(walk).filter((x): x is JsxIR => !!x) };
  };
  return { ...c, hooks, locals, returns: c.returns.map((r) => ({ ...r, jsx: r.jsx && walk(r.jsx) })) };
}

/** `<Tooltip {..}><TooltipTrigger render={<X/>} className=".."/><TooltipContent {..}>c</TooltipContent></Tooltip>`
 * is X (with the trigger's classes and children) holding `<Tooltip {..Tooltip's and Content's}>c</Tooltip>`
 * as its hint (a `tooltip` attribute: crate::ui::tooltip's held shape, rules.md section 10). A
 * trigger without `render` is base-ui's: a button holding its children. */
export function heldTooltips(j: JsxIR): JsxIR {
  if (j.k === "expr") return { ...j, then: j.then && heldTooltips(j.then), else: j.else && heldTooltips(j.else), body: j.body && heldTooltips(j.body) };
  if (j.k !== "el") return j;
  const kids = j.children.map(heldTooltips);
  if (j.module === TOOLTIP && j.tag === "Tooltip") {
    const els = kids.filter((k): k is JsxIR & { k: "el" } => k.k === "el");
    const trig = els.find((k) => k.module === TOOLTIP && k.tag === "TooltipTrigger");
    const content = els.find((k) => k.module === TOOLTIP && k.tag === "TooltipContent");
    if (trig && content && els.length === 2) {
      const hint: JsxIR = { ...j, attrs: [...j.attrs, ...content.attrs], children: content.children };
      const tooltip: AttrIR = { name: "tooltip", form: "hint", jsx: hint };
      const render = trig.attrs.find((a) => a.form === "render" && a.jsx?.k === "el")?.jsx as (JsxIR & { k: "el" }) | undefined;
      const own = trig.attrs.filter((a) => a.form !== "render");
      // A trigger rendered as another popup's trigger (a menu's, `render={<DropdownMenuTrigger>}`):
      // that composition is the held popup's (emit's), which holds this hint too.
      if (render && render.tagKind === "component" && /Trigger$/.test(render.tag)) return { ...j, children: kids };
      if (render) {
        // base-ui's render composition: the trigger's classes after the element's own.
        const cls = own.find((a) => a.form === "class");
        const attrs = render.attrs.filter((a) => !(cls && a.form === "class")).concat(own.filter((a) => a.form !== "class"));
        const merged = cls ? mergeClass(render.attrs.find((a) => a.form === "class"), cls) : undefined;
        return { ...render, attrs: [...attrs, ...(merged ? [merged] : []), tooltip], children: render.children.length ? render.children : trig.children };
      }
      return { k: "el", tag: "button", tagKind: "host", attrs: [...own, tooltip], children: trig.children, loc: trig.loc };
    }
  }
  // A trigger that only covers its parent (`absolute inset-0`, nothing in it): the hint is the
  // parent's own, one view fewer (a status mark in each row of a list).
  const cover = kids.find((k): k is JsxIR & { k: "el" } => k.k === "el" && !k.children.length && k.attrs.some((a) => a.name === "tooltip") && coversParent(k));
  if (cover && j.tagKind === "host" && !j.attrs.some((a) => a.name === "tooltip")) {
    return { ...j, attrs: [...j.attrs.map((a) => (a.jsx ? { ...a, jsx: heldTooltips(a.jsx) } : a)), cover.attrs.find((a) => a.name === "tooltip")!], children: kids.filter((k) => k !== cover) };
  }
  return { ...j, attrs: j.attrs.map((a) => (a.jsx ? { ...a, jsx: heldTooltips(a.jsx) } : a)), children: kids };
}

function coversParent(j: JsxIR & { k: "el" }): boolean {
  const cls = j.attrs.find((a) => a.form === "class")?.class;
  const lits = (c: typeof cls): string[] => (!c ? [] : c.k === "lit" ? c.v.split(/\s+/).filter(Boolean) : c.k === "cn" ? c.args.flatMap(lits) : ["?"]);
  const l = lits(cls).sort().join(" ");
  return l === "absolute inset-0" && j.attrs.every((a) => a.form === "class" || a.name === "tooltip" || a.name === "aria-hidden");
}

function mergeClass(a: AttrIR | undefined, b: AttrIR): AttrIR {
  if (!a?.class) return b;
  return { ...b, class: { k: "cn", fn: "cn", args: [a.class, b.class!] } };
}

/** Each class token of an element tree mapped (an empty result drops it). */
function mapJsxClasses(j: JsxIR, f: (tok: string) => string): JsxIR {
  if (j.k === "expr") return { ...j, then: j.then && mapJsxClasses(j.then, f), else: j.else && mapJsxClasses(j.else, f), body: j.body && mapJsxClasses(j.body, f) };
  if (j.k !== "el") return j;
  const attrs = j.attrs.map((a) => ({ ...a, ...(a.class ? { class: mapClass(a.class, f) } : {}), ...(a.jsx ? { jsx: mapJsxClasses(a.jsx, f) } : {}) }));
  return { ...j, attrs, children: j.children.map((c) => mapJsxClasses(c, f)) };
}

function mapClass(c: ClassIR, f: (tok: string) => string): ClassIR {
  if (c.k === "lit") return { k: "lit", v: c.v.split(/\s+/).filter(Boolean).map(f).filter(Boolean).join(" ") };
  if (c.k === "cn") return { ...c, args: c.args.map((a) => mapClass(a, f)) };
  if (c.k === "cond") return { ...c, then: mapClass(c.then, f), else: c.else && mapClass(c.else, f) };
  if (c.k === "tpl") return { ...c, parts: c.parts.map((a) => mapClass(a, f)) };
  return c;
}

const SHEET = "@/components/ui/sheet";

/** `<Sheet open onOpenChange><SheetContent {..}>c</SheetContent></Sheet>` is crate::ui::sheet's held
 * Sheet (api.json `held: "dialog"`: SheetContent's props and its Root's open state, one component)
 * holding c. The Root's `{...props}` (a div's, which a sheet has no place for) and the content's
 * `ref`, `initialFocus` (nsh's dialog layer focuses the sheet), `dir` and data attributes go; a CSS
 * variable its style sets to a module const is that value in its own classes (`w-(--x)`). */
export function heldDialogs(j: JsxIR, consts: (name: string) => string | undefined): JsxIR {
  if (j.k === "expr") return { ...j, then: j.then && heldDialogs(j.then, consts), else: j.else && heldDialogs(j.else, consts), body: j.body && heldDialogs(j.body, consts) };
  if (j.k !== "el") return j;
  const kids = j.children.map((c) => heldDialogs(c, consts));
  const content = kids.length === 1 && kids[0].k === "el" && kids[0].module === SHEET && kids[0].tag === "SheetContent" ? kids[0] : undefined;
  if (j.module === SHEET && j.tag === "Sheet" && content) {
    const vars = new Map<string, string>();
    for (const a of content.attrs.filter((x) => x.form === "style" && x.value)) {
      for (const m of a.value!.matchAll(/["'](--[\w-]+)["']\s*:\s*(\w+)/g)) {
        const v = consts(m[2])?.match(/^([\d.]+)rem$/);
        if (v) vars.set(m[1], `${Number(v[1]) * 4}`);
      }
    }
    const sub = (t: string) => t.replace(/^((?:[\w-]+:)*)(w|h|min-w|max-w)-\((--[\w-]+)\)$/, (all, pre: string, k: string, n: string) => (vars.has(n) ? `${pre}${k}-${vars.get(n)}` : all));
    const own = content.attrs.filter((a) => !(a.form === "ref" || a.name === "ref" || a.name === "initialFocus" || a.name === "dir" || a.form === "data" || a.form === "style")).map((a) => (a.class ? { ...a, class: mapClass(a.class, sub) } : a));
    const root = j.attrs.filter((a) => a.form !== "spread");
    return { ...j, attrs: [...root, ...own], children: content.children };
  }
  return { ...j, attrs: j.attrs.map((a) => (a.jsx ? { ...a, jsx: heldDialogs(a.jsx, consts) } : a)), children: kids };
}

function removeAnd(j: JsxIR, conds: Set<string>): JsxIR {
  if (j.k === "expr") return { ...j, then: j.then && removeAnd(j.then, conds), else: j.else && removeAnd(j.else, conds), body: j.body && removeAnd(j.body, conds) };
  if (j.k !== "el") return j;
  const kept = j.children.filter((c) => !(c.k === "expr" && c.form === "and" && conds.has(c.text.split("&&")[0].trim())));
  return { ...j, children: kept.map((c) => removeAnd(c, conds)) };
}

/** base-ui's `useRender` bound to a name (`const comp = useRender({.., render: !tip ? render :
 * <TooltipTrigger render={render} />})`) is the element it renders where the name is placed. Returned
 * bare without a tooltip and inside agentui's Tooltip parts with one (`if (!tip) return comp; return
 * <Tooltip>{comp}<TooltipContent {..} {...tip} /></Tooltip>`, a string or its props): one element
 * holding the hint (crate::ui::tooltip's held form), its text the string prop, disabled while there
 * is none or the content's `hidden` holds; the hint is made only while it shows. */
export function boundRender(c: ComponentIR): ComponentIR {
  const h = c.hooks.find((x) => x.hook === "useRender" && x.jsx?.k === "el" && x.binds.length === 1);
  if (!h || h.jsx?.k !== "el") return c;
  const name = h.binds[0];
  const el: JsxIR = { ...h.jsx, attrs: h.jsx.attrs.map((a) => (a.form === "render" ? { ...a, value: "render" } : a)) };
  const sub = (j: JsxIR): JsxIR => {
    if (j.k === "expr") return j.text.trim() === name && (j.form === "reactive" || j.form === "value") ? el : { ...j, then: j.then && sub(j.then), else: j.else && sub(j.else), body: j.body && sub(j.body) };
    if (j.k !== "el") return j;
    return { ...j, children: j.children.map(sub) };
  };
  let returns = c.returns.map((r) => ({ ...r, jsx: r.jsx && sub(r.jsx) }));
  let props = c.props;
  let unknown = c.unknown;
  const tip = returns.length === 2 ? returns[0].when?.match(/^!(\w+)$/)?.[1] : undefined;
  const last = returns[1]?.jsx;
  const kids = last?.k === "el" && last.module === TOOLTIP && last.tag === "Tooltip" ? last.children : [];
  const content = kids[1]?.k === "el" && kids[1].tag === "TooltipContent" ? kids[1] : undefined;
  if (tip && returns[0].jsx === el && kids.length === 2 && kids[0] === el && content && content.attrs.some((a) => a.form === "spread" && a.value === tip)) {
    const attrs: AttrIR[] = content.attrs.filter((a) => a.form !== "spread").map((a) => (a.name === "hidden" ? { ...a, name: "disabled", value: `(${a.value}) || !${tip}` } : a));
    if (!attrs.some((a) => a.name === "disabled")) attrs.push({ name: "disabled", form: "reactive", value: `!${tip}` });
    const hint: JsxIR = { k: "el", tag: "Tooltip", tagKind: "component", module: TOOLTIP, attrs, children: [{ k: "expr", form: "reactive", text: tip, loc: content.loc }], loc: content.loc };
    if (el.k === "el") returns = [{ ...returns[1], jsx: { ...el, attrs: [...el.attrs, { name: "tooltip", form: "hint", jsx: hint }] } }];
    // The hint's text: the string form of the prop (its props form has no place in the held hint).
    props = props.map((p) => (p.name === tip ? { ...p, ts: "string", type: { rust: "Option<SharedString>" } } : p));
    unknown = unknown.filter((u) => !(u.what === "assignment in render" && u.text.startsWith(`${tip} =`)));
  }
  return { ...c, hooks: c.hooks.filter((x) => x !== h), returns, props, unknown };
}

const NAV = "@base-ui/react/navigation-menu";

/** agentui's NavigationMenu (base-ui's) shows every Item's Content in one shared popup (the Root's
 * Positioner, Popup and Viewport), sized and slid by the activation's direction; nsh has no such
 * part. Each Content is its own held popup (api.json `held: "popup"`): NavigationMenuPositioner's
 * Portal, Positioner and Popup around the Content's element where the Viewport is, the
 * Positioner's props (`align`, `side`, `sideOffset`) the Content's; the Root no longer places the
 * shared Positioner. Its trigger is the app's NavigationMenuTrigger. */
export function shellFileRewrite(ir: FileIR): FileIR | undefined {
  if (ir.file.endsWith("/auth-page.tsx")) return authPage(ir);
  if (ir.file.endsWith("/sidebar.tsx")) return sidebarRailRewrite(ir);
  if (!ir.file.endsWith("/navigation-menu.tsx")) return undefined;
  const comp = (n: string) => ir.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === n);
  const pos0 = comp("NavigationMenuPositioner");
  const content = comp("NavigationMenuContent");
  const root = comp("NavigationMenu");
  const cEl0 = content?.returns[0]?.jsx;
  if (!pos0 || !content || !root || cEl0?.k !== "el") return undefined;
  // The Positioner's parts around the Content: their own classes (the Content's `className` is the
  // Content's), no comment children.
  const own = (c: ClassIR): ClassIR => (c.k === "cn" ? { ...c, args: c.args.filter((a) => !(a.k === "ref" && a.name === "className")).map(own) } : c);
  const swap = (j: JsxIR, by: JsxIR): JsxIR => {
    if (j.k !== "el") return j;
    if (j.module === NAV && j.tag === "NavigationMenu.Viewport") return by;
    const attrs = j.attrs.map((a) => (a.class ? { ...a, class: own(a.class) } : a));
    return { ...j, attrs, children: j.children.filter((c) => !(c.k === "expr" && !c.text.replace(/\/\*[\s\S]*?\*\//g, "").trim())).map((c) => swap(c, by)) };
  };
  // Classes of what nsh does not have: the shared popup's measured size, place and slide
  // (`--positioner-*`, `--popup-*`, `--transform-origin`, the activation's direction, `data-instant`,
  // `motion-slide`, its hover bridge `before:`), the Content's look in base-ui's other mode
  // (`viewport=false`: the shared popup is not there, the Popup's look is the held popup's), the
  // enter and exit motions (the popup layer's own fade), a list's bullets, the Indicator's
  // shown/hidden state (base-ui's Icon) and its arrow's corner (no typed form); `top-full` is `top-[100%]`.
  const gone = (t: string) =>
    /--(positioner|popup)-|--transform-origin|data-activation-direction|data-instant|^motion-slide$|viewport=false|data-\[motion|data-(starting|ending)-style|data-\[side=|^\*\*:|^list-none$|data-\[state=|^max-w-max$|^rounded-tl-sm$/.test(t);
  const tidy = (t: string) => (gone(t) ? "" : t === "top-full" ? "top-[100%]" : t);
  // The Trigger: a button (the held popup's trigger, its open state its `aria-expanded`), its icon
  // turning while open (`group-data-popup-open/x:` is the button's expanded state).
  // A cva without variants called bare (`navigationMenuTriggerStyle()`) is its base.
  const cvaBase = (c: ClassIR): ClassIR => {
    if (c.k === "cn") return { ...c, args: c.args.map(cvaBase) };
    const m = c.k === "dyn" ? c.text.match(/^(\w+)\(\)$/) : null;
    const v = m ? ir.decls.find((d) => d.kind === "variants" && d.name === m[1]) : undefined;
    return v?.kind === "variants" && !Object.keys(v.variants).length ? { k: "lit", v: v.base } : c;
  };
  // `group` beside `group/navigation-menu-trigger` (nothing reads it: one group, named) and `w-max`
  // (a button in nsh's row is its content's width) go.
  const turned = (t: string) => (t === "group" || t === "w-max" ? "" : t.replace(/^group-data-(popup-)?open\//, "group-aria-expanded/"));
  const once = (c: ClassIR): ClassIR => (c.k === "lit" ? { k: "lit", v: [...new Set(c.v.split(/\s+/).filter(Boolean))].join(" ") } : c.k === "cn" ? { ...c, args: c.args.map(once) } : c);
  const trigger = (j: JsxIR): JsxIR => {
    if (j.k !== "el") return j;
    // `{" "}` between its text and its icon: collapsed by CSS's flex layout.
    const k = j.children.filter((c) => !(c.k === "expr" && /^["']\s["']$/.test(c.text.trim()))).map(trigger);
    const attrs = j.attrs.map((a) => (a.class ? { ...a, class: once(mapClass(cvaBase(a.class), turned)) } : a));
    if (j.module === NAV && j.tag === "NavigationMenu.Trigger") return { ...j, tag: "button", tagKind: "host", module: undefined, attrs, children: k };
    return { ...j, attrs, children: k };
  };
  const decls = ir.decls.map((d) => {
    if (d.kind === "component" && /^NavigationMenu(|List|Indicator|Content|Positioner)$/.test(d.name)) d = { ...d, returns: d.returns.map((r) => ({ ...r, jsx: r.jsx && mapJsxClasses(r.jsx, tidy) })) };
    // The Link's `active` (base-ui's, in its spread): a prop of its own that its `data-active:`
    // classes read and nsh-base's link takes as `current`.
    if (d.kind === "component" && d.name === "NavigationMenuLink") {
      const link = (j: JsxIR): JsxIR =>
        j.k === "el" && j.module === NAV && j.tag === "NavigationMenu.Link" ? { ...j, attrs: [...j.attrs, { name: "data-active", form: "data", value: "active" }] } : j;
      return { ...d, props: [{ name: "active", ts: "boolean | undefined", type: { rust: "Option<bool>" }, optional: true, default: "false", role: "value" }, ...d.props], returns: d.returns.map((r) => ({ ...r, jsx: r.jsx && link(r.jsx) })) };
    }
    if (d.kind === "component" && d.name === "NavigationMenuTrigger") return { ...d, returns: d.returns.map((r) => ({ ...r, jsx: r.jsx && trigger(r.jsx) })) };
    if (d.kind === "component" && d.name === "NavigationMenuContent") {
      const cEl = mapJsxClasses(cEl0, tidy);
      const pos = { ...pos0, returns: pos0.returns.map((r) => ({ ...r, jsx: r.jsx && mapJsxClasses(r.jsx, tidy) })) };
      const own = new Set(content.props.map((p) => p.name));
      return { ...content, props: [...content.props, ...pos.props.filter((p) => !own.has(p.name) && p.role === "value" && p.name !== "alignOffset")], returns: pos.returns.map((r) => ({ ...r, jsx: r.jsx && swap(r.jsx, cEl) })) };
    }
    if (d.kind === "component" && d.name === "NavigationMenu") {
      const drop = (j: JsxIR): JsxIR => (j.k !== "el" ? j : { ...j, children: j.children.filter((c) => !(c.k === "el" && c.tag === "NavigationMenuPositioner")).map(drop) });
      const hook: HookUseIR = { hook: "useNavMenuShared", binds: [], args: [], loc: d.loc };
      return { ...d, hooks: [...d.hooks, hook], props: d.props.filter((p) => p.name !== "align"), returns: d.returns.map((r) => ({ ...r, jsx: r.jsx && drop(r.jsx) })) };
    }
    return d;
  });
  return { ...ir, decls };
}

/** agentui's AuthPage. Under `titlebar`: the bar across its top
 * (`data-slot="agent-app-titlebar"`, `fixed ... h-(--agent-app-titlebar)`) is nsh-base's TitleBar,
 * which drags the window, as AgentApp's is, its height the window's title bar (agentui's 2.5rem
 * fallback, AgentApp's `h-10`); the root's `*:*:pt-[calc(var(--agent-app-titlebar)+--spacing(2))]`
 * (its halves 8px under the bar) the halves' own `group-data-titlebar/auth:pt-12` (its group's
 * `data-titlebar`), the variable's `style` gone; `min-h-svh` the window's height it fills
 * (`min-h-[100%]`). */
function authPage(ir: FileIR): FileIR | undefined {
  const page = ir.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "AuthPage");
  const root = page?.returns[0]?.jsx;
  if (!page || root?.k !== "el") return undefined;
  const moved: string[] = [];
  const rootCls = (c: ClassIR): ClassIR | undefined => {
    if (c.k === "cn") return { ...c, args: c.args.map(rootCls).filter((x): x is ClassIR => !!x) };
    if (c.k === "cond" && c.then.k === "lit" && /\*:\*:/.test(c.then.v)) {
      for (const t of c.then.v.split(/\s+/)) {
        const m = t.match(/^(?:data-wide:)?\*:\*:pt-\[calc\(var\(--agent-app-titlebar\)\+--spacing\((\d+)\)\)\]$/);
        if (m) moved.push(`group-data-${c.test}/auth:pt-[calc(var(--agent-app-titlebar)+${Number(m[1]) * 4})]`);
      }
      return undefined;
    }
    return c;
  };
  const tidy = (t: string) => (t === "min-h-svh" ? "min-h-[100%]" : t === "fixed" ? "absolute" : t === "h-(--agent-app-titlebar)" ? "h-[calc(var(--agent-app-titlebar))]" : t);
  const add = (a: AttrIR, extra: string[]): AttrIR => (a.class && extra.length ? { ...a, class: { k: "cn", fn: "cn", args: [a.class, { k: "lit", v: [...new Set(extra)].join(" ") }] } } : a);
  // Shown only where it is wide (`hidden group-data-wide/auth:flex`): made while it is (a `flex`
  // under a variant is no direction of its own; the classes' order is CSS's, not nsh's).
  const wideOnly = (c: ClassIR | undefined) => !!c && c.k === "lit" && /(^|\s)hidden(\s|$)/.test(c.v) && /(^|\s)group-data-wide\/auth:flex(\s|$)/.test(c.v);
  const unwide = (c: ClassIR): ClassIR => mapClass(c, (t) => (t === "hidden" ? "" : t === "group-data-wide/auth:flex" ? "flex" : t));
  // The aside: shown with `asideOnNarrow` or where it is wide; its narrow `pb-0` only narrow.
  const asideCls = (c: ClassIR): ClassIR => {
    if (c.k === "cn") return { ...c, args: c.args.map(asideCls) };
    if (c.k === "lit") return mapClass(c, (t) => (t === "group-data-wide/auth:flex" ? "" : t));
    if (c.k === "cond" && c.test === "asideOnNarrow") return { k: "cond", test: "asideOnNarrow && !wide", then: mapClass(c.then, (t) => (t === "flex" ? "" : t)) };
    return c;
  };
  const walk = (j: JsxIR, depth: number): JsxIR => {
    if (j.k === "expr") {
      if (j.form === "and" && j.then?.k === "el" && j.then.tag === "aside") return { ...j, text: `${j.text} && (asideOnNarrow || wide)`, then: walk({ ...j.then, attrs: j.then.attrs.map((a) => (a.class ? { ...a, class: asideCls(a.class) } : a)) }, depth) };
      return { ...j, then: j.then && walk(j.then, depth), else: j.else && walk(j.else, depth), body: j.body && walk(j.body, depth) };
    }
    if (j.k !== "el") return j;
    const cls0 = j.attrs.find((a) => a.form === "class")?.class;
    if (wideOnly(cls0)) return { k: "expr", form: "and", text: "wide", then: walk({ ...j, attrs: j.attrs.map((a) => (a.class ? { ...a, class: unwide(a.class) } : a)) }, depth), loc: j.loc } as JsxIR;
    let attrs = j.attrs.map((a) => (a.class ? { ...a, class: mapClass(a.class, tidy) } : a));
    if (depth === 0) attrs = [...attrs.filter((a) => a.form !== "style").map((a) => (a.class ? { ...a, class: rootCls(a.class)! } : a)), { name: "style", form: "style", value: '{ "--agent-app-titlebar": titlebarHeight }' }];
    if (depth === 2) attrs = attrs.map((a) => add(a, moved));
    const bar = j.attrs.some((a) => a.name === "data-slot" && a.value === "agent-app-titlebar");
    let children = j.children.map((c) => walk(c, depth + 1));
    if (j.tag === "aside") {
      children = [...children, { k: "expr", form: "reactive", text: "asideChildren", loc: j.loc }];
    }
    return bar ? { ...j, tag: "nsh-title-bar", attrs: attrs.filter((a) => a.name !== "aria-hidden"), children } : { ...j, attrs, children };
  };
  // The root's classes first (what moves to its halves), then its tree.
  rootCls(root.attrs.find((a) => a.form === "class")?.class ?? { k: "lit", v: "" });
  const jsx = walk(root, 0);
  const extraProps = [
    { name: "titlebarHeight", ts: "number", type: { rust: "f64" }, optional: true, default: "40", role: "value" as const },
    { name: "asideChildren", ts: "React.ReactNode", type: { rust: "Option<Slot>" }, optional: true, role: "slot" as const },
  ];
  const existing = new Set(page.props.map((p) => p.name));
  return { ...ir, decls: ir.decls.map((d) => (d === page ? { ...page, props: [...page.props, ...extraProps.filter((p) => !existing.has(p.name))], returns: [{ ...page.returns[0], jsx }] } : d)) };
}

/** Keeps `SidebarRail` pressable over `SidebarInset` without lowering `SidebarInset`'s z-index
 * (which reverses Tab order): `SidebarProvider` provides a `RailHost` and renders its overlay
 * press target after its children (focusable=false, accessible=false), and `SidebarRail` measures
 * its own bounds into the host via `SidebarRailBridge`. */
function sidebarRailRewrite(ir: FileIR): FileIR | undefined {
  const addChild = (j: JsxIR, match: (e: JsxIR & { k: "el" }) => boolean, extra: JsxIR): JsxIR => {
    if (j.k === "expr") return { ...j, then: j.then && addChild(j.then, match, extra), else: j.else && addChild(j.else, match, extra), body: j.body && addChild(j.body, match, extra) };
    if (j.k !== "el") return j;
    const children = j.children.map((c) => addChild(c, match, extra));
    return match(j) ? { ...j, children: [...children, extra] } : { ...j, children };
  };
  const decls = ir.decls.map((d) => {
    if (d.kind === "component" && d.name === "SidebarProvider") {
      const host: JsxIR = { k: "el", tag: "SidebarRailHost", tagKind: "component", attrs: [], children: [], loc: d.loc };
      const hook: HookUseIR = { hook: "useSidebarRailHost", binds: [], args: [], loc: d.loc };
      return {
        ...d,
        hooks: [...d.hooks, hook],
        returns: d.returns.map((r) => ({
          ...r,
          jsx: r.jsx && addChild(r.jsx, (e) => e.attrs.some((a) => a.name === "data-slot" && a.value === "sidebar-wrapper"), host),
        })),
      };
    }
    if (d.kind === "component" && d.name === "SidebarRail") {
      // Turn the rail's <button> into a non-interactive layout probe; its real button lives in
      // SidebarProvider's RailHost (after SidebarInset) so it stays pressable without lowering
      // SidebarInset's z-index.
      const bridge: JsxIR = { k: "el", tag: "SidebarRailBridge", tagKind: "component", attrs: [], children: [], loc: d.loc };
      const toProbe = (j: JsxIR): JsxIR => {
        if (j.k === "expr") return { ...j, then: j.then && toProbe(j.then), else: j.else && toProbe(j.else), body: j.body && toProbe(j.body) };
        if (j.k !== "el") return j;
        if (j.tagKind === "host" && j.tag === "button") {
          const attrs = j.attrs
            .filter((a) => !["onClick", "title", "aria-label", "tabIndex"].includes(a.name))
            .map((a) => (a.form === "class" && a.class ? { ...a, class: mapClass(a.class, (t) => (/^hover:/.test(t) ? "" : t)) } : a));
          attrs.push({ name: "aria-hidden", form: "aria", value: "true" });
          return { ...j, tag: "div", attrs, children: [bridge] };
        }
        return { ...j, children: j.children.map(toProbe) };
      };
      const extraProps = [
        { name: "testID", ts: "string | undefined", type: { rust: "Option<SharedString>" }, optional: true, role: "value" as const },
        { name: "disabled", ts: "boolean | undefined", type: { rust: "Option<bool>" }, optional: true, default: "false", role: "value" as const },
      ];
      const existing = new Set(d.props.map((p) => p.name));
      return {
        ...d,
        props: [...d.props, ...extraProps.filter((p) => !existing.has(p.name))],
        returns: d.returns.map((r) => ({ ...r, jsx: r.jsx && toProbe(r.jsx) })),
      };
    }
    return d;
  });
  return { ...ir, decls };
}

/** Hooks synthesized by area-shell rewrites. */
export function shellHook(h: HookUseIR): import("./stmt.ts").LibHook | undefined {
  if (h.hook === "useSidebarRailHost") {
    return { prelude: ["let rail_host = crate::shell::sidebar_rail::provide();"], names: {}, attach: [] };
  }
  if (h.hook === "useNavMenuShared") {
    return { prelude: ["let _nav_menu = crate::shell::navigation_menu::provide();"], names: {}, attach: [] };
  }
  return undefined;
}

/** Elements synthesized by area-shell rewrites. */
export function shellElement(file: string, j: JsxIR & { k: "el" }): string | undefined {
  if (!file.endsWith("/sidebar.tsx")) return undefined;
  if (j.tag === "SidebarRailHost") return "crate::shell::sidebar_rail::host_view(rail_host)";
  if (j.tag === "SidebarRailBridge") {
    return "crate::shell::sidebar_rail::bridge(props.test_id, props.label, props.disabled, move || grp_group.is_some_and(|g| g.collapsible_offcanvas.get()), move || (sidebar.toggle_sidebar.get())())";
  }
  return undefined;
}

/** ConnectionTarget's check of whether its address is cut short on its line (`setCut(element.scrollWidth
 * > element.clientWidth)` in a layout effect with a ResizeObserver, while not `whole`): the code's
 * width from its `on_layout` into a signal, and an effect setting `cut` from the address's width on one
 * line in the code's font (`font-mono text-xs`, crate::shell::text_cut) against it, as the effect's
 * deps (`whole`, the address) and the observer's sizes change. */
export function shellEffect(file: string, component: string, h: HookUseIR, tx: Tx): { prelude: string[]; attach: Attach[] } | undefined {
  if (file !== "src/components/connection.tsx" || component !== "ConnectionTarget" || h.hook !== "useLayoutEffect") return undefined;
  const src = (h.args?.[0] ?? "").replace(/\s+/g, " ");
  if (!/setCut\(element\.scrollWidth > element\.clientWidth\)/.test(src) || !/const element = code\.current/.test(src) || !/if \(!element \|\| whole\) return/.test(src)) return undefined;
  const cut = tx.lookup("setCut");
  const whole = tx.lookup("whole");
  if (cut?.kind !== "setter" || whole?.kind !== "signal") return undefined;
  const address = tx.exprText("address", "SharedString").code;
  tx.scope.uses?.add("crate::theme::number");
  return {
    prelude: ["let code_width = signal(0.0f32);", `effect(move || { let width = code_width.get(); let address = ${address}; if !${whole.read} { ${cut.target}.set(crate::shell::text_cut::mono_cut(&address, number::text_xs(), width)); } });`],
    attach: [{ ref: "code", method: "on_layout", code: "move |b: &Bounds<Points>| code_width.set(b.size.width.0)" }],
  };
}

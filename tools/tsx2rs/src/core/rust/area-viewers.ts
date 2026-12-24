// Viewers and media: lowering only this area's files need, called
// through the Target. Library functions agentui's viewers
// call, mapped to the crate's hand-written runtime (crates/agentui/src/viewers).
import { ts } from "../ts.ts";
import type { ClassIR, ComponentIR, FileIR, HookUseIR, JsxIR } from "../ir.ts";
import type { Attach } from "./dom.ts";
import type { AreaCx } from "./emit.ts";
import { Todo } from "./expr.ts";
import type { Tx } from "./stmt.ts";

type Val = { code: string; type: string };

/** A library function a viewer calls (`encode` of `uqr`): its Rust call, or undefined. */
export function viewersLibCall(module: string, fn: string, args: readonly ts.Expression[], tx: Tx): Val | undefined {
  // uqr's `encode(text, { ecc, border: 0, boostEcc: false })`: the QR matrix, no border, the
  // error correction asked for (crate::viewers::qr, a port of uqr's encoder).
  if (module === "uqr" && fn === "encode" && args.length === 2 && ts.isObjectLiteralExpression(args[1])) {
    const opts = new Map<string, ts.Expression>();
    for (const p of args[1].properties) {
      if (!ts.isPropertyAssignment(p) || !ts.isIdentifier(p.name)) return undefined;
      opts.set(p.name.text, p.initializer);
    }
    const border = opts.get("border");
    const boost = opts.get("boostEcc");
    if (!border || border.getText() !== "0" || !boost || boost.getText() !== "false") return undefined;
    const text = tx.exprAs(args[0], "SharedString");
    const ecc = opts.get("ecc");
    if (!ecc) return undefined;
    const level = tx.expr(ecc);
    return { code: `crate::viewers::qr::encode(&${text.code}, ${level.type === "SharedString" ? `crate::viewers::qr::Ecc::from_letter(&${level.code})` : `crate::viewers::qr::Ecc::from_letter(${level.code}.js_name())`})`, type: "QrEncoded" };
  }
  // lib/zoom's `nextZoom(zoom, direction, { min, max })`: crate::viewers::zoom's.
  if (module === "@/lib/zoom" && fn === "nextZoom" && args.length >= 2) {
    const bare = (c: string) => c.replace(/^\((\w[\w.()]* as f64)\)$/, "$1");
    const zoom = bare(tx.exprAs(args[0], "f64").code);
    const dir = bare(tx.exprAs(args[1], "f64").code);
    let min = "0.1";
    let max = "8.0";
    const opts = args[2];
    if (opts) {
      if (!ts.isObjectLiteralExpression(opts)) return undefined;
      for (const p of opts.properties) {
        const name = ts.isShorthandPropertyAssignment(p) || ts.isPropertyAssignment(p) ? p.name.getText() : undefined;
        const v = ts.isShorthandPropertyAssignment(p) ? bare(tx.exprAs(p.name, "f64").code) : ts.isPropertyAssignment(p) ? bare(tx.exprAs(p.initializer, "f64").code) : undefined;
        if (name === "min" && v) min = v;
        else if (name === "max" && v) max = v;
        else return undefined;
      }
    }
    return { code: `crate::viewers::zoom::next_zoom(${zoom}, ${dir}, ${min}, ${max})`, type: "f64" };
  }
  return undefined;
}

/** A value a viewer imports from a library: lib/zoom's steps. */
export function viewersLibName(module: string, name: string): Val | undefined {
  if (module === "@/lib/zoom" && name === "zoomSteps") return { code: "crate::viewers::zoom::ZOOM_STEPS.to_vec()", type: "Vec<f64>" };
  return undefined;
}

/** The fields of a value a viewer's library call returns, by its type. */
export function viewersLibFields(type: string): Record<string, string> | undefined {
  if (type === "QrEncoded") return { data: "Vec<Vec<bool>>" };
  return undefined;
}

/** A part of viewer.tsx written for nsh by hand (crates/agentui/src/viewers): agentui builds it
 * from DOM reads. */
export function viewersElement(file: string, j: JsxIR & { k: "el" }, cx: AreaCx): string | undefined {
  if (file !== "src/components/viewer.tsx") return undefined;
  const attr = (n: string) => j.attrs.find((a) => a.name === n)?.value?.trim();
  // `<ViewerEditBar slot={setSlot} edits={edits} labels={labels} />`: the floating bar of edits, its
  // drag and keys the responder's and the keyboard's, its boxes from layout (viewers::edit_bar).
  if (j.tag === "ViewerEditBar") {
    const slot = cx.read(attr("slot") ?? "");
    const edits = cx.slot(attr("edits") ?? "");
    const labels = cx.read(attr("labels") ?? "");
    if (!slot || !edits || !labels) throw new Todo("an edit bar of other than the frame's target, edits and labels", j.tag);
    return `crate::viewers::edit_bar::edit_bar(${slot}, move || ${edits.given}, ${edits.place}, move || ${labels}.edits, move || ${labels}.move_edits)`;
  }
  return undefined;
}

/** viewer.tsx's ViewerFrame takes `download?: string | (() => void)`: a URL to save, or the app's
 * own. Rust has no such union of a value and a function, so the frame's IR is rewritten to its two
 * forms: `download?: string` (the URL, a link) and `onDownload` (the app's own: an event, and its
 * `has_download` flag), its download tool shown for either. The TSX
 * face gives a function as `onDownload`. Memoized per IR. */
const rewritten = new WeakMap<FileIR, FileIR>();
export function viewersRewrite(ir: FileIR): FileIR | undefined {
  if (ir.file !== "src/components/viewer.tsx") return undefined;
  const had = rewritten.get(ir);
  if (had) return had;
  const out: FileIR = structuredClone(ir);
  const frame = out.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "ViewerFrame");
  const download = frame?.props.find((p) => p.name === "download");
  if (!frame || !download || !/^string \| \(\(\) => void\)/.test(download.ts)) return undefined;
  Object.assign(download, { ts: "string | undefined", type: { rust: "Option<SharedString>" } });
  frame.props.push({ name: "onDownload", ts: "(() => void) | undefined", type: { rust: "Option<Callback<(), ()>>" }, optional: true, role: "callback" });
  const walk = (j: JsxIR | null | undefined): void => {
    if (!j) return;
    if (j.k === "expr") {
      if (j.form === "and" && j.text.trim() === "download !== undefined" && j.then?.k === "el" && j.then.tag === "ViewerDownload") j.text = "download !== undefined || onDownload";
      walk(j.then);
      walk(j.else);
      walk(j.body);
      return;
    }
    if (j.k !== "el") return;
    if (j.tag === "ViewerDownload" && j.attrs.some((a) => a.form === "spread")) {
      j.attrs = j.attrs.filter((a) => a.form !== "spread").concat([
        { name: "href", form: "reactive", value: "download" },
        { name: "fileName", form: "reactive", value: "name" },
        { name: "onClick", form: "handler", value: "onDownload" },
      ]);
    }
    j.children.forEach(walk);
  };
  for (const r of frame.returns) walk(r.jsx);
  for (const l of frame.locals) if (l.jsx) walk(l.jsx);
  pathRewrite(out, frame);
  automationIds(out, frame);
  findKeys(out);
  zoomFit(out);
  rewritten.set(ir, out);
  return out;
}

/** ViewerPath's segments call their own `onSelect`; a Rust struct holds no function the app can
 * give from Rust. A segment is data (`label`, `selectable`) and choosing one an event of the path,
 * `SelectSegment(index)`, the frame's too (`onSelectSegment`); the TSX face calls the segment's
 * `onSelect`. Its name is a string (the frame gives its name), its extension kept by a test of the
 * regex as agentui's (crate::js's Pattern). Its measuring effect is the viewer pack's (viewersEffect), the list taking
 * a ref for it. */
function pathRewrite(out: FileIR, frame: ComponentIR) {
  const members = ["label: SharedString", "selectable: bool"];
  const visitTypes = (o: unknown): void => {
    if (!o || typeof o !== "object") return;
    for (const v of Object.values(o as object)) {
      if (v && typeof v === "object" && Array.isArray((v as { members?: unknown }).members) && (v as { name?: string }).name === "ViewerPathSegment") (v as { members: string[] }).members = members;
      visitTypes(v);
    }
  };
  visitTypes(out.decls);
  const path = out.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "ViewerPath");
  if (!path) return;
  const name = path.props.find((p) => p.name === "name");
  if (name) Object.assign(name, { ts: "string", type: { rust: "SharedString" }, role: "value" });
  const select = { name: "onSelectSegment", ts: "((index: number) => void) | undefined", type: { rust: "Option<Callback<(f64,), ()>>" }, optional: true, role: "callback" as const };
  path.props.push({ ...select });
  frame.props.push({ ...select });
  path.hooks.push({ hook: "useRef", from: "react", binds: ["list"], deps: null, scheme: "ref", sound: true, args: ["null"], types: { list: { ts: "HTMLOListElement | null", rust: "Option<()>", unresolved: "DOM type HTMLOListElement" } }, loc: path.hooks[0].loc });
  let extension: string | undefined;
  const walk = (j: JsxIR | null | undefined, shownList = false): void => {
    if (!j) return;
    if (j.k === "expr") {
      // `typeof name === "string" && /re/.test(name)`: its regex a module const (a static Pattern).
      const re = j.form === "cond" ? j.text.match(/^typeof name === "string" && (\/.*\/)\.test\(name\)$/) : null;
      if (re) {
        extension = re[1];
        j.text = "viewerPathExtension.test(name)";
      }
      if (j.form === "cond" && j.text.trim() === "segment.onSelect") j.text = "segment.selectable";
      const shown = j.form === "map" && j.text.trim() === "shown";
      walk(j.then, shownList);
      walk(j.else, shownList);
      walk(j.body, shown || shownList);
      return;
    }
    if (j.k !== "el") return;
    if (j.tag === "BreadcrumbList" && !j.attrs.some((a) => a.name === "ref")) {
      j.attrs.push({ name: "ref", form: "ref", value: "list" });
      // Unshrunk while it may fold: its width is what its names take. Folded too: nsh sizes a
      // shrinking list in a path sized by its content to nothing (its name is clipped, not cut).
      const cls = j.attrs.find((a) => a.form === "class");
      if (cls?.class) cls.class = { k: "cn", fn: "cn", args: [cls.class, { k: "cond", test: "foldable", then: { k: "lit", v: "shrink-0" } }] };
    }
    // The page's name is the file's (`notes.txt`): a browser joins its inline parts (`notes`,
    // `.txt`) with nothing between, nsh's reader with a space.
    if (j.tag === "BreadcrumbPage" && !j.attrs.some((a) => a.name === "aria-label")) j.attrs.push({ name: "aria-label", form: "reactive", value: "name" });
    if (j.tag === "ViewerPath" && !j.attrs.some((a) => a.name === "onSelectSegment")) j.attrs.push({ name: "onSelectSegment", form: "handler", value: "onSelectSegment" });
    // `max-w-1/3` of a list sized by its content: nsh resolves the share against no width (to
    // nothing); the folder is whole (shrink-0) as agentui's is up to a third.
    if (j.tag === "BreadcrumbItem") {
      const c = j.attrs.find((a) => a.form === "class");
      if (c?.class && JSON.stringify(c.class).includes("max-w-1/3")) c.class = JSON.parse(JSON.stringify(c.class).replace("max-w-1/3 shrink-0", "shrink-0"));
    }
    for (const a of j.attrs) {
      if (a.value?.trim() === "!segment.onSelect") a.value = "!segment.selectable";
      if (a.name === "onClick" && a.value?.trim() === "segment.onSelect") a.value = shownList ? "() => onSelectSegment(index + above.length)" : "() => onSelectSegment(index)";
      if (a.jsx) walk(a.jsx, shownList);
    }
    j.children.forEach((c) => walk(c, shownList));
  };
  for (const r of path.returns) walk(r.jsx);
  for (const r of frame.returns) walk(r.jsx);
  wrapRewrite(out, frame, path);
  if (extension) out.decls.push({ kind: "const", name: "viewerPathExtension", exported: false, loc: path.loc, form: "value", ts: "RegExp", type: { rust: "Pattern" }, text: extension, init: extension });
}

/** agentui's `has-data-wrapped:` row (a toolbar whose path has `data-wrapped`: the name on a row
 * of its own): the toolbars (ViewerToolbar, the frame's, inlined) take a hook giving their element
 * and whether a path in them is wrapped (crate::viewers::path::ToolbarWrap), their classes under it
 * conditions on it; the path's `data-wrapped:` class a condition on its state, its own name a ref
 * whose width its measuring reads. */
function wrapRewrite(out: FileIR, frame: ComponentIR, path: ComponentIR) {
  const toolbar = out.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "ViewerToolbar");
  if (!toolbar) return;
  let row: ClassIR | undefined;
  const under = (cls: ClassIR, when: string): ClassIR => {
    if (cls.k === "lit" && /(^|\s)(has-)?data-wrapped:/.test(cls.v)) {
      const toks = cls.v.split(/\s+/).filter(Boolean);
      const plain = toks.filter((t) => !/^(has-)?data-wrapped:/.test(t));
      const wrapped = toks.filter((t) => /^(has-)?data-wrapped:/.test(t)).map((t) => t.replace(/^(has-)?data-wrapped:/, ""));
      const cond: ClassIR = { k: "cond", test: when, then: { k: "lit", v: wrapped.join(" ") } };
      return plain.length ? { k: "cn", fn: "cn", args: [{ k: "lit", v: plain.join(" ") }, cond] } : cond;
    }
    if (cls.k === "cn") return { ...cls, args: cls.args.map((a) => under(a, when)) };
    return cls;
  };
  const reclass = (j: JsxIR & { k: "el" }, when: string) => {
    const c = j.attrs.find((a) => a.form === "class");
    if (!c?.class || !JSON.stringify(c.class).includes("data-wrapped:")) return;
    c.class = under(c.class, when);
    delete c.str;
  };
  const hook = (c: ComponentIR) =>
    c.hooks.unshift({ hook: "useViewerToolbarWrap", from: "@/viewers/toolbar-wrap", binds: ["viewerBar", "pathWrapped"], deps: null, scheme: "lib", sound: true, args: [], pattern: "{ ref: viewerBar, wrapped: pathWrapped }", loc: { ...c.loc } });
  const visit = (j: JsxIR | null | undefined, f: (e: JsxIR & { k: "el" }) => void): void => {
    if (!j) return;
    if (j.k === "expr") {
      visit(j.then, f);
      visit(j.else, f);
      visit(j.body, f);
      return;
    }
    if (j.k !== "el") return;
    f(j);
    for (const a of j.attrs) if (a.jsx) visit(a.jsx, f);
    j.children.forEach((c) => visit(c, f));
  };
  // ViewerToolbar stays a plain wrapper the frame inlines (no hook of its own): its wrapped row
  // is the frame's, given at the frame's toolbar as a class and a ref.
  for (const r of toolbar.returns)
    visit(r.jsx, (j) => {
      const c = j.attrs.find((a) => a.form === "class");
      if (!c?.class || !j.attrs.some((a) => a.name === "data-slot" && a.value === "viewer-toolbar")) return;
      const split = under(c.class, "pathWrapped");
      if (split.k !== "cn") return;
      row = split.args.find((a) => a.k === "cond");
      c.class = { ...split, args: split.args.filter((a) => a.k !== "cond") };
    });
  if (!row) return;
  for (const r of frame.returns)
    visit(r.jsx, (j) => {
      if (j.tag === "ViewerToolGroup" && j.attrs.some((a) => a.name === "data-viewer-edits")) {
        if (!j.attrs.some((a) => a.form === "ref")) j.attrs.push({ name: "ref", form: "ref", value: "viewerEditsGroup" });
        return;
      }
      if (j.tag !== "ViewerToolbar") return;
      if (j.attrs.some((a) => a.name === "data-titlebar")) {
        if (!j.attrs.some((a) => a.form === "ref")) j.attrs.push({ name: "ref", form: "ref", value: "viewerTitlebar" });
        return;
      }
      if (!j.attrs.some((a) => a.form === "ref")) j.attrs.push({ name: "ref", form: "ref", value: "viewerBar" });
      if (!j.attrs.some((a) => a.form === "class")) j.attrs.push({ name: "className", form: "class", value: "pathWrapped && \"h-auto flex-wrap py-2\"", class: row });
    });
  hook(frame);
  for (const r of frame.returns) visit(r.jsx, (j) => reclass(j, "pathWrapped"));
  for (const l of frame.locals) if (l.jsx) visit(l.jsx, (j) => reclass(j, "pathWrapped"));
  path.hooks.push({ hook: "useRef", from: "react", binds: ["own"], deps: null, scheme: "ref", sound: true, args: ["null"], types: { own: { ts: "HTMLSpanElement | null", rust: "Option<()>", unresolved: "DOM type HTMLSpanElement" } }, loc: path.hooks[0].loc });
  for (const r of path.returns)
    visit(r.jsx, (j) => {
      reclass(j, "wrapped");
      if (j.attrs.some((a) => a.name === "data-viewer-path-own") && !j.attrs.some((a) => a.form === "ref")) j.attrs.push({ name: "ref", form: "ref", value: "own" });
    });
}

/** ViewerPath's measuring effect (`closest`, `querySelector`, `scrollWidth` in a ResizeObserver):
 * agentui folds the folders above the nearest into a menu once its names would be cut. nsh reports
 * layout: the path's list lays out unshrunk while it may fold, and its width against the path's
 * (crate::viewers::path::Fold) folds it; a path wider again than it needed unfolds it, as
 * agentui's; another path starts unfolded. Its name wraps to a row of its own as agentui's
 * (wrapRewrite;, "The path's own row"). */
/** ViewerPath's `foldable` read as the closure `Fold::wrapping` takes: a local closure's call
 * (`foldable()`) as the closure itself (clippy::redundant_closure), another read in a closure. */
export function foldableArg(read: string): string {
  return /^\w+\(\)$/.test(read) ? read.slice(0, -2) : `move || ${read}`;
}

export function viewersEffect(file: string, component: string, h: HookUseIR, tx: Tx): { prelude: string[]; attach: Attach[] } | undefined {
  if (file !== "src/components/viewer.tsx" || component !== "ViewerPath" || h.hook !== "useLayoutEffect") return undefined;
  const folded = tx.lookup("folded");
  const needed = tx.lookup("needed");
  const foldable = tx.lookup("foldable");
  const path = tx.lookup("path");
  if (folded?.kind !== "signal" || needed?.kind !== "stored" || !foldable || !path) return undefined;
  const f = folded.target!;
  const n = needed.read.replace(/\.get\(\)$/, "");
  const fo = foldable.read;
  const foFn = foldableArg(fo);
  const p = path.read.replace(/\.get\(\)$/, "");
  const wrapped = tx.lookup("wrapped");
  const oneLine = tx.lookup("oneLine");
  const name = tx.lookup("name");
  const wraps = wrapped?.kind === "signal" && oneLine?.kind === "stored" && name;
  return {
    prelude: [
      wraps
        ? `let fold = crate::viewers::path::Fold::new().wrapping(${wrapped.target!}, ${oneLine.read.replace(/\.get\(\)$/, "")}, ${f}, ${foFn}, move || ${name.read});`
        : "let fold = crate::viewers::path::Fold::new();",
      `effect(move || { ${p}.with(|_| ()); untracked(|| ${f}.set(false)); });`,
    ],
    attach: [
      { ref: "nav", method: "on_layout", code: `move |b: &Bounds<Points>| fold.path(b.size.width.0, ${f}, ${n}, ${fo})` },
      { ref: "list", method: "on_layout", code: `move |b: &Bounds<Points>| fold.list(b.size.width.0, ${f}, ${n}, ${fo})` },
      ...(wraps ? [{ ref: "own", method: "on_layout", code: "move |b: &Bounds<Points>| fold.own(b.size.width.0)" }] : []),
    ],
  };
}

/** Test ids of the frame's parts (port-only automation ids, as api.json `partIds`): the TSX
 * library's tests name them (`id:viewer-content`, `id:viewer-tools-group`); agentui's own are its
 * `data-slot`s, which nsh does not see. */
function automationIds(out: FileIR, frame: ComponentIR) {
  const id = (j: JsxIR & { k: "el" }, v: string) => {
    if (!j.attrs.some((a) => a.name === "testID")) j.attrs.push({ name: "testID", form: "literal", value: v, str: true });
  };
  const groupId = (j: JsxIR & { k: "el" }): string | undefined => {
    const t = JSON.stringify(j.children);
    if (j.attrs.some((a) => a.name === "data-viewer-edits")) return "viewer-edits-group";
    if (t.includes('"tag":"ViewerPath"')) return "viewer-path-group";
    if (t.includes('"tag":"ViewerAddToChat"') && t.includes('"tag":"ZoomInToolbar"')) return "viewer-dock-tools";
    // Add to chat, download and more: the TSX library's "actions" island; the app's own
    // `actions` an island before it.
    if (t.includes('"tag":"ViewerAddToChat"')) return "viewer-actions-group";
    if (t.includes('"tag":"ZoomInToolbar"')) return "viewer-zoom-group";
    if (j.attrs.some((a) => a.value === "viewer-lead")) return "viewer-lead-group";
    const only = j.children.length === 1 && j.children[0].k === "expr" ? j.children[0].text.trim() : undefined;
    if (only === "actions") return "viewer-app-actions-group";
    if (only === "tools" || only === "end") return `viewer-${only}-group`;
    return undefined;
  };
  const walk = (j: JsxIR | null | undefined): void => {
    if (!j) return;
    if (j.k === "expr") return [j.then, j.else, j.body].forEach(walk);
    if (j.k !== "el") return;
    if (j.tag === "ViewerToolGroup") {
      const g = groupId(j);
      if (g) id(j, g);
    }
    if (j.tag === "ViewerContent") id(j, "viewer-content");
    // The docked row under the content (agentui's `data-slot="viewer-dock"`).
    if (j.attrs.some((a) => a.name === "data-slot" && a.value === "viewer-dock")) id(j, "viewer-dock");
    if (j.tag === "ViewerToolbar") id(j, "viewer-toolbar");
    if (j.attrs.some((a) => a.name === "data-slot" && a.value === "viewer-name")) id(j, "viewer-name");
    if (j.tag === "ViewerFacts") id(j, "viewer-facts");
    if (j.tag === "ViewerStatusBar") id(j, "viewer-status-bar");
    for (const a of j.attrs) if (a.jsx) walk(a.jsx);
    j.children.forEach(walk);
  };
  for (const r of frame.returns) walk(r.jsx);
  for (const l of frame.locals) if (l.jsx) walk(l.jsx);
  const siblings = out.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "ViewerSiblings");
  const pos = (j: JsxIR | null | undefined): void => {
    if (!j) return;
    if (j.k === "expr") return [j.then, j.else].forEach(pos);
    if (j.k !== "el") return;
    if (j.attrs.some((a) => a.name === "data-slot" && a.value === "viewer-position")) id(j, "viewer-position");
    j.children.forEach(pos);
  };
  for (const r of siblings?.returns ?? []) pos(r.jsx);
}

/** ViewerFind's keys (Enter and Shift+Enter step, Escape closes) are its field's `onKeyDown`, which
 * agentui's InputGroupInput forwards to the DOM input. nsh's field is a component of group A that
 * takes no key handler; a key down bubbles from the focused field to the find's own view, so the
 * handler is that view's (`on_key_down`). The caller's `onKeyDown` (the input's rest props) is not
 * taken. */
function findKeys(out: FileIR) {
  const find = out.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "ViewerFind");
  const root = find?.returns[0]?.jsx;
  if (!find || root?.k !== "el") return;
  let handler: string | undefined;
  const walk = (j: JsxIR | null | undefined): void => {
    if (!j || j.k !== "el") return;
    if (j.tag === "InputGroupInput") {
      const a = j.attrs.find((x) => x.name === "onKeyDown" && x.form === "handler");
      if (a?.value) {
        handler = a.value.replace(/^\s*onKeyDown\?\.\(\s*\w+\s*\);?\s*$/m, "").replace(/\{\s*onKeyDown\?\.\(\s*(\w+)\s*\);?/, "{");
        j.attrs = j.attrs.filter((x) => x !== a);
      }
    }
    j.children.forEach(walk);
  };
  walk(root);
  if (handler) root.attrs.push({ name: "onKeyDown", form: "handler", value: handler });
}

/** ViewerZoom's Fit is a radio item of its own group whose `onClick` is the app's `onFit`: the crate's
 * DropdownMenuRadioItem has no press event (choosing it is its group's `onValueChange`), so the
 * handler is its group's. Choosing Fit again while it fits does nothing (agentui calls `onFit`
 * again, which changes nothing). */
function zoomFit(out: FileIR) {
  const zoom = out.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "ViewerZoom");
  if (!zoom) return;
  const walk = (j: JsxIR | null | undefined): void => {
    if (!j) return;
    if (j.k === "expr") return [j.then, j.else, j.body].forEach(walk);
    if (j.k !== "el") return;
    if (j.tag === "DropdownMenuRadioGroup" && !j.attrs.some((a) => a.name === "onValueChange")) {
      const items = j.children.filter((c): c is JsxIR & { k: "el" } => c.k === "el" && c.tag === "DropdownMenuRadioItem");
      const click = items.length === 1 ? items[0].attrs.find((a) => a.name === "onClick" && a.form === "handler") : undefined;
      if (click?.value && /^\w+$/.test(click.value.trim())) {
        items[0].attrs = items[0].attrs.filter((a) => a !== click);
        j.attrs.push({ name: "onValueChange", form: "handler", value: `() => ${click.value.trim()}()` });
      }
    }
    for (const a of j.attrs) if (a.jsx) walk(a.jsx);
    j.children.forEach(walk);
  };
  for (const r of zoom.returns) walk(r.jsx);
  for (const l of zoom.locals) if (l.jsx) walk(l.jsx);
}

/** agentui's library hooks the crate's runtime gives: `useHighlightedCode` (ANSI
 * terminal output, crate::viewers::ansi; code, the conversation crate::conversation::highlight) and
 * `useFollowEnd` (crate::viewers::follow, on nsh's virtualized list). */
export function viewersHook(h: HookUseIR, tx: Tx): import("./stmt.ts").LibHook | undefined {
  const args = h.args ?? [];
  const id = (n: string) => n.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
  if (h.from === "@/hooks/use-highlighted-code" && h.hook === "useHighlightedCode" && h.binds.length === 1 && !h.pattern && args.length === 2) {
    const b = h.binds[0];
    const code = tx.exprAs(parseExpr(args[0]), "SharedString").code;
    if (args[1].trim() === '"ansi"') {
      return {
        prelude: [`let ${id(b)} = crate::viewers::ansi::use_ansi_lines(move || ${code});`],
        names: { [b]: { read: `${id(b)}.get()`, type: "Vec<crate::viewers::ansi::AnsiLine>", kind: "value" } },
      };
    }
    const lang = tx.exprAs(parseExpr(args[1]), "SharedString").code;
    return {
      prelude: [`let ${id(b)} = crate::conversation::highlight::use_highlighted_code(move || ${code}, move || ${lang});`],
      names: { [b]: { read: `${id(b)}.get()`, type: "Vec<crate::conversation::highlight::CodeLine>", kind: "value" } },
    };
  }
  // The toolbar a path may wrap in (wrapRewrite): its element and whether a path in it wrapped.
  if (h.from === "@/viewers/toolbar-wrap" && h.hook === "useViewerToolbarWrap") {
    return {
      prelude: [
        "let toolbar_wrap = crate::viewers::path::ToolbarWrap::provide();",
        "let viewer_titlebar = element_ref();",
        "let viewer_edits_group = element_ref();",
        "let overlay_row = use_context::<crate::components::viewer_parts::ViewerOverlayRow>().map(|c| c.0);",
      ],
      names: {
        viewerBar: { read: "toolbar_wrap.bar", type: "ElementRef", kind: "element", target: "toolbar_wrap.bar" },
        viewerTitlebar: { read: "viewer_titlebar", type: "ElementRef", kind: "element", target: "viewer_titlebar" },
        viewerEditsGroup: { read: "viewer_edits_group", type: "ElementRef", kind: "element", target: "viewer_edits_group" },
        pathWrapped: { read: "toolbar_wrap.wrapped()", type: "bool", kind: "value" },
      },
      attach: [
        { ref: "viewerBar", method: "on_layout", code: "move |b: &Bounds<Points>| toolbar_wrap.laid_out(b.size.width.0)" },
        { ref: "viewerTitlebar", method: "window_drag", code: "true" },
        { ref: "viewerTitlebar", method: "style_with", code: "move |s| crate::components::viewer_parts::apply_titlebar_row(s, overlay_row)" },
        { ref: "viewerEditsGroup", method: "style_when", code: "move || !slot.filled() && !crate::node::given(props.edits, props.slot_nodes, \"edits\"), |s| s.hidden()" },
      ],
    };
  }
  if (h.from === "@/hooks/use-follow-end" && h.hook === "useFollowEnd" && !args.length) {
    const fields = (h.pattern ?? "").replace(/^\{|\}$/g, "").split(",").map((x) => x.trim()).filter(Boolean);
    const names: Record<string, import("./stmt.ts").Name> = {};
    const prelude = ["let follow = crate::viewers::follow::FollowEnd::new();"];
    const attach: Attach[] = [];
    for (const f of fields) {
      const [k, as] = f.split(":").map((x) => x.trim());
      const n = as ?? k;
      if (k === "ref") {
        names[n] = { read: "follow.list", type: "ElementRef", kind: "element", target: "follow.list" };
        // The list it scrolls follows its end and reports where the reader is.
        attach.push({ ref: n, method: "follow_end", code: "px(crate::viewers::follow::THRESHOLD)" }, { ref: n, method: "initial_scroll_at_end", code: "" }, { ref: n, method: "on_scroll", code: "move |e: &ScrollEvent| follow.scrolled(e)" });
      } else if (k === "atEnd") names[n] = { read: "follow.at_end()", type: "bool", kind: "value" };
      else if (k === "scrollToEnd") {
        prelude.push(`let ${id(n)} = move || follow.scroll_to_end();`);
        names[n] = { read: id(n), type: "Fn", kind: "fn", ret: "()" };
      } else return undefined;
    }
    return { prelude, names, attach };
  }
  return undefined;
}

function parseExpr(text: string): ts.Expression {
  const sf = ts.createSourceFile("x.tsx", `(${text})`, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  let e = (sf.statements[0] as ts.ExpressionStatement).expression;
  while (ts.isParenthesizedExpression(e)) e = e.expression;
  return e;
}

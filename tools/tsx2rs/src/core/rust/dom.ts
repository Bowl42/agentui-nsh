// DOM measurement, scrolling and queries mapped to nsh's own APIs
// nsh reports layout after it happens (`on_layout`, on the engine thread,
// before the frame is applied), so an effect that follows an element's size
// with ResizeObserver is the element's `on_layout` setting the same state;
// the effect goes. Focus, `scrollIntoView` and `select` are the element
// ref's methods (stmt.ts). A synchronous read anywhere else
// (`getBoundingClientRect` in a handler, `querySelector`) has no nsh form:
// it stays a `todo!()`, an override.
import { ts } from "../ts.ts";
import type { HookUseIR } from "../ir.ts";
import { parse, type Tx } from "./stmt.ts";

type Node = import("typescript").Node;

/** A listener the element given a ref (`ref={name}`) takes. */
export interface Attach {
  ref: string;
  method: string;
  code: string;
}

const SIZE: Record<string, "width" | "height"> = {
  clientWidth: "width",
  offsetWidth: "width",
  clientHeight: "height",
  offsetHeight: "height",
  width: "width",
  height: "height",
};

/** `useEffect(() => { const el = ref.current; if (!el) return; const o = new ResizeObserver(() =>
 * setW(el.clientWidth)); o.observe(el); return () => o.disconnect() }, [..])`: the ref's element's
 * `on_layout` setting the state. The callback may be a local function the effect also calls once
 * (`const measure = () => {..}; measure(); new ResizeObserver(measure)`: nsh's first layout is that
 * call), with locals of its own, and set a value computed from the sizes (`setWide(el.clientWidth >=
 * 48 * rem)`, the root's font size `getComputedStyle(document.documentElement).fontSize` 16, nsh's
 * rem). Undefined unless the whole effect is that. */
export function resizeEffect(h: HookUseIR, tx: Tx): Attach[] | undefined {
  const src = h.args?.[0];
  if (!src || !/ResizeObserver/.test(src)) return undefined;
  const f = parse(src);
  if (!(ts.isArrowFunction(f) || ts.isFunctionExpression(f)) || !ts.isBlock(f.body)) return undefined;
  const els = new Map<string, string>(); // `el` → the ref it is the current of
  type Set = { setter: string; of: string; prop?: "width" | "height"; text?: string };
  const observers = new Map<string, Set[]>();
  const observed: { observer: string; target: string }[] = [];
  const fns = new Map<string, import("typescript").ArrowFunction | import("typescript").FunctionExpression>();
  const refOf = (e: Node): string | undefined => {
    if (ts.isIdentifier(e)) return els.get(e.text);
    if (ts.isPropertyAccessExpression(e) && e.name.text === "current" && ts.isIdentifier(e.expression)) return e.expression.text;
    return undefined;
  };
  // A callback's statements: its locals (inlined where read) and its setters' calls.
  const setsOf = (cb: import("typescript").ArrowFunction | import("typescript").FunctionExpression): Set[] | undefined => {
    const locals = new Map<string, string>();
    const stmts = ts.isBlock(cb.body) ? [...cb.body.statements] : [cb.body];
    const sets: Set[] = [];
    for (const st of stmts) {
      if (ts.isVariableStatement(st)) {
        for (const d of st.declarationList.declarations) {
          if (!ts.isIdentifier(d.name) || !d.initializer) return undefined;
          locals.set(d.name.text, d.initializer.getText());
        }
        continue;
      }
      const c = ts.isExpressionStatement(st) ? st.expression : ts.isBlock(cb.body) ? undefined : (st as import("typescript").Expression);
      if (!c || !ts.isCallExpression(c) || !ts.isIdentifier(c.expression) || c.arguments.length !== 1) return undefined;
      const a = c.arguments[0];
      // `el.clientWidth`, `el.getBoundingClientRect().width`
      let prop: string | undefined;
      let of: Node | undefined;
      if (ts.isPropertyAccessExpression(a)) {
        prop = a.name.text;
        of = a.expression;
        if (ts.isCallExpression(of) && ts.isPropertyAccessExpression(of.expression) && of.expression.name.text === "getBoundingClientRect") of = of.expression.expression;
      }
      const r = of && refOf(of);
      if (prop && SIZE[prop] && r) {
        sets.push({ setter: c.expression.text, prop: SIZE[prop], of: r });
        continue;
      }
      // A value computed from the element's size: its locals inlined, the root's font size nsh's rem.
      let text = a.getText();
      for (let i = 0; i < 4; i++) for (const [n, v] of locals) text = text.replace(new RegExp(`\\b${n}\\b`, "g"), `(${v})`);
      text = text.replace(/parseFloat\(\s*getComputedStyle\(\s*document\.documentElement\s*\)\.fontSize\s*\)(\s*\|\|\s*[\d.]+)?/g, "16");
      const refs = [...text.matchAll(/\b(\w+)\.(clientWidth|offsetWidth|clientHeight|offsetHeight)\b/g)];
      const targets = new Set(refs.map((m) => els.get(m[1])));
      if (!refs.length || targets.size !== 1 || targets.has(undefined)) return undefined;
      sets.push({ setter: c.expression.text, of: [...targets][0]!, text });
    }
    return sets;
  };
  for (const st of f.body.statements) {
    if (ts.isVariableStatement(st)) {
      for (const d of st.declarationList.declarations) {
        if (!ts.isIdentifier(d.name) || !d.initializer) return undefined;
        const i = d.initializer;
        if (ts.isPropertyAccessExpression(i) && i.name.text === "current" && ts.isIdentifier(i.expression)) {
          els.set(d.name.text, i.expression.text);
          continue;
        }
        if (ts.isArrowFunction(i) || ts.isFunctionExpression(i)) {
          fns.set(d.name.text, i);
          continue;
        }
        if (ts.isNewExpression(i) && ts.isIdentifier(i.expression) && i.expression.text === "ResizeObserver" && i.arguments?.[0]) {
          const a0 = i.arguments[0];
          const cb = ts.isIdentifier(a0) ? fns.get(a0.text) : ts.isArrowFunction(a0) || ts.isFunctionExpression(a0) ? a0 : undefined;
          const sets = cb && setsOf(cb);
          if (!sets) return undefined;
          observers.set(d.name.text, sets);
          continue;
        }
        return undefined;
      }
      continue;
    }
    // `if (!el) return;`
    if (ts.isIfStatement(st) && !st.elseStatement && ts.isPrefixUnaryExpression(st.expression) && ts.isReturnStatement(ts.isBlock(st.thenStatement) ? st.thenStatement.statements[0] : st.thenStatement)) continue;
    // `measure()`: the first measuring, nsh's first layout.
    if (ts.isExpressionStatement(st) && ts.isCallExpression(st.expression) && ts.isIdentifier(st.expression.expression) && fns.has(st.expression.expression.text) && !st.expression.arguments.length) continue;
    if (ts.isExpressionStatement(st) && ts.isCallExpression(st.expression) && ts.isPropertyAccessExpression(st.expression.expression)) {
      const pa = st.expression.expression;
      if (pa.name.text === "observe" && ts.isIdentifier(pa.expression) && st.expression.arguments[0]) {
        const target = refOf(st.expression.arguments[0]);
        if (!target) return undefined;
        observed.push({ observer: pa.expression.text, target });
        continue;
      }
      return undefined;
    }
    // `return () => observer.disconnect()`: nsh's listener goes with its element.
    if (ts.isReturnStatement(st)) {
      if (st.expression && /^\(\)\s*=>\s*\{?\s*\w+\.disconnect\(\);?\s*\}?$/.test(st.expression.getText())) continue;
      return undefined;
    }
    return undefined;
  }
  const out: Attach[] = [];
  for (const o of observed) {
    for (const s of observers.get(o.observer) ?? []) {
      const setter = tx.lookup(s.setter);
      if (setter?.kind !== "setter" || s.of !== o.target) return undefined;
      let value: string | undefined;
      if (s.prop) {
        const v = `b.size.${s.prop}.0`;
        value = setter.type === "f64" ? `${v} as f64` : setter.type === "f32" ? v : undefined;
      } else if (s.text) {
        // The sizes as sentinels the translation keeps, then the layout's.
        const w = "987654.25", hgt = "987653.75";
        const text = s.text.replace(/\b\w+\.(clientWidth|offsetWidth)\b/g, w).replace(/\b\w+\.(clientHeight|offsetHeight)\b/g, hgt);
        try {
          value = tx.exprAs(parse(text), setter.type).code.replaceAll(w, "(b.size.width.0 as f64)").replaceAll(hgt, "(b.size.height.0 as f64)");
        } catch {
          return undefined;
        }
      }
      if (!value) return undefined;
      out.push({ ref: o.target, method: "on_layout", code: `move |b: &Bounds<Points>| ${setter.target}.set(${value})` });
    }
  }
  return out.length ? out : undefined;
}

const MODIFIER: Record<string, string> = { metaKey: "meta", ctrlKey: "ctrl", altKey: "alt", shiftKey: "shift" };

/** `useEffect(() => { const h = (event: KeyboardEvent) => { if (event.key === K && (event.metaKey ||
 * event.ctrlKey)) { event.preventDefault(); act() } }; window.addEventListener("keydown", h); return
 * () => window.removeEventListener("keydown", h) }, [..])`: a keyboard shortcut of the window, nsh's
 * `on_key_with` per keystroke the test allows (`meta+b`, `ctrl+b`), firing in text inputs too as a
 * window's listener hears them; the platform consumes the key (the `preventDefault`), and the
 * binding goes with the component. Undefined unless the whole effect is that. */
export function keyEffect(h: HookUseIR, tx: Tx): string[] | undefined {
  const src = h.args?.[0];
  if (!src || !/addEventListener\(\s*["']keydown["']/.test(src)) return undefined;
  const f = parse(src);
  if (!(ts.isArrowFunction(f) || ts.isFunctionExpression(f)) || !ts.isBlock(f.body)) return undefined;
  const st = f.body.statements;
  if (st.length !== 3 || !ts.isVariableStatement(st[0]) || !ts.isExpressionStatement(st[1]) || !ts.isReturnStatement(st[2])) return undefined;
  const d = st[0].declarationList.declarations[0];
  const fn = d?.initializer;
  if (!d || !ts.isIdentifier(d.name) || !fn || !(ts.isArrowFunction(fn) || ts.isFunctionExpression(fn)) || fn.parameters.length !== 1 || !ts.isIdentifier(fn.parameters[0].name)) return undefined;
  const name = d.name.text;
  const ev = fn.parameters[0].name.text;
  if (st[1].expression.getText().replace(/\s+/g, "") !== `window.addEventListener("keydown",${name})`) return undefined;
  if (!/^\(\)=>\{?window\.removeEventListener\(["']keydown["'],\w+\);?\}?$/.test(st[2].expression?.getText().replace(/\s+/g, "") ?? "")) return undefined;
  // The handler: one `if` whose test is the key and its modifiers.
  const body = ts.isBlock(fn.body) ? fn.body.statements : undefined;
  const test = body?.length === 1 && ts.isIfStatement(body[0]) && !body[0].elseStatement ? body[0] : undefined;
  if (!test) return undefined;
  let key: string | undefined;
  let strokes: string[][] = [[]];
  const of = (e: Node): string | undefined => (ts.isPropertyAccessExpression(e) && ts.isIdentifier(e.expression) && e.expression.text === ev ? e.name.text : undefined);
  const term = (e: Node): boolean => {
    while (ts.isParenthesizedExpression(e)) e = e.expression;
    if (ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) return term(e.left) && term(e.right);
    if (ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.EqualsEqualsEqualsToken && of(e.left) === "key") {
      const r = e.right;
      key = ts.isStringLiteral(r) ? r.text : ts.isIdentifier(r) ? tx.scope.constText?.(r.text) : undefined;
      return key !== undefined && /^[a-z0-9]$/.test(key);
    }
    // One modifier, or any of several (`event.metaKey || event.ctrlKey`): a keystroke each.
    const alts: string[] = [];
    const any = (x: Node): boolean => {
      while (ts.isParenthesizedExpression(x)) x = x.expression;
      if (ts.isBinaryExpression(x) && x.operatorToken.kind === ts.SyntaxKind.BarBarToken) return any(x.left) && any(x.right);
      const m = of(x);
      if (!m || !MODIFIER[m]) return false;
      alts.push(MODIFIER[m]);
      return true;
    };
    if (!any(e)) return false;
    strokes = strokes.flatMap((s) => alts.map((a) => [...s, a]));
    return true;
  };
  if (!term(test.expression) || key === undefined) return undefined;
  // Its action, without `event.preventDefault()` (nsh consumes a key a binding takes).
  const acts = (ts.isBlock(test.thenStatement) ? [...test.thenStatement.statements] : [test.thenStatement]).filter((s) => !(ts.isExpressionStatement(s) && s.expression.getText().replace(/\s+/g, "") === `${ev}.preventDefault()`));
  const reads = (n: Node): boolean => (ts.isIdentifier(n) && n.text === ev) || !!ts.forEachChild(n, (c) => (reads(c) ? true : undefined));
  if (acts.some(reads)) return undefined;
  const act = tx.body(acts as unknown as readonly import("typescript").Statement[]);
  tx.scope.uses?.add("nsh_core::keymap::When");
  return strokes.map((s) => `on_key_with(${JSON.stringify([...s, key].join("+"))}, KeyOptions { when: When::Always, ..Default::default() }, move |_| ${act});`);
}

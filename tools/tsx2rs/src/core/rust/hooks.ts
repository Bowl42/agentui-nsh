// React state → nsh's signals, memos and effects (rules.md, sections 1 and
// 11.1). A component runs once in nsh: `useState` is a signal, `useMemo` a
// memo, `useEffect` an effect that reads its deps and runs its body
// untracked (so it runs exactly when they change, as React's), `useRef` a
// stored cell or, given to `ref=`, an element ref; a derived `const` is a
// closure read where it is used. Each hook is translated whole or not at all:
// one the translator cannot type stays a `todo!()` with its source.
import type { ComponentIR, HookUseIR, LocalIR } from "../ir.ts";
import { Todo } from "./expr.ts";
import { type ContextInfo, fnOf, guardNarrows, isCopy, jsType, type Name, narrowed, optOf, parse, parseStatements, rustName, Tx, type TxScope } from "./stmt.ts";
import { ts } from "../ts.ts";
import { type Attach, keyEffect, resizeEffect } from "./dom.ts";

export interface Lowered {
  /** Rust statements, in body order. */
  prelude: string[];
  /** The names the body binds, as the JSX's bindings read them. */
  names: Map<string, Name>;
  /** Hooks and locals translated (by index into `c.hooks` and name). */
  hooks: Set<number>;
  locals: Set<string>;
  /** What could not be translated: what and its source. */
  gaps: { what: string; ts: string }[];
  /** Listeners the elements given refs take (an effect measuring one: its `on_layout`). */
  attach: Attach[];
}

/** Names a `ref=` attribute anywhere in the component's JSX gives an element. */
export function elementRefs(c: ComponentIR): Set<string> {
  const out = new Set<string>();
  const walk = (j: unknown): void => {
    if (!j || typeof j !== "object") return;
    if (Array.isArray(j)) return j.forEach(walk);
    const o = j as { k?: string; attrs?: { name: string; value?: string }[] };
    if (o.k === "el") for (const a of o.attrs ?? []) if (a.name === "ref" && a.value && /^\w+$/.test(a.value)) out.add(a.value);
    for (const v of Object.values(o)) if (v && typeof v === "object") walk(v);
  };
  walk(c.returns);
  return out;
}

/** The hooks and locals of a component's body, lowered in order. `scope` knows its props;
 * names made here are added to `names` as they are made. */
export function lowerBody(c: ComponentIR, scope: TxScope, skip: (h: HookUseIR) => boolean): Lowered {
  const out: Lowered = { prelude: [], names: new Map(), hooks: new Set(), locals: new Set(), gaps: [], attach: [] };
  // Early returns above an item narrow what their guards test (`if (!panel) return null`).
  const guards = c.returns.filter((r) => r.when).flatMap((r) => {
    try {
      return [{ line: r.loc.line, names: guardNarrows(r.when!) }];
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return [];
    }
  });
  let line = 0;
  const inner: TxScope = {
    ...scope,
    name: (n) => {
      const v = out.names.get(n) ?? scope.name(n);
      return v && guards.some((g) => g.line < line && g.names.includes(n)) ? narrowed(v, (t) => !!scope.accessors?.(t)) : v;
    },
  };
  const refs = elementRefs(c);
  // Body order: hooks and locals interleave in source; their locations order them.
  const items: ({ k: "hook"; h: HookUseIR; i: number } | { k: "local"; l: LocalIR })[] = [
    ...c.hooks.map((h, i) => ({ k: "hook" as const, h, i })),
    ...c.locals.map((l) => ({ k: "local" as const, l })),
  ].sort((a, b) => (a.k === "hook" ? a.h.loc.line : a.l.loc.line) - (b.k === "hook" ? b.h.loc.line : b.l.loc.line));
  for (const it of items) {
    if (it.k === "hook" && skip(it.h)) continue;
    line = it.k === "hook" ? it.h.loc.line : it.l.loc.line;
    const tx = new Tx(inner);
    try {
      if (it.k === "hook") {
        // An effect following an element's size: the element's `on_layout` (dom.ts).
        const effect = it.h.hook === "useEffect" || it.h.hook === "useLayoutEffect";
        const area = effect ? inner.areaEffect?.(it.h, tx) : undefined;
        if (area) {
          out.prelude.push(...area.prelude);
          out.attach.push(...area.attach);
          out.hooks.add(it.i);
          continue;
        }
        const measured = effect ? resizeEffect(it.h, tx) : undefined;
        if (measured) {
          out.attach.push(...measured);
          out.hooks.add(it.i);
          continue;
        }
        // An effect that is a window's keyboard shortcut: nsh's key bindings (dom.ts).
        const keys = it.h.hook === "useEffect" ? keyEffect(it.h, tx) : undefined;
        if (keys) {
          out.prelude.push(...keys);
          out.hooks.add(it.i);
          continue;
        }
        // A library hook the crate's runtime gives (`useHighlightedCode`, `useFollowEnd`).
        const lib = inner.libHook?.(it.h, tx);
        if (lib) {
          out.prelude.push(...lib.prelude);
          for (const [k, v] of Object.entries(lib.names)) out.names.set(k, v);
          out.attach.push(...(lib.attach ?? []));
          out.hooks.add(it.i);
          continue;
        }
        const lines = hook(it.h, tx, refs, out.names);
        if (lines === undefined) continue;
        out.prelude.push(...lines);
        out.hooks.add(it.i);
      } else {
        const lines = local(it.l, tx, out.names);
        if (lines === undefined) continue;
        out.prelude.push(...lines);
        out.locals.add(it.l.name);
      }
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      if (process.env.TSX2RS_DEBUG) console.error(`todo at: ${e.ts}`);
      const what = it.k === "hook" ? `hook ${it.h.hook}: ${e.message}` : `local ${it.l.name}: ${e.message}`;
      out.gaps.push({ what, ts: it.k === "hook" ? `${it.h.hook}(${(it.h.args ?? []).join(", ")})` : it.l.text });
    }
  }
  return out;
}

function typeOf(h: HookUseIR, name: string): string {
  const t = h.types?.[name];
  if (!t || t.unresolved) throw new Todo(`the type of ${name}${t?.unresolved ? ` (${t.unresolved})` : ""}`, name);
  return jsType(t.rust);
}

function hook(h: HookUseIR, tx: Tx, refs: Set<string>, names: Map<string, Name>): string[] | undefined {
  const args = h.args ?? [];
  const [b0, b1] = h.binds;
  switch (h.hook) {
    case "useState": {
      if (!b0) return [];
      // An element a portal fills (`useState<HTMLElement | null>`, set by its `ref`): a target
      // (crate::node::Target) the element places and the state's readers fill.
      const dom = h.types?.[b0];
      if (dom?.unresolved === "DOM type HTMLElement" && /^HTMLElement( \| null)?$/.test(dom.ts) && /^(null)?$/.test((args[0] ?? "").trim())) {
        const id = rustName(b0);
        names.set(b0, { read: `Some(${id})`, type: "Option<crate::node::Target>", kind: "value" });
        if (b1) names.set(b1, { read: id, type: "crate::node::Target", kind: "value", target: "portal" });
        return [`let ${id} = crate::node::Target::new();`];
      }
      const t = typeOf(h, b0);
      const init = args[0] === undefined ? "Default::default()" : initial(tx, args[0], t);
      const id = rustName(b0);
      names.set(b0, { read: `${id}.get()`, type: t, kind: "signal", target: id });
      if (b1) names.set(b1, { read: id, type: t, kind: "setter", target: id });
      return [`let ${id} = signal::<${t}>(${init});`];
    }
    case "useReducer": {
      // `useReducer(reducer, init)`: a signal and a dispatch that sets it to the reducer's answer.
      if (!b0 || args.length < 2) throw new Todo("a reducer without an initial value", h.hook);
      const t = typeOf(h, b0);
      const id = rustName(b0);
      const reducer = tx.lookup(args[0].trim());
      if (reducer?.kind !== "fn") throw new Todo("a reducer that is not a function of the module", args[0]);
      const init = initial(tx, args[1], t);
      names.set(b0, { read: `${id}.get()`, type: t, kind: "signal", target: id });
      if (b1) names.set(b1, { read: rustName(b1), type: "Fn", kind: "fn", ret: "()" });
      return [`let ${id} = signal::<${t}>(${init});`, ...(b1 ? [`let ${rustName(b1)} = move |action| ${id}.set(${reducer.read}(${id}.get_untracked(), action));`] : [])];
    }
    case "useMemo": {
      if (!b0 || !args[0]) return [];
      const f = parse(args[0]);
      if (!(ts.isArrowFunction(f) || ts.isFunctionExpression(f))) throw new Todo("a memo of no function", args[0]);
      // A memo of an object a context of the module gives (`useMemo(() => ({ state, onX }), [..])`
      // for `<XContext value={context}>`): its struct of accessors, made once (each field a memo).
      const own = h.types?.[b0]?.defines?.find((d) => d.kind === "struct" && d.name === h.types?.[b0]?.rust);
      const like = own && !ts.isBlock(f.body) ? tx.scope.accessorsLike?.(own.members.map((m) => m.slice(0, m.indexOf(":")).trim())) : undefined;
      if (like) {
        const v = tx.exprAs(f.body, like);
        const id = rustName(b0);
        names.set(b0, { read: id, type: like, kind: "value" });
        return [`let ${id} = ${v.code};`];
      }
      // A memo of an anonymous object of spreads (`{ ...defaultLabels, ...labels }`): the struct its
      // first spread is (a labels struct's merge is the prop as it is).
      const body0 = ts.isBlock(f.body) ? undefined : f.body;
      const lit = body0 && (ts.isParenthesizedExpression(body0) ? body0.expression : body0);
      if (lit && ts.isObjectLiteralExpression(lit) && ts.isSpreadAssignment(lit.properties[0] ?? lit) && /^\{/.test(h.types?.[b0]?.ts?.trim() ?? "")) {
        const v = tx.expr(lit);
        const id = rustName(b0);
        names.set(b0, { read: `${id}()`, type: v.type, kind: "value" });
        return [`let ${id} = move || -> ${v.type} { ${v.code} };`];
      }
      const t = typeOf(h, b0);
      const id = rustName(b0);
      // A struct of accessors (a context's value that holds functions): made once, here; its memos
      // follow what each field reads, as the memo of the whole would.
      if (tx.scope.accessors?.(t) && !ts.isBlock(f.body)) {
        names.set(b0, { read: id, type: t, kind: "value" });
        return [`let ${id} = ${tx.exprAs(f.body, t).code};`];
      }
      tx.ret = { kind: "value", type: t };
      const body = ts.isBlock(f.body) ? tx.block(f.body.statements) : tx.exprAs(f.body, t).code;
      names.set(b0, { read: `${id}.get()`, type: t, kind: "signal", target: id });
      return [`let ${id} = computed(move || -> ${t} { ${body} });`];
    }
    case "useCallback": {
      if (!b0 || !args[0]) return [];
      const v = tx.closure(parse(args[0]) as never);
      const id = rustName(b0);
      names.set(b0, { read: id, type: "Fn", kind: "fn", ret: v.ret ?? "()" });
      return [`let ${id} = ${v.code};`];
    }
    case "useRef": {
      if (!b0) return [];
      const id = rustName(b0);
      if (refs.has(b0)) {
        names.set(b0, { read: id, type: "ElementRef", kind: "element", target: id });
        return [`let ${id} = element_ref();`];
      }
      const t = typeOf(h, b0);
      const init = args[0] === undefined ? "Default::default()" : initial(tx, args[0], t);
      names.set(b0, { read: id, type: t, kind: "stored", target: id });
      return [`let ${id} = stored::<${t}>(${init});`];
    }
    case "useEffect":
    case "useLayoutEffect": {
      const f = args[0] ? parse(args[0]) : undefined;
      if (!f || !(ts.isArrowFunction(f) || ts.isFunctionExpression(f))) throw new Todo("an effect of no function", args[0] ?? "");
      tx.ret = { kind: "effect" };
      const body = ts.isBlock(f.body) ? tx.body(f.body.statements) : `{ ${tx.exprStmt(f.body)} }`;
      // Its deps are read (subscribed) and the body runs untracked: it runs when they change.
      if (h.deps === null) return [`effect(move || ${body});`];
      const reads = h.deps.map((d) => track(tx, d)).filter((x) => x !== "");
      return [`effect(move || { ${reads.join(" ")} untracked(move || ${body}) });`];
    }
    case "useId":
      return undefined;
    case "useContext":
      return context(h, tx, names, tx.scope.context?.(args[0]?.trim() ?? ""));
  }
  // A hook merging a part's own labels over a context's (`useLabels(own?)`): the context's read
  // where it is given none; else a memo of the context's labels with its own set over them.
  const lh = tx.scope.labelsHook?.(h.hook, h.from);
  if (lh) {
    if (!args[0] || /^(undefined|null)$/.test(args[0].trim())) return context({ ...h, args: [] }, tx, names, lh.ci);
    if (!b0 || h.pattern) throw new Todo("a merge of labels not bound to one name", h.hook);
    const id = rustName(b0);
    const own = tx.exprAs(parse(args[0]), lh.partial).code;
    names.set(b0, { read: `${id}.get()`, type: lh.ci.type, kind: "signal", target: id });
    return [
      `let ${id}_around = use_context::<${lh.ci.path}>().map(|c| c.0);`,
      `let ${id} = computed(move || ${id}_around.map_or_else(${lh.ci.default.replace(/\(\)$/, "")}, |m| m.get()).merged(&${own}));`,
    ];
  }
  // A hook of the project that only reads a context (`const useTone = () => useContext(X)`).
  const ci = tx.scope.hookContext?.(h.hook, h.from);
  if (ci) return context(h, tx, names, ci);
  // A hook the pack maps to one value (nsh's idiom for `useIsMobile`).
  const pv = tx.scope.hookValue?.(h.hook, h.args);
  if (pv && b0 && h.binds.length === 1 && !h.pattern) {
    names.set(b0, { read: pv.read, type: pv.type, kind: "value" });
    return [];
  }
  // A project hook, compiled as a function of its arguments (each a closure).
  const ph = tx.scope.projectHook?.(h.hook, h.from);
  if (ph) {
    if (args.length > ph.params.length) throw new Todo("a hook given more arguments than it takes", h.hook);
    const as = ph.params.map((t, i) => (args[i] !== undefined ? `move || ${tx.exprAs(parse(args[i]), t).code}` : "move || None"));
    const id = h.pattern ? `${rustName(h.binds[0] ?? "v")}_of` : rustName(b0 ?? "_hook");
    const call = `let ${id} = ${ph.path}(${as.join(", ")});`;
    const val: Name = ph.accessor ? { read: id, type: ph.ret, kind: "value" } : { read: `${id}()`, type: ph.ret, kind: "value" };
    if (!h.pattern) {
      if (b0) names.set(b0, val);
      return [call];
    }
    // `const { a, b: c } = useX()`: each name its field.
    const pat = (parseStatements(`const ${h.pattern} = x`)[0] as import("typescript").VariableStatement).declarationList.declarations[0].name;
    const out = [call];
    for (const x of tx.destructure(pat, { code: val.read, type: val.type }, pat)) {
      const xid = rustName(x.name);
      const sig = fnOf(x.v.type);
      if (sig) {
        names.set(x.name, { read: `(${x.v.code})`, type: x.v.type, kind: "value" });
        continue;
      }
      out.push(`let ${xid} = move || -> ${x.v.type} { ${unparen(x.v.code)} };`);
      names.set(x.name, { read: `${xid}()`, type: x.v.type, kind: "value", enumName: tx.scope.enumOf?.(x.v.type.replace(/^Option<(.*)>$/, "$1")) });
    }
    return out;
  }
  throw new Todo(`the hook ${h.hook}`, h.hook);
}

/** A context read: the provider's memo around it, if any (one lookup where it is made; its
 * ancestors do not change), else the context's default. */
function context(h: HookUseIR, tx: Tx, names: Map<string, Name>, ci: ContextInfo | undefined): string[] {
  const b0 = h.binds[0];
  if (!ci) throw new Todo("a context this module cannot see", h.args?.[0] ?? h.hook);
  if (!b0) return [];
  const id = rustName(b0);
  // Required (its hook throws outside a provider): the value, read where the reader is made.
  // A struct of accessors: the hook's own name for it, its functions (optional ones too) called
  // where they are read.
  if (ci.accessors && ci.required !== undefined) {
    const inner = optOf(ci.type) ?? ci.type;
    const own = h.pattern ? rustName(h.hook.replace(/^use/, "").replace(/^\w/, (c) => c.toLowerCase())) : id;
    const line = `let ${own} = use_context::<${ci.path}>().map(|c| c.0).expect(${JSON.stringify(ci.required)});`;
    if (!h.pattern) {
      names.set(b0, { read: own, type: inner, kind: "value" });
      return [line];
    }
    // `const { a, b } = useX()`: each name its field, read where it is used.
    const pat = (parseStatements(`const ${h.pattern} = x`)[0] as import("typescript").VariableStatement).declarationList.declarations[0].name;
    const out = [line];
    for (const x of tx.destructure(pat, { code: own, type: inner }, pat)) {
      if (fnOf(x.v.type) || fnOf(optOf(x.v.type) ?? "")) {
        names.set(x.name, { read: /^[\w.]+\(\)$/.test(x.v.code) ? x.v.code : `(${x.v.code})`, type: x.v.type, kind: "value" });
        continue;
      }
      const xid = rustName(x.name);
      out.push(`let ${xid} = move || -> ${x.v.type} { ${unparen(x.v.code)} };`);
      names.set(x.name, { read: `${xid}()`, type: x.v.type, kind: "value", enumName: tx.scope.enumOf?.(x.v.type.replace(/^Option<(.*)>$/, "$1")) });
    }
    return out;
  }
  // A hook that throws outside a provider: the value, a panic with its message without one.
  if (ci.required !== undefined) {
    const get = `use_context::<${ci.path}>().map(|c| c.0).expect(${JSON.stringify(ci.required)})`;
    if (!h.pattern) {
      names.set(b0, { read: ci.accessors ? id : `${id}.get()`, type: ci.type, kind: "value", enumName: ci.enumName });
      return [`let ${id} = ${get};`];
    }
    // `const { a, b } = useX()`: each name its field (a struct of accessors' memo or function).
    const pat = (parseStatements(`const ${h.pattern} = x`)[0] as import("typescript").VariableStatement).declarationList.declarations[0].name;
    const holder = `${rustName(h.binds[0])}_of`;
    const out = [`let ${holder} = ${get};`];
    for (const x of tx.destructure(pat, { code: ci.accessors ? holder : `${holder}.get()`, type: ci.type }, pat)) {
      const xid = rustName(x.name);
      if (fnOf(x.v.type)) {
        names.set(x.name, { read: `(${x.v.code})`, type: x.v.type, kind: "value" });
        continue;
      }
      out.push(`let ${xid} = move || -> ${x.v.type} { ${unparen(x.v.code)} };`);
      names.set(x.name, { read: `${xid}()`, type: x.v.type, kind: "value", enumName: tx.scope.enumOf?.(x.v.type.replace(/^Option<(.*)>$/, "$1")) });
    }
    return out;
  }
  // A struct of accessors (`Copy`): read as it is, its fields where they are read.
  if (ci.accessors && !h.pattern) {
    names.set(b0, { read: id, type: ci.type, kind: "value" });
    return [`let ${id} = use_context::<${ci.path}>().map(|c| c.0);`];
  }
  const cheap = /^[\w:]+$|^None$|^\d/.test(ci.default);
  // A flag that is false outside a provider: `is_some_and` (clippy's unnecessary_map_or).
  const read = ci.default === "false" ? `${id}.is_some_and(|m| m.get())` : /^[\w:]+\(\)$/.test(ci.default) ? `${id}.map_or_else(${ci.default.slice(0, -2)}, |m| m.get())` : `${id}.map_or${cheap ? "" : "_else"}(${cheap ? ci.default : `|| ${ci.default}`}, |m| m.get())`;
  names.set(b0, { read, type: ci.type, kind: "value", enumName: ci.enumName });
  void tx;
  return [`let ${id} = use_context::<${ci.path}>().map(|c| c.0);`];
}

/** A dep subscribed without cloning its value. */
function track(tx: Tx, dep: string): string {
  const d = dep.trim();
  const v = /^\w+$/.test(d) ? tx.lookup(d) : undefined;
  if (v?.kind === "setter" || v?.kind === "stored" || v?.kind === "element") return "";
  if (v?.kind === "signal" && v.target) return `${v.target}.with(|_| ());`;
  if (v && /^props\.\w+\.get\(\)$/.test(v.read)) return `${v.read.replace(/\.get\(\)$/, "")}.with(|_| ());`;
  const e = tx.exprText(d);
  return `let _ = ${e.code};`;
}

/** A state's or ref's initial value; a function initializer (`useState(() => ..)`) is called once. */
function initial(tx: Tx, text: string, t: string): string {
  const e = parse(text);
  if (ts.isArrowFunction(e) && !e.parameters.length && !ts.isBlock(e.body)) return `untracked(|| ${tx.exprAs(e.body, t).code})`;
  // TS types an optional chain into a list without a check (`sessions[0]?.id`) as the field's
  // type: absent, it starts as the type's empty value, which every read here treats as JS's
  // `undefined` (a lookup that finds nothing).
  let v: { code: string; type: string };
  try {
    v = tx.exprAs(e, t);
  } catch (err) {
    const o = tx.expr(e);
    if (!(err instanceof Todo) || optOf(o.type) !== t || !/^(SharedString|f64|bool)$/.test(t) || !/\?\./.test(text)) throw err;
    v = { code: `${o.code}.unwrap_or_default()`, type: t };
  }
  return /\.get\(\)|\(\)$/.test(v.code) ? `untracked(|| ${v.code})` : v.code;
}

function local(l: LocalIR, tx: Tx, names: Map<string, Name>): string[] | undefined {
  if (l.form === "element" || l.form === "mutable") return undefined;
  // Static classes (`cn("a", x)` of literals and class consts): the elements naming it take them.
  if (l.form === "static" && l.init && /^cn\(/.test(l.init.trim())) return [];
  if (l.pattern && l.init) return destructuringLocal(l, tx, names);
  if (!l.init || l.name.includes(",")) throw new Todo("a destructuring local", l.text);
  // Classes held in a const (`const box = cn(..)`, `const ring = ".."`): read where the classes are
  // (the front end gives a class reference to it its classes), not a value.
  if (/^(cn|clsx)\(/.test(l.init.trim()) || (l.form === "static" && /^["'`][^"'`$]*["'`]$/.test(l.init.trim()) && classList(l.init.trim().slice(1, -1)))) return undefined;
  const id = rustName(l.name);
  if (l.form === "handler") {
    // A function of the body: a closure, called where it is used.
    let src = l.init;
    if (/^function\b/.test(src.trim())) {
      const st = parseStatements(src)[0];
      if (!st || !ts.isFunctionDeclaration(st) || !st.body) throw new Todo("a function", src);
      const async = st.modifiers?.some((m) => m.kind === ts.SyntaxKind.AsyncKeyword) ? "async " : "";
      src = `${async}(${st.parameters.map((p) => p.getText()).join(", ")}) => ${st.body.getText()}`;
    }
    const v = tx.closure(parse(src) as never);
    names.set(l.name, { read: id, type: "Fn", kind: "fn", ret: v.ret ?? "()" });
    return [`let ${id} = ${v.code};`];
  }
  // An anonymous object type (`{ ...defaults, ...given }`) is the struct its literal makes.
  // A literal union written out (`const state = open ? "expanded" : "collapsed"`): the module's
  // enum of those literals, where it has one (a context's field of that type).
  const lits = l.type?.ts.split("|").map((x) => x.trim().match(/^"([^"\\]*)"$/)?.[1]);
  const union = lits && lits.length > 1 && lits.every((x) => x !== undefined) ? tx.scope.enumOfLiterals?.(lits as string[]) : undefined;
  if (union) {
    const v = tx.exprAs(parse(l.init), union);
    names.set(l.name, { read: `${id}()`, type: union, kind: "value", enumName: union });
    return [`let ${id} = move || -> ${union} { ${unparen(v.code)} };`];
  }
  const named = l.type && !l.type.unresolved && !(l.type.rust === "Empty" || (l.type.defines?.some((d) => d.kind === "struct" && d.name === l.type!.rust) && !tx.scope.struct?.(l.type.rust) && !tx.scope.accessors?.(l.type.rust)));
  const t = named ? jsType(l.type!.rust) : undefined;
  // A struct of accessors (a context's value that holds functions): made once, here.
  if (t && tx.scope.accessors?.(t)) {
    const v = tx.exprAs(parse(l.init), t);
    names.set(l.name, { read: id, type: t, kind: "value" });
    return [`let ${id} = ${v.code};`];
  }
  let v: { code: string; type: string };
  let ty: string;
  try {
    v = t ? tx.exprAs(parse(l.init), t) : tx.expr(parse(l.init));
    ty = t ?? v.type;
  } catch (e) {
    // TS types a list's item read without a check (`sessions[0]`) as present: here it is an Option,
    // and so is a value that falls back to one (`find(..) ?? sessions[0]`), as JS's may be undefined.
    const o = t && optOf(t) === undefined ? tx.expr(parse(l.init)) : undefined;
    if (!(e instanceof Todo) || !o || o.type !== `Option<${t}>`) throw e;
    v = o;
    ty = o.type;
  }
  if (ty === "?" || ty === "Fn") throw new Todo(`a local of type ${ty}`, l.text);
  const code = tx.coerce(v, ty);
  // A derived value: a closure (Copy while it captures Copy handles), read where it is used.
  names.set(l.name, { read: `${id}()`, type: ty, kind: "value" });
  return [`let ${id} = move || -> ${ty} { ${unparen(code)} };`];
}

/** Whether a string reads as Tailwind classes (most of its words utilities: `-`, `:`). */
function classList(v: string): boolean {
  const ws = v.trim().split(/\s+/);
  return ws.length > 1 && ws.filter((w) => /[-:]/.test(w)).length * 2 >= ws.length;
}

/** Whether values of the type can be held in a `signal` (cloned out on each read). */
export function cheapRead(t: string): boolean {
  return isCopy(t) || t === "SharedString";
}

/** `const { a, b: c } = value`: each name a closure reading its field of the value, which is read
 * once per read (a name in scope is read as it is; another expression is a closure of its own). */
function destructuringLocal(l: LocalIR, tx: Tx, names: Map<string, Name>): string[] {
  const pat = (parseStatements(`const ${l.pattern} = x`)[0] as import("typescript").VariableStatement).declarationList.declarations[0].name;
  const init = parse(l.init!);
  const v = tx.expr(init);
  if (v.type === "?" || v.type === "Fn") throw new Todo(`a destructuring of a ${v.type}`, l.text);
  const out: string[] = [];
  let src = v;
  if (!ts.isIdentifier(init)) {
    const id = `${rustName(l.name.split(",")[0].trim())}_of`;
    out.push(`let ${id} = move || -> ${v.type} { ${v.code} };`);
    src = { code: `${id}()`, type: v.type };
  }
  for (const x of tx.destructure(pat, src, init)) {
    const id = rustName(x.name);
    const t = l.types?.[x.name];
    const ty = t && !t.unresolved ? jsType(t.rust) : x.v.type;
    out.push(`let ${id} = move || -> ${ty} { ${unparen(tx.coerce(x.v, ty))} };`);
    names.set(x.name, { read: `${id}()`, type: ty, kind: "value", enumName: tx.scope.enumOf?.(ty.replace(/^Option<(.*)>$/, "$1")) });
  }
  return out;
}

/** `(x as f64)` as a block's value: without its parentheses. */
export function unparen(code: string): string {
  if (!/^\(.*\)$/s.test(code)) return code;
  let d = 0;
  for (let i = 0; i < code.length; i++) {
    if (code[i] === "(") d++;
    if (code[i] === ")" && --d === 0 && i < code.length - 1) return code;
  }
  return code.slice(1, -1);
}

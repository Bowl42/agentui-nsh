// Lists of elements a render builds by statements: agentui's
//
//   const parts: React.ReactNode[] = []
//   for (const match of text.matchAll(pattern)) {
//     if (match.index > at) parts.push(text.slice(at, match.index))
//     parts.push(<LongRun key={match.index} text={match[0]} />)
//     ...
//   }
//   return <>{parts}</>
//
// runs once in nsh. The statements are a memo computing each list as data:
// per pushed element, a variant of the list's enum holding the values its
// JSX reads from the statements' own names (a loop's item, a `let`), keyed
// by its `key` (or its place, as React's) and the element it is; strings
// pushed are a text variant. The list is shown with `each`, a row made per
// key as the element it was pushed as, its JSX reading the values from its
// row (and the component's props and state as they are). Names the final
// JSX reads from the statements (`{open} open`) are fields of the memo's
// value; a `return` among the statements ends the build with which return
// it was, and the component shows that return's JSX in place of the last.
import type { BuildIR, JsxIR } from "../ir.ts";
import { ts } from "../ts.ts";
import { Todo } from "./expr.ts";
import { isCopy, type Name, parseStatements, rustName, Tx, type TxScope } from "./stmt.ts";

type Expression = import("typescript").Expression;
type Node = import("typescript").Node;

/** What the component emitter gives the build. */
export interface BuildHost {
  component: string;
  scope(): TxScope;
  /** Adds a module item (the lists' enums, the memo's struct). */
  item(name: string, code: string): void;
  /** An element of a row, the names given read from the row. */
  row(names: Map<string, Name>, j: JsxIR): string;
}

interface Field {
  name: string;
  field: string;
  type: string;
  read: string;
}

interface Variant {
  name: string;
  fields: Field[];
  jsx?: JsxIR;
  text?: boolean;
}

interface List {
  name: string;
  id: string;
  enumName: string;
  variants: Variant[];
}

const pascal = (s: string) => s.replace(/(^|[-_\s])(\w)/g, (_, __, c: string) => c.toUpperCase()).replace(/^\w/, (c) => c.toUpperCase());

function unwrap(e: Node): Node {
  while (ts.isParenthesizedExpression(e) || ts.isAsExpression(e) || ts.isNonNullExpression(e) || ts.isSatisfiesExpression(e)) e = e.expression;
  return e;
}

const isJsx = (e: Node) => ts.isJsxElement(e) || ts.isJsxSelfClosingElement(e) || ts.isJsxFragment(e);

/** Identifiers an expression reads (not property names, JSX attribute names or tags, object keys). */
function identifiers(e: Node): Set<string> {
  const out = new Set<string>();
  const visit = (x: Node) => {
    if (ts.isIdentifier(x)) {
      const p = x.parent;
      const isName =
        (p && ts.isPropertyAccessExpression(p) && p.name === x) ||
        (p && ts.isPropertyAssignment(p) && p.name === x) ||
        (p && ts.isJsxAttribute(p) && p.name === x) ||
        (p && (ts.isJsxOpeningElement(p) || ts.isJsxSelfClosingElement(p) || ts.isJsxClosingElement(p)) && p.tagName === x);
      if (!isName) out.add(x.text);
      if (p && ts.isShorthandPropertyAssignment(p)) out.add(x.text);
    }
    ts.forEachChild(x, visit);
  };
  visit(e);
  return out;
}

/** Names a JSX tree reads in its expressions. */
export function jsxReads(j: unknown, out = new Set<string>()): Set<string> {
  if (!j || typeof j !== "object") return out;
  if (Array.isArray(j)) {
    for (const x of j) jsxReads(x, out);
    return out;
  }
  const o = j as Record<string, unknown>;
  const words = (t: unknown) => {
    if (typeof t !== "string") return;
    for (const m of t.replace(/"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'/g, "").matchAll(/(?<![\w.$])[A-Za-z_$][\w$]*/g)) out.add(m[0]);
  };
  if (o.k === "expr") words(o.text);
  if (typeof o.form === "string" && o.str !== true && "value" in o) words(o.value);
  if (o.k === "cond") words(o.test);
  if (o.k === "dyn") words(o.text);
  if (o.k === "variants") words(o.args);
  for (const [k, v] of Object.entries(o)) if (k !== "loc" && v && typeof v === "object") jsxReads(v, out);
  return out;
}

export class Build {
  b: BuildIR;
  host: BuildHost;
  lists = new Map<string, List>();
  /** The memo's struct: its name and the statements' names the returns' JSX reads. */
  structName: string;
  fields: Field[] = [];
  /** Returns among the statements: the JSX each shows (null for nothing), or its text. */
  rets: { jsx: JsxIR | null; text?: boolean; declared: Set<string>; textCode?: string }[] = [];
  prelude: string[] = [];
  /** Names the final JSX reads, as the memo's fields. */
  names = new Map<string, Name>();

  constructor(b: BuildIR, host: BuildHost) {
    this.b = b;
    this.host = host;
    this.structName = `${host.component}Built`;
  }

  has(name: string): boolean {
    return this.lists.has(name);
  }

  /** Lowers the statements to the memo `built`; `finalJsx` is what the last return shows. Throws a Todo. */
  lower(finalJsx: unknown) {
    const stmts = parseStatements(this.b.source);
    for (const l of this.b.lists) this.lists.set(l, { name: l, id: rustName(l), enumName: `${this.host.component}${pascal(l)}`, variants: [] });
    // The statements' own names the returns' JSX reads: fields of the memo's value.
    const top: string[] = [];
    for (const s of stmts) if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations) if (ts.isIdentifier(d.name) && !this.lists.has(d.name.text)) top.push(d.name.text);
    const reads = jsxReads(finalJsx);
    const scope: TxScope = { ...this.host.scope(), push: (list, arg, tx) => this.push(list, arg, tx) };
    const tx = new Tx(scope);
    tx.ret = { kind: "build", f: (e, t) => this.ret(e, t, top) };
    const body: string[] = [];
    const types = new Map<string, string>();
    tx.within({}, () => {
      for (const s of stmts) {
        if (ts.isVariableStatement(s) && s.declarationList.declarations.some((d) => ts.isIdentifier(d.name) && this.lists.has(d.name.text))) {
          for (const d of s.declarationList.declarations) {
            const l = ts.isIdentifier(d.name) ? this.lists.get(d.name.text) : undefined;
            if (!l) throw new Todo("a list of elements declared with other names", s.getText());
            const t = `Vec<(crate::keyed::Key, ${l.enumName})>`;
            tx.declare(l.name, { read: l.id, type: t, kind: "elements", target: l.id });
            body.push(`let mut ${l.id}: ${t} = Vec::new();`);
          }
          continue;
        }
        body.push(tx.stmt(s));
      }
      for (const n of top) {
        const v = tx.frames[0].get(n);
        if (v) types.set(n, v.type);
      }
    });
    for (const r of this.rets) if (r.jsx) jsxReads(r.jsx, reads);
    for (const n of top) {
      if (!reads.has(n)) continue;
      const t = types.get(n);
      if (!t || t === "?" || t === "Fn") throw new Todo(`the statements' ${n} read by the JSX, of no data type`, n);
      this.fields.push({ name: n, field: rustName(n), type: t, read: rustName(n) });
    }
    const listFields = [...this.lists.values()].map((l) => ({ field: l.id, type: `Vec<(crate::keyed::Key, ${l.enumName})>` }));
    const all = [...listFields, ...this.fields.map((f) => ({ field: f.field, type: f.type }))];
    const hasRets = this.rets.length > 0;
    const hasText = this.rets.some((r) => r.text);
    const literal = (ret: number, declared: Set<string> | undefined, text?: string) => {
      const parts = [
        ...listFields.map((f) => f.field),
        ...this.fields.map((f) => (declared && !declared.has(f.name) ? `${f.field}: Default::default()` : f.field)),
        ...(hasRets ? [`ret: ${ret}`] : []),
        ...(hasText ? [`ret_text: ${text ?? "Default::default()"}`] : []),
      ];
      return `${this.structName} { ${parts.join(", ")} }`;
    };
    let code = body.join(" ");
    this.rets.forEach((r, i) => {
      code = code.replace(`\u0001${i + 1}\u0001`, `return ${literal(i + 1, r.declared, r.textCode)};`);
    });
    const sf = [
      ...all.map((f) => `    ${f.field}: ${f.type},`),
      ...(hasRets ? ["    /// Which return ended the build (0: the last)."].concat(["    ret: u8,"]) : []),
      ...(hasText ? ["    ret_text: SharedString,"] : []),
    ];
    this.host.item(this.structName, `/// What [\`${this.host.component}\`]'s render builds: its lists of elements and the values its JSX reads.\n#[derive(Clone, PartialEq, Default)]\nstruct ${this.structName} {\n${sf.join("\n")}\n}`);
    this.prelude.push(`let built = computed(move || -> ${this.structName} { ${code} ${literal(0, undefined)} });`);
    for (const f of this.fields) this.names.set(f.name, { read: `built.with(|b| b.${f.field}${isCopy(f.type) ? "" : ".clone()"})`, type: f.type, kind: "value" });
  }

  /** `parts.push(x)`: the row's key and its variant's values. */
  push(list: string, arg: Expression, tx: Tx): string {
    const l = this.lists.get(list)!;
    const e = unwrap(arg);
    if (ts.isSpreadElement(arg)) throw new Todo("a spread pushed to a list of elements", arg.getText());
    if (isJsx(e)) {
      const entry = this.b.jsx.find((x) => x.at === e.getStart());
      if (!entry) throw new Todo("a pushed element the front end did not read", e.getText());
      const own = new Set(tx.frames.flatMap((f) => [...f.keys()]));
      const fields: Field[] = [];
      for (const n of identifiers(e)) {
        if (!own.has(n) || this.lists.has(n)) continue;
        const v = tx.lookup(n)!;
        if (v.type === "?" || v.type === "Fn" || v.kind === "fn") throw new Todo(`${n} read by a pushed element, of no data type`, e.getText());
        fields.push({ name: n, field: rustName(n), type: v.type, read: v.read });
      }
      const shape = l.variants.length;
      const tag = entry.jsx.k === "el" ? (entry.jsx.tagKind === "fragment" ? "Fragment" : pascal(entry.jsx.tag.replace(/\./g, ""))) : "Element";
      let name = tag;
      for (let i = 2; l.variants.some((v) => v.name === name); i++) name = `${tag}${i}`;
      l.variants.push({ name, fields, jsx: entry.jsx });
      const keyAttr = ts.isJsxFragment(e) ? undefined : (ts.isJsxElement(e) ? e.openingElement : e).attributes.properties.find((a) => ts.isJsxAttribute(a) && a.name.getText() === "key") as import("typescript").JsxAttribute | undefined;
      let key = `crate::keyed::Key::index(${shape}, ${l.id}.len())`;
      if (keyAttr?.initializer) {
        const k = ts.isStringLiteral(keyAttr.initializer) ? tx.expr(keyAttr.initializer) : ts.isJsxExpression(keyAttr.initializer) && keyAttr.initializer.expression ? tx.expr(keyAttr.initializer.expression) : undefined;
        if (!k) throw new Todo("a key of no value", keyAttr.getText());
        if (k.type === "f64") key = `crate::keyed::Key::number(${shape}, ${k.code})`;
        else if (k.type === "SharedString") key = `crate::keyed::Key::text(${shape}, ${k.code})`;
        else if (k.type === "usize") key = `crate::keyed::Key::index(${shape}, ${k.code})`;
        else throw new Todo(`a key of type ${k.type}`, keyAttr.getText());
      }
      const vals = fields.map((f) => (f.read === f.field ? f.field : `${f.field}: ${f.read}`));
      // Its fields are settled once the row is made (fields its JSX does not read are dropped).
      return `${l.id}.push((${key}, ${l.enumName}::${name}\u0002${l.name}:${shape}:${vals.join(", ")}\u0002));`;
    }
    const v = tx.expr(e);
    let code: string;
    if (v.type === "SharedString") code = v.code;
    else if (v.type === "f64") code = `SharedString::from(${tx.display(v)}.to_string())`;
    else throw new Todo(`a ${v.type} pushed to a list of elements`, e.getText());
    let shape = l.variants.findIndex((x) => x.text);
    if (shape < 0) {
      shape = l.variants.length;
      l.variants.push({ name: "Text", fields: [], text: true });
    }
    return `${l.id}.push((crate::keyed::Key::index(${shape}, ${l.id}.len()), ${l.enumName}::Text(${code})));`;
  }

  /** A `return` among the statements: the build ends, and the component shows what it returns. */
  ret(e: Expression | undefined, tx: Tx, top: string[]): string {
    const declared = new Set(top.filter((n) => tx.frames[0]?.has(n)));
    const n = this.rets.length + 1;
    if (!e || e.kind === ts.SyntaxKind.NullKeyword) {
      this.rets.push({ jsx: null, declared });
      return `\u0001${n}\u0001`;
    }
    const x = unwrap(e);
    if (isJsx(x)) {
      const entry = this.b.jsx.find((j) => j.at === x.getStart());
      if (!entry) throw new Todo("a returned element the front end did not read", x.getText());
      const own = new Set(tx.frames.slice(1).flatMap((f) => [...f.keys()]));
      for (const id of identifiers(x)) if (own.has(id)) throw new Todo(`a return reading ${id} of a loop or block`, x.getText());
      this.rets.push({ jsx: entry.jsx, declared });
      return `\u0001${n}\u0001`;
    }
    const v = tx.expr(x);
    if (v.type !== "SharedString") throw new Todo(`a return of a ${v.type}`, x.getText());
    this.rets.push({ jsx: null, text: true, declared, textCode: v.code });
    return `\u0001${n}\u0001`;
  }

  /** The rows of list `name` (`{parts}`): keyed, each made as the element it was pushed as. */
  list(name: string): string {
    const l = this.lists.get(name)!;
    const vs = l.variants;
    if (!vs.length) return "";
    const multi = vs.length > 1;
    const sel = (pat: string, expr: string) => `match &p.1 { ${pat} => ${expr}${multi ? ", _ => unreachable!()" : ""} }`;
    const arms = vs.map((v) => {
      if (v.text) return `nsh_core::prelude::text(move || piece.with(|p| ${sel(`${l.enumName}::Text(v)`, "v.clone()")}))`;
      const names = new Map<string, Name>();
      for (const f of v.fields) {
        const pat = `${l.enumName}::${v.name} { ${f.field}: v, .. }`;
        names.set(f.name, { read: `piece.with(|p| ${sel(pat, isCopy(f.type) ? "*v" : "v.clone()")})`, type: f.type, kind: "row", target: `piece.with(|p| ${sel(pat, "$")})` });
      }
      const el = this.host.row(names, v.jsx!) || "view().hidden()";
      // Fields the row does not read are not kept.
      v.fields = v.fields.filter((f) => el.includes(`${l.enumName}::${v.name} { ${f.field}: v, .. }`));
      return el;
    });
    const items = `move || built.with(|b| b.${l.id}.clone())`;
    const key = `|it: &(crate::keyed::Key, ${l.enumName})| it.0.clone()`;
    if (!multi) return `each(${items}, ${key}, move |piece, _| ${arms[0]})`;
    return `each(${items}, ${key}, move |piece, _| match piece.with_untracked(|p| p.0.shape) { ${arms.map((a, i) => `${i === arms.length - 1 ? "_" : i} => ${a}.into_element(),`).join(" ")} })`;
  }

  /** The pushes' and the enums' fields, once the rows have said which they read; each list's enum:
   * a variant per pushed element (the values its row reads), a text one for strings. */
  finish(lines: string[]): string[] {
    for (const l of this.lists.values()) {
      const fix = (s: string) =>
        s.replace(new RegExp(`\u0002${l.name}:(\\d+):([^\u0002]*)\u0002`, "g"), (_, shape: string) => {
          const v = l.variants[Number(shape)];
          return v.fields.length ? ` { ${v.fields.map((f) => (f.read === f.field ? f.field : `${f.field}: ${f.read}`)).join(", ")} }` : "";
        });
      lines = lines.map(fix);
      const vs = l.variants.map((v) => (v.text ? "    Text(SharedString)," : v.fields.length ? `    ${v.name} { ${v.fields.map((f) => `${f.field}: ${f.type}`).join(", ")} },` : `    ${v.name},`));
      this.host.item(l.enumName, `/// The rows of [\`${this.host.component}\`]'s \`${l.name}\`, as its render pushes them: each element's values.\n#[derive(Clone, PartialEq)]\nenum ${l.enumName} {\n${vs.join("\n")}\n}`);
    }
    return lines;
  }

  /** The component's element with the returns among the statements: each shown while the build ended there. */
  wrap(last: string, el: (j: JsxIR) => string): string {
    let out = last;
    for (let i = this.rets.length - 1; i >= 0; i--) {
      const r = this.rets[i];
      const shown = r.text ? "nsh_core::prelude::text(move || built.with(|b| b.ret_text.clone()))" : r.jsx ? el(r.jsx) || "view().hidden()" : "view().hidden()";
      out = `when(move || built.with(|b| b.ret == ${i + 1}), move || ${shown}).otherwise(move || ${out})`;
    }
    return out;
  }
}

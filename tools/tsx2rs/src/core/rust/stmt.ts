// TS expressions and statements → Rust, typed.
// Components compute in their bodies, effects and handlers; this
// translates what it can type soundly and throws a `Todo` (the caller's
// `todo!()`) for the rest. JS numbers are `f64` here; a value of another
// numeric type (a prop typed `usize` by its name) is converted where it is
// read and written. Strings are `SharedString`; JS's string operations whose
// semantics Rust's differ from (UTF-16 lengths and slices, locale numbers)
// go through `crate::js`.
import { ts } from "../ts.ts";
import { Todo } from "./expr.ts";

type Node = import("typescript").Node;
type Expression = import("typescript").Expression;
type Statement = import("typescript").Statement;

/** A translated expression and its Rust type (`?` for `undefined`/`null` before it meets a type). */
export interface Val {
  code: string;
  type: string;
  /** A string literal's text: compared and formatted as it is. */
  lit?: string;
  /** A closure's (`Fn`) return type. */
  ret?: string;
}

/** What a name in scope is. */
export interface Name {
  /** How it reads as a value (`count.get()`, `props.label.get()`, `title()`, `x.clone()`). */
  read: string;
  type: string;
  /** signal: a state (`set`); stored: a ref's cell; element: an element ref; setter: a state's
   * setter (`target` its signal, `type` its value's); callback: a callback prop (the scope's
   * `call`); fn: a function or closure (`read` is how it is called, `ret` its type); mutable: a
   * `let` (assignable); row: a list row's item (`target` reads a field `$` of `v`, the item,
   * without cloning the row); elements: a list of elements a render builds (`parts.push(<X/>)`,
   * the scope's `push`). */
  kind?: "signal" | "stored" | "element" | "setter" | "callback" | "fn" | "mutable" | "row" | "value" | "elements";
  target?: string;
  ret?: string;
  /** An enum the value compares with string literals (`variant === "x"`). */
  enumName?: string;
}

/** A React context a component reads: its Rust type's path, its value's type and default. */
export interface ContextInfo {
  path: string;
  type: string;
  enumName?: string;
  /** The default (`createContext`'s argument) as Rust of `type`. */
  default: string;
  /** Its value is a struct of accessors (it holds functions): given as it is, not as a memo. */
  accessors?: boolean;
  /** Read through a hook that throws outside a provider: the value itself (`type` not an Option),
   * a panic with this message where no provider is around. */
  required?: string;
}

/** A field of a struct of accessors (a context's value that holds functions): a memo of a data
 * value, or a stored function (`Rc<dyn Fn(A) -> R>`) of its argument types. */
export type Accessor = { kind: "memo"; type: string } | { kind: "fn"; args: string[]; ret: string; optional?: boolean };

/** An optional function field of a struct of accessors (`onX: ((v: T) => void) | undefined`): a memo
 * of a `crate::func::Func` while there is one, read as an Option of the function. */
export const optionalFnField = (args: string[], ret: string) => `crate::func::MaybeFunc<${fnType(args, ret)}>`;

/** A function's type as a Val's: `dyn Fn(A, B) -> R`. */
export const fnType = (args: string[], ret: string) => `dyn Fn(${args.join(", ")})${ret === "()" ? "" : ` -> ${ret}`}`;
export const fnOf = (t: string): { args: string[]; ret: string } | undefined => {
  const m = t.match(/^dyn Fn\((.*?)\)(?: -> (.+))?$/);
  return m ? { args: m[1] ? m[1].split(/,\s*/) : [], ret: m[2] ?? "()" } : undefined;
};

/** What a library hook gives (TxScope.libHook): its lines, the names it binds, its refs' listeners. */
export interface LibHook {
  prelude: string[];
  names: Record<string, Name>;
  attach?: import("./dom.ts").Attach[];
}

export interface TxScope {
  name(n: string): Name | undefined;
  /** A context of this module or another (`module`, its import path), by its TS name. */
  context?(name: string, module?: string): ContextInfo | undefined;
  /** A hook whose body is one `useContext(X)` (`useTone`), in this module or `module`. */
  hookContext?(hook: string, module: string): ContextInfo | undefined;
  /** A project hook merging a part's own labels over the ones a context gives (`useLabels(own?:
   * Partial<XLabels>)`: `own ? { ...inherited, ...own } : inherited`): the context and the partial's
   * Rust type. */
  labelsHook?(hook: string, module: string): { ci: ContextInfo; partial: string } | undefined;
  /** A callback prop called (`onClose()`): the statement that emits it. */
  call?(n: string, args: Val[]): string | undefined;
  /** A callback prop awaited (`await onCreate(a, b)`): the event emitted with a reply, as a future
   * of the app's answer (`Future<Result<T, SharedString>>`, crate::answer). */
  awaitCall?(n: string, args: Val[]): Val | undefined;
  /** A struct's fields (TS name → Rust type), by the struct's Rust name. */
  fields?(type: string): Record<string, string> | undefined;
  /** An enum's variant for a string literal (`Enum::Variant`). */
  variant?(enumName: string, literal: string): string | undefined;
  /** Paths the output uses (`std::time::Duration`). */
  uses?: Set<string>;
  /** A struct made by an object literal (`{ width, min }` as a `SidebarWidth`): its fields' Rust
   * types as declared (TS name → type; numbers may be `f32`/`usize`), the struct emitted as a module
   * item when it is not yet. Undefined for a type that is not a struct this module can make. */
  struct?(type: string): Record<string, string> | undefined;
  /** The enum a type is when it is one made from a literal union (`"opening" | "closing"`): its
   * name, the enum emitted in the module. */
  enumOf?(type: string): string | undefined;
  /** The module's enum of a literal union written out (`"expanded" | "collapsed"`), by its literals. */
  enumOfLiterals?(literals: string[]): string | undefined;
  /** A module's string const's text, where it is known at compile time (`${NUL}none`). */
  constText?(name: string): string | undefined;
  /** Whether the app gives a callback prop (`onX`): Rust code of a flag, where the pack names one
   * (api.json `given`); undefined: always. */
  given?(callback: string): string | undefined;
  /** A struct of accessors of the module's contexts with these fields (Rust names), by its name. */
  accessorsLike?(fields: string[]): string | undefined;
  /** An enum's literals, by its name. */
  enumLiterals?(name: string): string[] | undefined;
  /** A module const object literal's entries (key → its value's source text). */
  record?(name: string): Record<string, string> | undefined;
  /** A struct of accessors' fields (TS name → accessor), by its Rust name. */
  accessors?(type: string): Record<string, Accessor> | undefined;
  /** `rest["key"]` where `rest` is the component's rest props: that prop's read, if it has one. */
  restProp?(rest: string, key: string): { read: string; type: string } | undefined;
  /** A hook the pack evaluates to one value (`useIsMobile` → the idiom's test). */
  hookValue?(hook: string, args?: string[]): { read: string; type: string } | undefined;
  /** A project hook compiled as a Rust function (`use_x(move || a)`): its path, its parameters'
   * types (each passed as a closure), what it returns, and whether that is a struct of accessors
   * (returned as it is) rather than a closure of the value. */
  projectHook?(hook: string, from: string): { path: string; params: string[]; ret: string; accessor: boolean } | undefined;
  /** An element (or text) pushed to a list of elements a render builds (`parts.push(<X/>)`): the
   * statement that adds its row's data (build.ts). */
  push?(list: string, arg: Expression, tx: Tx): string;
  /** A function imported from a library (`encode` of `uqr`) the target maps: its Rust call. */
  /** Whether the app gives callback `n`, as a condition reads it (a flag). */
  listens?(n: string): string | undefined;
  libCall?(fn: string, args: readonly ts.Expression[], tx: Tx): Val | undefined;
  /** An effect an area lowers by hand (DOM measuring): lines before the element and the listeners
   * the elements given its refs take. */
  libHook?(h: import("../ir.ts").HookUseIR, tx: Tx): LibHook | undefined;
  areaEffect?(h: import("../ir.ts").HookUseIR, tx: Tx): { prelude: string[]; attach: import("./dom.ts").Attach[] } | undefined;
}

const NUM = /^(f64|f32|usize|u8|u16|u32|u64|i8|i16|i32|i64|isize)$/;
const COPY = /^(f64|f32|usize|u8|u16|u32|u64|i8|i16|i32|i64|isize|bool|\(\)|ElementRef)$/;
export const isNum = (t: string) => NUM.test(t);
export const isStr = (t: string) => t === "SharedString" || t === "String" || t === "&str";
export const optOf = (t: string) => t.match(/^Option<(.*)>$/)?.[1];
export const vecOf = (t: string) => t.match(/^Vec<(.*)>$/)?.[1];
/** A value of the type is `Copy` (read without a clone). */
export const isCopy = (t: string) => COPY.test(t) || (optOf(t) !== undefined && COPY.test(optOf(t)!));

/** A name's clone read only to borrow it (`row.clone().len()`): the name itself. */
function borrowed(code: string): string {
  return /^[A-Za-z_]\w*\.clone\(\)$/.test(code) ? code.slice(0, -".clone()".length) : code;
}
/** A memo of a value's code: a derived value's closure itself (`computed(state)`), else a closure. */
const memoOf = (code: string) => (/^\w+\(\)$/.test(code) ? `computed(${code.slice(0, -2)})` : `computed(move || ${code})`);

export function parse(text: string): Expression {
  const sf = ts.createSourceFile("x.tsx", `(${text})`, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const st = sf.statements[0];
  if (!st || !ts.isExpressionStatement(st)) throw new Todo("not an expression", text);
  let e = st.expression;
  while (ts.isParenthesizedExpression(e)) e = e.expression;
  return e;
}

export function parseStatements(text: string): Statement[] {
  const sf = ts.createSourceFile("x.tsx", text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  return [...sf.statements];
}

function unwrap(e: Node): Node {
  while (ts.isParenthesizedExpression(e) || ts.isNonNullExpression(e) || ts.isAsExpression(e) || ts.isSatisfiesExpression(e) || ts.isTypeAssertionExpression(e)) e = e.expression;
  return e;
}

/** How a function's `return` is translated. */
type Ret =
  | { kind: "effect" }
  | { kind: "value"; type?: string; seen?: string[] }
  | { kind: "void" }
  /** A `forEach` callback's body: a return goes on to the next item. */
  | { kind: "continue" }
  /** A render's statements building lists of elements: a return ends the build (build.ts). */
  | { kind: "build"; f: (e: Expression | undefined, tx: Tx) => string };

export class Tx {
  scope: TxScope;
  frames: Map<string, Name>[] = [];
  /** What a `return` in the code being translated means. */
  ret: Ret = { kind: "void" };

  constructor(scope: TxScope) {
    this.scope = scope;
  }

  lookup(n: string): Name | undefined {
    for (let i = this.frames.length - 1; i >= 0; i--) {
      const v = this.frames[i].get(n);
      if (v) return v;
    }
    return this.scope.name(n);
  }

  /** Runs `f` with names of its own (a block's locals, a closure's parameters). */
  within<R>(names: Record<string, Name>, f: () => R): R {
    this.frames.push(new Map(Object.entries(names)));
    try {
      return f();
    } finally {
      this.frames.pop();
    }
  }

  declare(n: string, v: Name) {
    if (!this.frames.length) this.frames.push(new Map());
    this.frames[this.frames.length - 1].set(n, v);
  }

  todo(what: string, n: Node): never {
    throw new Todo(what, n.getText());
  }

  use(path: string) {
    this.scope.uses?.add(path);
  }

  // Expressions --------------------------------------------------------------

  /** An expression from its source text. */
  exprText(text: string, want?: string): Val {
    const v = this.expr(parse(text));
    return want ? { code: this.coerce(v, want), type: want } : v;
  }

  expr(n: Node): Val {
    n = unwrap(n);
    if (ts.isStringLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) return { code: `SharedString::from(${JSON.stringify(n.text)})`, type: "SharedString", lit: n.text };
    if (ts.isNumericLiteral(n)) return { code: num(n.text), type: "f64" };
    if (n.kind === ts.SyntaxKind.TrueKeyword) return { code: "true", type: "bool" };
    if (n.kind === ts.SyntaxKind.FalseKeyword) return { code: "false", type: "bool" };
    if (n.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(n) && n.text === "undefined")) return { code: "None", type: "?" };
    if (ts.isIdentifier(n) && n.text === "Infinity" && !this.lookup("Infinity")) return { code: "f64::INFINITY", type: "f64" };
    if (ts.isIdentifier(n) && n.text === "NaN" && !this.lookup("NaN")) return { code: "f64::NAN", type: "f64" };
    if (ts.isTemplateExpression(n)) return this.template(n);
    if (ts.isIdentifier(n)) return this.ident(n);
    if (ts.isPrefixUnaryExpression(n)) {
      if (n.operator === ts.SyntaxKind.ExclamationToken) return { code: not(this.cond(n.operand)), type: "bool" };
      if (n.operator === ts.SyntaxKind.MinusToken) return { code: `-${paren(this.num(n.operand))}`, type: "f64" };
      if (n.operator === ts.SyntaxKind.PlusToken) return { code: this.num(n.operand), type: "f64" };
      this.todo("a prefix operator", n);
    }
    if (ts.isBinaryExpression(n)) return this.binary(n);
    if (ts.isConditionalExpression(n)) {
      // `x ? f(x) : y` with x an Option: x is its value in the first branch (TS's narrowing).
      const nw = this.narrowing(n.condition);
      if (nw) {
        const a = this.within({ [nw.name]: nw.as }, () => this.expr(n.whenTrue));
        const b = this.expr(n.whenFalse);
        const t = unify(a.type, b.type);
        if (!t) this.todo(`branches of types ${a.type} and ${b.type}`, n);
        return { code: `if ${letSome(nw, a.code)} { ${this.coerce(a, t)} } else { ${this.coerce(b, t)} }`, type: t };
      }
      const c = this.cond(n.condition);
      const a = this.expr(n.whenTrue);
      const b = this.expr(n.whenFalse);
      const t = unify(a.type, b.type);
      if (!t) this.todo(`branches of types ${a.type} and ${b.type}`, n);
      return { code: `if ${c} { ${this.coerce(a, t)} } else { ${this.coerce(b, t)} }`, type: t };
    }
    if (ts.isPropertyAccessExpression(n)) return this.property(n);
    if (ts.isCallExpression(n)) return this.callExpr(n);
    if (ts.isArrowFunction(n) || ts.isFunctionExpression(n)) return this.closure(n);
    if (ts.isAwaitExpression(n)) {
      if (!this.asyncDepth) this.todo("an await outside an async function", n);
      const v = this.awaitedCall(n.expression) ?? this.expr(n.expression);
      const t = futureOf(v.type);
      if (t === undefined) return v;
      // In a `try`, a fallible future's error goes to its `catch` (`?`).
      const r = t.match(/^Result<(.+), (\(\)|SharedString)>$/);
      if (r && this.tryDepth) {
        this.tryErrors.add(r[2]);
        return { code: `${paren(v.code)}.await?`, type: r[1] };
      }
      return { code: `${paren(v.code)}.await`, type: t };
    }
    if (ts.isObjectLiteralExpression(n)) return this.object(n);
    if (ts.isNewExpression(n)) return this.newExpr(n);
    if (ts.isArrayLiteralExpression(n)) return this.array(n);
    if (ts.isElementAccessExpression(n)) {
      const r = this.recordRead(n);
      if (r) return r;
      // `props["aria-label"]`: a prop of the rest the component passes on, by its name.
      const key = ts.isStringLiteral(n.argumentExpression) ? n.argumentExpression.text : undefined;
      const rp = key && ts.isIdentifier(n.expression) ? this.scope.restProp?.(n.expression.text, key) : undefined;
      if (rp) return { code: rp.read, type: rp.type };
      const o = this.expr(n.expression);
      // `match[0]`: a group of a regular expression's match.
      if (o.type === "JsMatch") return { code: `${paren(o.code.replace(/\.clone\(\)$/, ""))}.group(${this.index(n.argumentExpression)})`, type: "SharedString" };
      const item = vecOf(o.type);
      if (item) {
        const at = this.index(n.argumentExpression);
        return { code: `${paren(borrowed(o.code))}.${at === "0" ? "first()" : `get(${at})`}.cloned()`, type: `Option<${item}>` };
      }
      // A struct indexed by an enum whose values are its fields' names (`labels[state]`): a match.
      const fields = this.scope.fields?.(o.type);
      if (fields) {
        const k = this.expr(n.argumentExpression);
        const en = this.scope.enumOf?.(k.type);
        const lits = en ? this.scope.enumLiterals?.(en) : undefined;
        if (en && lits?.length && lits.every((l) => fields[l] !== undefined)) {
          const types = new Set(lits.map((l) => fields[l]));
          if (types.size !== 1) this.todo("a struct indexed by an enum, its fields of different types", n);
          const t = [...types][0];
          const arms = lits.map((l) => `${this.scope.variant!(en, l)} => ${isCopy(t) ? `o.${rustField(snakeName(l))}` : `o.${rustField(snakeName(l))}.clone()`}`);
          return { code: `{ let o = ${o.code}; match ${k.code} { ${arms.join(", ")} } }`, type: t };
        }
      }
      this.todo("an index into a non-array", n);
    }
    this.todo(`expression ${ts.SyntaxKind[n.kind]}`, n);
  }

  /** An expression where a value of type `want` is wanted: an object literal is that struct, an
   * array literal a `Vec` of its items; else the value converted (`coerce`). */
  /** A module const record read by a literal union's value (`tones[status]`, its keys the union's
   * literals): a `match` over the enum, each arm the entry's value (as `want`, where given). */
  recordRead(n: ts.ElementAccessExpression, want?: string): Val | undefined {
    if (!ts.isIdentifier(n.expression) || this.frames.some((f) => f.has((n.expression as ts.Identifier).text))) return undefined;
    const entries = this.scope.record?.(n.expression.text);
    if (!entries || !Object.keys(entries).length) return undefined;
    const k = this.expr(n.argumentExpression);
    const arms: [string, Val][] = [];
    for (const [key, src] of Object.entries(entries)) {
      const v = this.scope.variant?.(k.type, key);
      if (!v) return undefined;
      arms.push([v, want ? this.exprAs(parse(src), want) : this.expr(parse(src))]);
    }
    const t = want ?? arms.map(([, v]) => v.type).reduce<string | undefined>((a, b) => (a === undefined ? b : unify(a, b)), undefined);
    if (!t) this.todo("a record of values of different types", n);
    return { code: `match ${k.code} { ${arms.map(([v, x]) => `${v} => ${this.coerce(x, t!)},`).join(" ")} }`, type: t! };
  }

  exprAs(n: Node, want: string): Val {
    const u = unwrap(n);
    if (ts.isElementAccessExpression(u)) {
      const r = this.recordRead(u, want);
      if (r) return r;
    }
    if (ts.isObjectLiteralExpression(u)) {
      const inner = optOf(want);
      const v = this.object(u, inner ?? want);
      return { code: this.coerce(v, want), type: want };
    }
    if (ts.isArrayLiteralExpression(u)) {
      const v = this.array(u, vecOf(optOf(want) ?? want));
      return { code: this.coerce(v, want), type: want };
    }
    // A function where a labels struct's function is wanted (`count: (n) => ..`): a `Func` of it.
    const sig = fnOf(want);
    if (sig && (ts.isArrowFunction(u) || ts.isFunctionExpression(u))) return { code: this.fnValue(u, sig.args, sig.ret).replace(/^stored\(/, "crate::func::Func("), type: want };
    if (ts.isConditionalExpression(u)) {
      const nw = this.narrowing(u.condition);
      if (nw) {
        const a = this.within({ [nw.name]: nw.as }, () => this.exprAs(u.whenTrue, want).code);
        return { code: `if ${letSome(nw, a)} { ${a} } else { ${this.exprAs(u.whenFalse, want).code} }`, type: want };
      }
      const c = this.cond(u.condition);
      return { code: `if ${c} { ${this.exprAs(u.whenTrue, want).code} } else { ${this.exprAs(u.whenFalse, want).code} }`, type: want };
    }
    const v = this.expr(n);
    return { code: this.coerce(v, want), type: want };
  }

  /** An object literal as the struct `want` (or, without one, the struct its first spread is):
   * `{ a, b: x }` is `T { a, b: x, ..Default::default() }`, `{ ...base, b: x }` struct update
   * syntax, and later spreads (a `Partial<T>`, an `Option` of one) set the fields they hold, in
   * order, as JS's do. */
  object(n: import("typescript").ObjectLiteralExpression, want?: string): Val {
    const acc = want ? this.scope.accessors?.(want) : undefined;
    if (acc) return this.accessorObject(n, want!, acc);
    const spreadType = (p: import("typescript").ObjectLiteralElementLike) => (ts.isSpreadAssignment(p) ? this.expr(p.expression) : undefined);
    if (!want || !this.scope.struct?.(want)) {
      // `{ ...defaultDiffLabels, ...labels }` where the last spread is a whole struct holding every
      // field of the others (an intersection of labels, its defaults already in it): that struct.
      const spreads = n.properties.filter((p) => ts.isSpreadAssignment(p));
      const last = n.properties[n.properties.length - 1];
      if (spreads.length > 1 && last && ts.isSpreadAssignment(last)) {
        const lt = spreadType(last);
        const lf = lt && optOf(lt.type) === undefined ? this.scope.struct?.(lt.type) : undefined;
        const covers = lf && spreads.slice(0, -1).every((p) => {
          const t = spreadType(p);
          const f = t ? this.scope.struct?.(optOf(t.type) ?? t.type) : undefined;
          return !!f && Object.keys(f).every((k) => k in lf);
        });
        if (covers) return lt!;
      }
      const first = n.properties.find((p) => ts.isSpreadAssignment(p));
      const t = first ? spreadType(first) : undefined;
      const st = t && (optOf(t.type) === undefined ? t.type : undefined);
      if (!st || !this.scope.struct?.(st)) this.todo(`an object literal of no struct type${want ? ` (${want})` : ""}`, n);
      want = st;
    }
    const fields = this.scope.struct!(want)!;
    const sets: { field: string; code: string }[] = [];
    let base: string | undefined;
    const steps: string[] = [];
    let block = false;
    for (const p of n.properties) {
      if (ts.isSpreadAssignment(p)) {
        const v = this.expr(p.expression);
        const inner = optOf(v.type) ?? v.type;
        if (inner === want && optOf(v.type) === undefined) {
          // A whole struct of the type sets every field: what came before it is gone.
          sets.length = 0;
          steps.length = 0;
          block = false;
          base = v.code;
          continue;
        }
        const sf = this.scope.struct?.(inner);
        if (!sf) this.todo(`a spread of a ${v.type}`, p);
        block = true;
        const assigns: string[] = [];
        for (const [k, t] of Object.entries(sf)) {
          const wt = fields[k];
          if (wt === undefined) continue;
          const f = snakeName(k);
          if (t === wt) assigns.push(`o.${rustField(f)} = s.${rustField(f)};`);
          else if (t === `Option<${wt}>`) assigns.push(`if let Some(v) = s.${rustField(f)} { o.${rustField(f)} = v; }`);
          else if (optOf(wt) !== undefined && optOf(t) === optOf(wt)) assigns.push(`o.${rustField(f)} = s.${rustField(f)};`);
          else this.todo(`a spread field ${k} of type ${t} into ${wt}`, p);
        }
        steps.push(optOf(v.type) !== undefined ? `if let Some(s) = ${v.code} { ${assigns.join(" ")} }` : `{ let s = ${v.code}; ${assigns.join(" ")} }`);
        continue;
      }
      let key: string;
      let value: Node;
      if (ts.isShorthandPropertyAssignment(p)) {
        key = p.name.text;
        value = p.name;
      } else if (ts.isPropertyAssignment(p) && (ts.isIdentifier(p.name) || ts.isStringLiteral(p.name))) {
        key = p.name.text;
        value = p.initializer;
      } else this.todo("an object member of another kind", p);
      const wt = fields[key];
      if (wt === undefined) this.todo(`the field ${key} of ${want}`, p);
      const code = this.exprAs(value, wt).code;
      if (block) steps.push(`o.${rustField(snakeName(key))} = ${code};`);
      else sets.push({ field: rustField(snakeName(key)), code });
    }
    const literal = (rest: string) => {
      const named = sets.map((x) => (x.code === x.field ? x.field : `${x.field}: ${x.code}`));
      const all = sets.length === Object.keys(fields).length;
      return `${want} { ${[...named, ...(all ? [] : [`..${rest}`])].join(", ")} }`;
    };
    if (!block && !sets.length && base !== undefined) return { code: base, type: want! };
    if (!block) return { code: literal(base ?? "Default::default()"), type: want! };
    return { code: `{ let mut o = ${literal(base ?? "Default::default()")}; ${steps.join(" ")} o }`, type: want! };
  }

  /** `new Map(entries)` and `new Set(items)`: a `HashMap`/`HashSet` collected from them (JS's are
   * read by key here; one iterated in insertion order stays a todo). */
  newExpr(n: import("typescript").NewExpression): Val {
    const c = unwrap(n.expression);
    const kind = ts.isIdentifier(c) ? c.text : "";
    if (kind !== "Map" && kind !== "Set") this.todo(`new ${kind || "of an expression"}`, n);
    const a = n.arguments?.[0];
    const ta = n.typeArguments?.map((t) => tsTypeToRust(t.getText()));
    if (!a) {
      if (!ta || ta.some((t) => !t)) this.todo(`an empty ${kind} of no type`, n);
      return kind === "Map" ? { code: "HashMap::new()", type: `HashMap<${ta[0]}, ${ta[1]}>` } : { code: "HashSet::new()", type: `HashSet<${ta[0]}>` };
    }
    const saved = this.pairs;
    this.pairs = kind === "Map";
    let v: Val;
    try {
      v = this.expr(a);
    } finally {
      this.pairs = saved;
    }
    const inner = optOf(v.type);
    const items = vecOf(inner ?? v.type);
    if (items === undefined) this.todo(`a ${kind} of a ${v.type}`, n);
    const src = inner !== undefined ? `${paren(v.code)}.into_iter().flatten()` : `${paren(v.code)}.into_iter()`;
    if (kind === "Set") {
      return { code: `${src}.collect::<HashSet<_>>()`, type: `HashSet<${items}>` };
    }
    const kv = items.match(/^\((.+?), (.+)\)$/);
    if (!kv) this.todo(`a Map of ${items}`, n);
    return { code: `${src}.collect::<HashMap<_, _>>()`, type: `HashMap<${kv[1]}, ${kv[2]}>` };
  }

  /** Set while `new Map(..)`'s entries are translated: a two-item array literal is a pair. */
  pairs = false;

  /** An object literal made as a struct of accessors (a context's value that holds functions):
   * each data field a memo of its expression, each function a stored `Rc<dyn Fn>`. Made once, where
   * the component is (not in a closure). */
  accessorObject(n: import("typescript").ObjectLiteralExpression, want: string, acc: Record<string, Accessor>): Val {
    const set = new Map<string, string>();
    for (const p of n.properties) {
      let key: string;
      let value: Node;
      if (ts.isShorthandPropertyAssignment(p)) {
        key = p.name.text;
        value = p.name;
      } else if (ts.isPropertyAssignment(p) && (ts.isIdentifier(p.name) || ts.isStringLiteral(p.name))) {
        key = p.name.text;
        value = p.initializer;
      } else if (ts.isMethodDeclaration(p) && ts.isIdentifier(p.name)) {
        key = p.name.text;
        value = ts.factory.createArrowFunction(undefined, undefined, p.parameters, undefined, undefined, p.body!);
        this.todo("a method in a struct of accessors", p);
      } else this.todo("an object member of another kind", p);
      const a = acc[key];
      if (!a) continue; // A field the Rust struct has not (a DOM element's): dropped.
      if (a.kind === "fn" && a.optional) {
        // An optional function: there while the app gives it (a callback prop: the flag the
        // pack names for it, else always); `undefined` is none.
        const u = unwrap(value);
        if (u.kind === ts.SyntaxKind.UndefinedKeyword || (ts.isIdentifier(u) && u.text === "undefined")) {
          set.set(rustField(snakeName(key)), "computed(|| None)");
          continue;
        }
        const f = this.fnValue(value, a.args, a.ret).replace(/^stored\(/, "crate::func::Func(");
        const given = ts.isIdentifier(u) && this.lookup(u.text)?.kind === "callback" ? this.scope.given?.(u.text) : undefined;
        set.set(rustField(snakeName(key)), given ? `computed(move || (${given}).then(|| ${f}))` : `computed(move || Some(${f}))`);
        continue;
      }
      const memo = (code: string) => (/^\w+\(\)$/.test(code) ? `computed(${code.slice(0, -2)})` : `computed(move || ${code})`);
      set.set(rustField(snakeName(key)), a.kind === "memo" ? memo(this.exprAs(value, a.type).code) : this.fnValue(value, a.args, a.ret));
    }
    const missing = Object.keys(acc).filter((k) => !set.has(rustField(snakeName(k))));
    if (missing.length) this.todo(`a struct of accessors without ${missing.join(", ")}`, n);
    return { code: `${want} { ${[...set].map(([k, v]) => `${k}: ${v}`).join(", ")} }`, type: want };
  }

  /** An array literal: a `Vec` of its items (`[...a, b]` extends with the spread's items). */
  array(n: import("typescript").ArrayLiteralExpression, item?: string): Val {
    // A Map's entry (`[key, value]`): a pair.
    if (this.pairs && n.elements.length === 2 && !n.elements.some((e) => ts.isSpreadElement(e))) {
      const [k, v] = n.elements.map((e) => this.expr(e));
      return { code: `(${k.code}, ${v.code})`, type: `(${k.type}, ${v.type})` };
    }
    const parts: { spread: boolean; v: Val }[] = [];
    for (const e of n.elements) {
      if (ts.isSpreadElement(e)) parts.push({ spread: true, v: this.expr(e.expression) });
      else parts.push({ spread: false, v: item ? this.exprAs(e, item) : this.expr(e) });
    }
    let t = item;
    for (const p of parts) {
      const it = p.spread ? vecOf(p.v.type) : p.v.type;
      if (it === undefined) this.todo(`a spread of a ${p.v.type} in an array`, n);
      if (it === "?") continue;
      if (!t) t = it;
      else if (unify(t, it) === undefined) this.todo(`an array of ${t} and ${it}`, n);
      else t = unify(t, it);
    }
    if (!t) return { code: "Vec::new()", type: "Vec<?>" };
    if (parts.every((p) => !p.spread)) return { code: `vec![${parts.map((p) => this.coerce(p.v, t!)).join(", ")}]`, type: `Vec<${t}>` };
    const steps = parts.filter((p) => p.v.type !== "Vec<?>").map((p) => (p.spread ? (vecOf(p.v.type) === t ? `v.extend(${p.v.code});` : `v.extend(${p.v.code}.into_iter().map(|x| ${this.coerce({ code: "x", type: vecOf(p.v.type)! }, t!)}));`) : `v.push(${this.coerce(p.v, t!)});`));
    return { code: `{ let mut v: Vec<${t}> = Vec::new(); ${steps.join(" ")} v }`, type: `Vec<${t}>` };
  }

  ident(n: import("typescript").Identifier): Val {
    const v = this.lookup(n.text);
    // A module's string const known at compile time: its text (formatted and compared as it is).
    if (!v || (v.type === "SharedString" && v.read.startsWith("SharedString::from("))) {
      const text = this.scope.constText?.(n.text);
      if (text !== undefined) return { code: v?.read ?? `SharedString::from(${JSON.stringify(text)})`, type: "SharedString", lit: text };
    }
    if (!v) this.todo(`the name ${n.text}`, n);
    if (v.kind === "setter" || v.kind === "callback") this.todo(`${n.text} as a value`, n);
    return { code: v.read, type: v.type };
  }

  /** A number expression as `f64`. */
  num(n: Node): string {
    const v = this.expr(n);
    return this.coerce(v, "f64");
  }

  /** An index (`usize`). */
  index(n: Node): string {
    const e = unwrap(n);
    if (ts.isNumericLiteral(e)) return String(Math.trunc(Number(e.text)));
    const v = this.expr(n);
    return v.type === "usize" ? v.code : `(${this.coerce(v, "f64")}) as usize`;
  }

  /** `v` as a value of type `want`, or a Todo. */
  coerce(v: Val, want: string): string {
    if (v.type === want) return v.code;
    if (isNum(v.type) && isNum(want)) {
      if (/^-?\d+(\.\d+)?$/.test(v.code) && want !== "f64" && want !== "f32") return v.code.replace(/\.0$/, "");
      if (/^-?\d+(\.\d+)?$/.test(v.code)) return v.code;
      return `(${paren(v.code)} as ${want})`;
    }
    if (v.type === "?" && optOf(want) !== undefined) return "None";
    if (v.type === "Vec<?>" && vecOf(want) !== undefined) return "Vec::new()";
    // A string literal where a literal union's enum is wanted: its variant.
    if (v.lit !== undefined && this.scope.variant && this.scope.enumOf?.(optOf(want) ?? want)) {
      const e = optOf(want) ?? want;
      const variant = this.scope.variant(e, v.lit);
      if (variant) return optOf(want) !== undefined ? `Some(${variant})` : variant;
    }
    if (v.type === "?" && want === "()") return "()";
    // A struct where one of some of its fields is wanted (a viewer's labels given to its frame,
    // `Partial<XLabels & ViewerLabels>` as ViewerLabels): those fields, as JS's object is both.
    const have = this.scope.fields?.(v.type) ?? this.scope.struct?.(v.type);
    const wantF = have && !isStr(want) ? (this.scope.fields?.(want) ?? this.scope.struct?.(want)) : undefined;
    if (have && wantF && Object.keys(wantF).length && Object.entries(wantF).every(([k, t]) => have[k] === t)) {
      const f = (k: string) => k.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
      return `{ let v = ${v.code}; ${want} { ${Object.keys(wantF).map((k) => `${rustName(f(k))}: v.${rustName(f(k))}.clone()`).join(", ")} } }`;
    }
    // A node in data where text is wanted (a viewer's facts): its text.
    if (want === "SharedString" && v.type === "crate::node::Content") return `${paren(v.code)}.text()`;
    if (want === "SharedString" && v.type === "Option<crate::node::Content>") return `${paren(v.code)}.map(|c| c.text()).unwrap_or_default()`;
    if (want === "crate::node::Content" && isStr(v.type)) return `crate::node::Content::from(${this.coerce(v, "SharedString")})`;
    // A literal union's value where a string is wanted: its literal.
    if (want === "SharedString" && this.scope.enumOf?.(v.type)) return `SharedString::from(nsh_core::element::PropEnum::js_name(&${paren(v.code)}))`;
    if (isStr(v.type) && want === "SharedString") return v.lit !== undefined ? `SharedString::from(${JSON.stringify(v.lit)})` : `SharedString::from(${v.code})`;
    const inner = optOf(want);
    if (inner !== undefined && optOf(v.type) === undefined) return `Some(${this.coerce(v, inner)})`;
    if (inner !== undefined && optOf(v.type) !== undefined) {
      const from = optOf(v.type)!;
      if (from === "?") return "None";
      if (isNum(from) && isNum(inner)) return `${paren(v.code)}.map(|v| v as ${inner})`;
    }
    throw new Todo(`a ${v.type} where a ${want} is wanted`, v.code);
  }

  /** A test that an Option name holds a value (`x`, `x !== undefined`, `x != null`) whose truthiness
   * is only that (a struct, a list, an enum): the name, its unwrapped name and how it reads. */
  narrowing(c: Node): { name: string; id: string; code: string; as: Name } | undefined {
    c = unwrap(c);
    let id: Node | undefined;
    if (ts.isIdentifier(c)) id = c;
    else if (ts.isBinaryExpression(c) && [ts.SyntaxKind.ExclamationEqualsEqualsToken, ts.SyntaxKind.ExclamationEqualsToken].includes(c.operatorToken.kind)) {
      const r = unwrap(c.right);
      if (r.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(r) && r.text === "undefined")) id = unwrap(c.left);
    }
    if (!id || !ts.isIdentifier(id)) return undefined;
    const v = this.lookup(id.text);
    const inner = v && optOf(v.type);
    if (!v || inner === undefined || inner === "?" || v.kind === "setter" || v.kind === "callback") return undefined;
    const rid = rustName(id.text);
    const copy = isCopy(inner) || !!this.scope.accessors?.(inner);
    // An Option of a string, a number or a flag is truthy only when non-empty, non-zero, true.
    const guard = !ts.isIdentifier(c) ? "" : isStr(inner) ? ` && !${rid}.is_empty()` : isNum(inner) ? ` && ${rid} != 0.0` : inner === "bool" ? ` && ${rid}` : "";
    return { name: id.text, id: rid, code: `${v.read}${guard}`, as: { read: copy ? rid : `${rid}.clone()`, type: inner, kind: "value", enumName: v.enumName } };
  }

  /** JS's truthiness, as a Rust `bool`. */
  cond(n: Node): string {
    n = unwrap(n);
    // `x && f(x)` with x an Option: f sees its value.
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) {
      const nw = this.narrowing(n.left);
      if (nw) {
        const r = this.within({ [nw.name]: nw.as }, () => this.cond(n.right));
        // `x !== undefined && x !== null`: the test alone (clippy's needless_bool).
        const t = letSome(nw, r);
        if (r === "true" && !t.startsWith("let ")) return t;
        return `if ${t} { ${r} } else { false }`;
      }
    }
    // `!x || f(x)` with x an Option: f sees its value.
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.BarBarToken) {
      const l = unwrap(n.left);
      const nw = ts.isPrefixUnaryExpression(l) && l.operator === ts.SyntaxKind.ExclamationToken ? this.narrowing(l.operand) : undefined;
      if (nw) {
        const r = this.within({ [nw.name]: nw.as }, () => this.cond(n.right));
        return `if ${letSome(nw, r)} { ${r} } else { true }`;
      }
    }
    if (ts.isBinaryExpression(n) && (n.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken || n.operatorToken.kind === ts.SyntaxKind.BarBarToken)) {
      const op = n.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken ? "&&" : "||";
      // An `||` under an `&&` keeps its parentheses (`a && (b || c)`).
      const side = (x: Node) => {
        const u = unwrap(x);
        const c = this.cond(x);
        return op === "&&" && ts.isBinaryExpression(u) && u.operatorToken.kind === ts.SyntaxKind.BarBarToken ? `(${c})` : c;
      };
      // A side known at compile time (`x !== false` of a string) folds away.
      const [l, r] = [side(n.left), side(n.right)];
      const unit = op === "&&" ? "true" : "false";
      if (l === unit) return r;
      if (r === unit) return l;
      if (l === (op === "&&" ? "false" : "true")) return l;
      return `${l} ${op} ${r}`;
    }
    if (ts.isPrefixUnaryExpression(n) && n.operator === ts.SyntaxKind.ExclamationToken) return not(this.cond(n.operand));
    // A callback prop tested (`finding || onClose`): whether the app gives it, its flag.
    if (ts.isIdentifier(n) && this.lookup(n.text)?.kind === "callback") {
      const g = this.scope.listens?.(n.text) ?? this.scope.given?.(n.text);
      if (g) return g;
    }
    const v = this.expr(n);
    // A literal union's value is a non-empty string: always truthy.
    if (this.scope.enumOf?.(v.type)) return "true";
    return truthy(v);
  }

  template(n: import("typescript").TemplateExpression): Val {
    let fmt = esc(n.head.text);
    const args: string[] = [];
    for (const s of n.templateSpans) {
      const v = this.expr(s.expression);
      if (v.lit !== undefined) fmt += esc(v.lit);
      else {
        fmt += "{}";
        args.push(this.display(v));
      }
      fmt += esc(s.literal.text);
    }
    if (!args.length) {
      const text = fmt.replace(/\{\{/g, "{").replace(/\}\}/g, "}");
      return { code: `SharedString::from(${JSON.stringify(text)})`, type: "SharedString", lit: text };
    }
    return { code: `SharedString::from(format!(${JSON.stringify(fmt)}, ${args.join(", ")}))`, type: "SharedString" };
  }

  /** A value as `format!` shows it (JS's `String(v)`). */
  display(v: Val): string {
    if (isStr(v.type) || isNum(v.type) || v.type === "bool") return v.code;
    if (optOf(v.type) !== undefined) {
      const inner = optOf(v.type)!;
      if (isStr(inner) || isNum(inner) || inner === "bool") return `${paren(v.code)}.map(|v| v.to_string()).unwrap_or_else(|| "undefined".into())`;
    }
    throw new Todo(`a ${v.type} shown as text`, v.code);
  }

  binary(n: import("typescript").BinaryExpression): Val {
    const k = n.operatorToken.kind;
    const S = ts.SyntaxKind;
    // A reply's failure is an Error (it has a message).
    if (k === S.InstanceOfKeyword && unwrap(n.right).getText() === "Error" && this.expr(n.left).type === "Thrown") return { code: "true", type: "bool" };
    if (k === S.AmpersandAmpersandToken || k === S.BarBarToken) {
      // `a || b` as a value: the first that holds (Options and strings), else a condition.
      if (k === S.BarBarToken) {
        const a = this.expr(n.left);
        const b = this.expr(n.right);
        if (a.type === "bool" && b.type === "bool") return { code: `${a.code} || ${b.code}`, type: "bool" };
        if (isStr(a.type) && isStr(b.type)) return { code: `{ let a = ${a.code}; if a.is_empty() { ${this.coerce(b, "SharedString")} } else { a } }`, type: "SharedString" };
        const inner = optOf(a.type);
        if (inner !== undefined) {
          if (optOf(b.type) !== undefined || b.type === "?") return { code: `${paren(a.code)}.or(${this.coerce(b, a.type)})`, type: a.type };
          return { code: `${paren(a.code)}.unwrap_or_else(|| ${this.coerce(b, inner)})`, type: inner };
        }
      }
      return { code: this.cond(n), type: "bool" };
    }
    if (k === S.QuestionQuestionToken) {
      const a = this.expr(n.left);
      const r = unwrap(n.right);
      const lit = ts.isObjectLiteralExpression(r) || ts.isArrayLiteralExpression(r);
      const b = lit && optOf(a.type) !== undefined ? this.exprAs(r, optOf(a.type)!) : this.expr(n.right);
      const inner = optOf(a.type);
      if (inner === undefined) return a;
      if (b.type === "?" || optOf(b.type) !== undefined) return { code: `${paren(a.code)}.or(${this.coerce(b, a.type)})`, type: a.type };
      const t = unify(inner, b.type) ?? inner;
      const d = this.coerce(b, t);
      const cheap = /^[\w.:"()-]+$/.test(d) && !/\(.+\)/.test(d.replace(/^SharedString::from\("[^"]*"\)$/, "x"));
      const a2 = t === inner ? a.code : `${paren(a.code)}.map(|v| ${this.coerce({ code: "v", type: inner }, t)})`;
      return { code: cheap ? `${paren(a2)}.unwrap_or(${d})` : `${paren(a2)}.unwrap_or_else(|| ${d})`, type: t };
    }
    if ([S.EqualsEqualsEqualsToken, S.ExclamationEqualsEqualsToken, S.EqualsEqualsToken, S.ExclamationEqualsToken].includes(k)) {
      const neg = k === S.ExclamationEqualsEqualsToken || k === S.ExclamationEqualsToken;
      return { code: this.equals(n.left, n.right, neg, n), type: "bool" };
    }
    if ([S.LessThanToken, S.GreaterThanToken, S.LessThanEqualsToken, S.GreaterThanEqualsToken].includes(k)) {
      const a = this.expr(n.left);
      const b = this.expr(n.right);
      if (!(isNum(a.type) && isNum(b.type))) this.todo(`a comparison of ${a.type} and ${b.type}`, n);
      return { code: `${this.coerce(a, "f64")} ${n.operatorToken.getText()} ${this.coerce(b, "f64")}`, type: "bool" };
    }
    if (k === S.PlusToken) {
      const a = this.expr(n.left);
      const b = this.expr(n.right);
      if (isStr(a.type) || isStr(b.type)) {
        let fmt = "";
        const args: string[] = [];
        for (const v of [a, b]) {
          if (v.lit !== undefined) fmt += esc(v.lit);
          else {
            fmt += "{}";
            args.push(this.display(v));
          }
        }
        return { code: `SharedString::from(format!(${JSON.stringify(fmt)}, ${args.join(", ")}))`, type: "SharedString" };
      }
      if (isNum(a.type) && isNum(b.type)) return { code: `${this.coerce(a, "f64")} + ${this.coerce(b, "f64")}`, type: "f64" };
      this.todo(`${a.type} + ${b.type}`, n);
    }
    if ([S.MinusToken, S.AsteriskToken, S.SlashToken, S.PercentToken].includes(k)) {
      return { code: `${paren(this.num(n.left))} ${n.operatorToken.getText()} ${paren(this.num(n.right))}`, type: "f64" };
    }
    this.todo(`operator ${n.operatorToken.getText()}`, n);
  }

  equals(l: Node, r: Node, neg: boolean, at: Node): string {
    const nullish = (x: Node) => {
      x = unwrap(x);
      return x.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(x) && x.text === "undefined");
    };
    if (nullish(l)) [l, r] = [r, l];
    if (nullish(r)) {
      // Whether the app gives a callback prop: the flag the pack names for it (api.json `given`).
      const lu0 = unwrap(l);
      if (ts.isIdentifier(lu0) && this.lookup(lu0.text)?.kind === "callback") {
        const g = this.scope.given?.(lu0.text);
        if (g) return neg ? g : not(g);
      }
      const a = this.expr(l);
      if (optOf(a.type) !== undefined) return `${paren(a.code)}.${neg ? "is_some" : "is_none"}()`;
      if (a.type === "ElementRef") return neg ? "true" : "false";
      return neg ? "true" : "false";
    }
    // `x !== false` of a value that is never a flag (a string, an element, a slot): React's test
    // for a node left out by `cond && node`, which a typed value cannot be.
    const isFalse = (x: Node) => unwrap(x).kind === ts.SyntaxKind.FalseKeyword;
    if (isFalse(l)) [l, r] = [r, l];
    if (isFalse(r)) {
      const a = this.expr(l);
      if (a.type !== "bool" && optOf(a.type) !== "bool") return neg ? "true" : "false";
    }
    const lu = unwrap(l);
    const ru = unwrap(r);
    // An enum compared with a literal: its variant (a name's enum, or an enum type the module knows).
    const enumOf = (x: Node) => {
      if (ts.isIdentifier(x) && this.lookup(x.text)?.enumName) return this.lookup(x.text)!.enumName;
      if (!this.scope.enumOf || ts.isStringLiteral(x)) return undefined;
      try {
        const t = this.expr(x).type;
        return this.scope.enumOf(optOf(t) ?? t);
      } catch (e) {
        if (!(e instanceof Todo)) throw e;
        return undefined;
      }
    };
    for (const [x, y] of [
      [lu, ru],
      [ru, lu],
    ] as const) {
      const e = enumOf(x);
      if (e && ts.isStringLiteral(y)) {
        const v = this.scope.variant?.(e, y.text);
        if (!v) this.todo(`"${y.text}" is not a variant of ${e}`, at);
        const a = this.expr(x);
        if (optOf(a.type) !== undefined) return `${paren(a.code)} ${neg ? "!=" : "=="} Some(${v})`;
        return `${paren(a.code)} ${neg ? "!=" : "=="} ${v}`;
      }
    }
    const a = this.expr(l);
    const b = this.expr(r);
    const op = neg ? "!=" : "==";
    if (b.lit === "" && isStr(a.type)) return `${neg ? "!" : ""}${paren(a.code)}.is_empty()`;
    if (b.lit !== undefined && isStr(a.type)) return `${paren(a.code)} ${op} ${JSON.stringify(b.lit)}`;
    if (a.lit !== undefined && isStr(b.type)) return `${paren(b.code)} ${op} ${JSON.stringify(a.lit)}`;
    if (b.lit !== undefined && optOf(a.type) === "SharedString") return `${neg ? "!" : ""}${paren(a.code)}.as_ref().is_some_and(|v| v == ${JSON.stringify(b.lit)})`;
    if (isNum(a.type) && isNum(b.type)) return `${this.coerce(a, "f64")} ${op} ${this.coerce(b, "f64")}`;
    const t = unify(a.type, b.type);
    if (!t) this.todo(`a comparison of ${a.type} and ${b.type}`, at);
    return `${paren(this.coerce(a, t))} ${op} ${paren(this.coerce(b, t))}`;
  }

  property(n: import("typescript").PropertyAccessExpression): Val {
    const name = n.name.text;
    // `ref.current`: an element ref is itself; a stored ref its value.
    if (name === "current" && ts.isIdentifier(unwrap(n.expression))) {
      const v = this.lookup((unwrap(n.expression) as import("typescript").Identifier).text);
      if (v?.kind === "element") return { code: v.read, type: "ElementRef" };
      if (v?.kind === "stored") return { code: `${v.read}.get()`, type: v.type };
    }
    if (ts.isIdentifier(n.expression) && n.expression.text === "Math") {
      if (name === "PI") return { code: "std::f64::consts::PI", type: "f64" };
      this.todo(`Math.${name}`, n);
    }
    if (ts.isIdentifier(n.expression) && n.expression.text === "Number" && name === "POSITIVE_INFINITY") return { code: "f64::INFINITY", type: "f64" };
    // A list row's field, read without cloning the row.
    if (ts.isIdentifier(unwrap(n.expression))) {
      const v = this.lookup((unwrap(n.expression) as import("typescript").Identifier).text);
      if (v?.kind === "row") {
        const ft = this.scope.fields?.(v.type)?.[name];
        if (ft === undefined) this.todo(`the field ${name} of ${v.type}`, n);
        return { code: v.target!.replace("$", `v.${snakeName(name)}${isCopy(ft) ? "" : ".clone()"}`), type: ft };
      }
    }
    const o = this.expr(n.expression);
    if (n.questionDotToken) {
      const inner = optOf(o.type);
      if (inner === undefined) return this.member(o, name, n);
      const m = this.member({ code: "v", type: inner }, name, n);
      // `a?.b` where b is itself optional: one Option (`and_then`), as JS's `undefined` is one.
      if (optOf(m.type) !== undefined) return { code: `${paren(o.code)}.${isCopy(inner) ? "" : "as_ref()."}and_then(|v| ${isCopy(m.type) || /\.clone\(\)$/.test(m.code) ? m.code : `${m.code}.clone()`})`, type: m.type };
      const own = isCopy(inner) || isCopy(m.type) || /\.clone\(\)$|\)$/.test(m.code) ? m.code : `${m.code}.clone()`;
      return { code: `${paren(o.code)}.${isCopy(inner) ? "" : "as_ref()."}map(|v| ${own})`, type: `Option<${m.type}>` };
    }
    return this.member(o, name, n);
  }

  member(o: Val, name: string, n: Node): Val {
    if (o.type === "JsMatch" && name === "index") return { code: `${paren(o.code.replace(/\.clone\(\)$/, ""))}.index`, type: "f64" };
    if (name === "length") {
      if (isStr(o.type)) {
        this.use("crate::js");
        return { code: `js::len(&${paren(o.code)})`, type: "f64" };
      }
      if (vecOf(o.type) !== undefined) {
        const held = o.code.match(/^([\w.]+)\.get\(\)$/);
        return { code: held ? `${held[1]}.with(|w| w.len() as f64)` : `(${paren(borrowed(o.code))}.len() as f64)`, type: "f64" };
      }
    }
    if (name === "size" && /^Hash(Map|Set)</.test(o.type)) return { code: `(${paren(o.code)}.len() as f64)`, type: "f64" };
    // What a `catch` caught: a reply's failure, its message.
    if (o.type === "Thrown" && name === "message") return { code: o.code, type: "SharedString" };
    const acc = this.scope.accessors?.(o.type)?.[name];
    if (acc) {
      const f = `${paren(o.code)}.${rustField(snakeName(name))}`;
      if (acc.kind === "fn" && acc.optional) return { code: `${f}.get()`, type: `Option<${fnType(acc.args, acc.ret)}>` };
      return acc.kind === "memo" ? { code: `${f}.get()`, type: jsType(acc.type) } : { code: `${f}.get()`, type: fnType(acc.args, acc.ret) };
    }
    const ft = this.scope.fields?.(o.type)?.[name];
    if (ft !== undefined) {
      const raw = this.scope.struct?.(o.type)?.[name];
      // A field of a name read as a clone (`item.clone()`): the field cloned, not the whole value.
      const cloned = o.code.match(/^([\w.]+)\.clone\(\)$/);
      const code = cloned ? `${cloned[1]}.${rustField(snakeName(name))}${isCopy(ft) ? "" : ".clone()"}` : `${paren(o.code)}.${rustField(snakeName(name))}`;
      // A number field of another type (`f32`, `usize`) reads as JS's number.
      if (raw && raw !== ft && isNum(raw) && ft === "f64") return { code: `(${code} as f64)`, type: ft };
      if (raw && raw !== ft && optOf(raw) && isNum(optOf(raw)!) && ft === "Option<f64>") return { code: `${code}.map(|v| v as f64)`, type: ft };
      return { code, type: ft };
    }
    this.todo(`.${name} of a ${o.type}`, n);
  }

  callExpr(n: import("typescript").CallExpression): Val {
    const callee = unwrap(n.expression);
    const args = n.arguments;
    if (ts.isPropertyAccessExpression(callee)) {
      const m = callee.name.text;
      const on = unwrap(callee.expression);
      if (ts.isIdentifier(on) && on.text === "Promise" && m === "resolve") {
        const v = args[0] ? this.expr(args[0]) : { code: "()", type: "()" };
        if (futureOf(v.type) !== undefined) return v;
        return { code: `std::future::ready(${v.code})`, type: `Future<${v.type}>` };
      }
      // The clipboard (nsh's `set_clipboard`): a future that fails as the browser's promise rejects.
      if (callee.getText() === "navigator.clipboard.writeText" && args.length === 1) {
        const v = this.expr(args[0]);
        return { code: `async move { match set_clipboard(${this.coerce(v, "SharedString")}.to_string()).await { ClipboardWrite::Failed => Err(()), _ => Ok(()) } }`, type: "Future<Result<(), ()>>" };
      }
      if (ts.isIdentifier(on) && on.text === "Math") {
        // `Math.max(0, ...xs)`: a fold over the spread's items.
        if ((m === "max" || m === "min") && args.some((a) => ts.isSpreadElement(a))) {
          let acc = m === "max" ? "f64::NEG_INFINITY" : "f64::INFINITY";
          for (const a of args) {
            if (ts.isSpreadElement(a)) {
              const v = this.expr(a.expression);
              if (vecOf(v.type) === undefined || !isNum(vecOf(v.type)!)) this.todo(`a spread of a ${v.type}`, a);
              acc = `${paren(v.code)}.iter().fold(${acc}, |a, x| a.${m}(${vecOf(v.type) === "f64" ? "*x" : "*x as f64"}))`;
            } else acc = `${paren(acc)}.${m}(${this.num(a)})`;
          }
          return { code: acc, type: "f64" };
        }
        const xs = args.map((a) => this.num(a));
        // A literal receiver is typed (`1.0_f64.min(..)`): Rust cannot tell a float literal's type.
        const recv = (x: string) => (/^-?\d+(\.\d+)?$/.test(x) ? `${x.includes(".") ? x : `${x}.0`}_f64` : x);
        // An argument needs no parentheses of its own (`.max(x as f64)`).
        const arg = (x: string) => {
          if (!x.startsWith("(")) return x;
          let d = 0;
          for (let i = 0; i < x.length; i++) {
            if (x[i] === "(") d++;
            else if (x[i] === ")" && --d === 0) return i === x.length - 1 ? x.slice(1, -1) : x;
          }
          return x;
        };
        if ((m === "max" || m === "min") && xs.length >= 2) return { code: xs.slice(1).reduce((acc, x) => `${paren(recv(acc))}.${m}(${arg(x)})`, xs[0]), type: "f64" };
        if (m === "round" && xs.length === 1) return { code: `(${xs[0]} + 0.5).floor()`, type: "f64" };
        if (["floor", "ceil", "abs", "trunc", "sqrt", "sign"].includes(m) && xs.length === 1) return { code: `${paren(xs[0])}.${m === "sign" ? "signum" : m}()`, type: "f64" };
        this.todo(`Math.${m}`, n);
      }
      // A function field of a struct of accessors (`layout.setPanel(x)`).
      const acc = (() => {
        try {
          const t = this.expr(callee.expression).type;
          return this.scope.accessors?.(t)?.[m];
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          return undefined;
        }
      })();
      if (acc?.kind === "fn" && acc.optional) return this.callOptionalFn(this.property(callee), args, n);
      if (acc?.kind === "fn") return this.callFn(this.property(callee), args, n);
      const o = this.expr(callee.expression);
      // A function field of a data struct (a labels struct's `count(n)`): called as it is.
      const ft = this.scope.fields?.(optOf(o.type) ?? o.type)?.[m];
      if (ft && fnOf(ft) && optOf(o.type) === undefined) return this.callFn(this.member(o, m, callee), args, n);
      if (callee.questionDotToken && o.type === "ElementRef") return this.method(o, m, args, n);
      // `xs?.map(..)`: the method on the value while there is one.
      const inner = callee.questionDotToken ? optOf(o.type) : undefined;
      if (inner !== undefined && inner !== "?") {
        const r = this.method({ code: "v", type: inner }, m, args, n);
        if (r.type === "()") return { code: `if let Some(v) = ${o.code} { ${r.code}; }`, type: "()" };
        return optOf(r.type) !== undefined ? { code: `${paren(o.code)}.and_then(|v| ${r.code})`, type: r.type } : { code: `${paren(o.code)}.map(|v| ${r.code})`, type: `Option<${r.type}>` };
      }
      return this.method(o, m, args, n);
    }
    if (ts.isIdentifier(callee)) {
      const f = callee.text;
      if (f === "String" && args.length === 1) {
        const v = this.expr(args[0]);
        return isStr(v.type) ? v : { code: `SharedString::from(${this.display(v)}.to_string())`, type: "SharedString" };
      }
      if (f === "Boolean" && args.length === 1) return { code: this.cond(args[0]), type: "bool" };
      if (f === "Number" && args.length === 1) {
        // `Number(text)`: its number, NaN where it is none (JS's; an empty text is 0).
        const v = this.expr(args[0]);
        if (v.type === "SharedString") return { code: `crate::js::number(&${v.code})`, type: "f64" };
        return { code: this.coerce(v, "f64"), type: "f64" };
      }
      if (f === "setTimeout" && args.length === 2) {
        const body = this.fnBody(args[0], {});
        const ms = this.index(args[1]);
        return { code: `set_timeout(std::time::Duration::from_millis(${/^\d+$/.test(ms) ? ms : `${ms} as u64`}), move || ${body})`, type: "Spawned<()>" };
      }
      if (f === "setInterval" && args.length === 2) {
        const body = this.fnBody(args[0], {});
        const ms = this.index(args[1]);
        return { code: `set_interval(std::time::Duration::from_millis(${/^\d+$/.test(ms) ? ms : `${ms} as u64`}), move || ${body})`, type: "Spawned<()>" };
      }
      if ((f === "clearTimeout" || f === "clearInterval") && args.length === 1) {
        const v = this.expr(args[0]);
        if (v.type === "Spawned<()>") return { code: `${v.code}.cancel()`, type: "()" };
        if (v.type === "Option<Spawned<()>>") return { code: `if let Some(t) = ${v.code} { t.cancel() }`, type: "()" };
        this.todo(`${f} of a ${v.type}`, n);
      }
      const lib = this.scope.libCall?.(f, args, this);
      if (lib) return lib;
      const v = this.lookup(f);
      if (v && fnOf(v.type)) return this.callFn({ code: v.read, type: v.type }, args, n);
      // `onX?.(a)` of an optional function (a context's): called while there is one.
      if (v && fnOf(optOf(v.type) ?? "")) return this.callOptionalFn({ code: v.read, type: v.type }, args, n);
      if (v?.kind === "fn") {
        const xs = args.map((a) => this.expr(a));
        return { code: `${v.read}(${xs.map((x) => (isCopy(x.type) ? x.code : x.code)).join(", ")})`, type: v.ret ?? "()" };
      }
      if (v?.kind === "callback") {
        const s = this.scope.call?.(f, args.map((a) => this.expr(a)));
        if (s) return { code: s, type: "()" };
      }
      if (v?.kind === "setter") return { code: this.setState(v, args, n), type: "()" };
      // A hook the pack maps to one value, called inside an expression (`useIsMobile() || sheet`).
      const pv = !v && /^use[A-Z]/.test(f) ? this.scope.hookValue?.(f, args.map((a) => a.getText())) : undefined;
      if (pv) return { code: pv.read, type: pv.type };
    }
    this.todo("a call", n);
  }

  method(o: Val, m: string, args: import("typescript").NodeArray<Expression>, n: Node): Val {
    const acc = this.scope.accessors?.(o.type)?.[m];
    if (acc?.kind === "fn" && acc.optional) return this.callOptionalFn({ code: `${paren(o.code)}.${rustField(snakeName(m))}.get()`, type: `Option<${fnType(acc.args, acc.ret)}>` }, args, n);
    if (acc?.kind === "fn") return this.callFn({ code: `${paren(o.code)}.${rustField(snakeName(m))}.get()`, type: fnType(acc.args, acc.ret) }, args, n);
    const fut = futureOf(o.type);
    if (fut !== undefined && (m === "then" || m === "catch" || m === "finally")) return this.then(o, fut, m, args, n);
    // A list or map held in a signal or memo: read in place (`xs.with(|w| ..)`), not cloned whole.
    const held = o.code.match(/^([\w.]+)\.get\(\)$/);
    if (held && /^(Vec|HashMap|HashSet)</.test(o.type)) {
      const r = this.method({ code: "w", type: o.type }, m, args, n);
      if (!/\bw\b/.test(r.code.replace(/\|w\|/g, ""))) return r;
      return { code: `${held[1]}.with(|w| ${r.code})`, type: r.type };
    }
    if (o.type === "ElementRef") {
      if (m === "focus" || m === "blur") return { code: `${o.code}.${m}()`, type: "()" };
      if (m === "scrollIntoView") {
        this.use("nsh_core::RevealOptions");
        return { code: `${o.code}.reveal(RevealOptions::default())`, type: "()" };
      }
      if (m === "select") return { code: `${o.code}.select_all()`, type: "()" };
      this.todo(`the DOM method ${m}`, n);
    }
    if (isStr(o.type)) {
      const s = paren(o.code);
      const xs = () => args.map((a) => this.expr(a));
      switch (m) {
        case "trim":
          return { code: `SharedString::from(${s}.trim().to_string())`, type: "SharedString" };
        case "toLowerCase":
          return { code: `SharedString::from(${s}.to_lowercase())`, type: "SharedString" };
        case "toUpperCase":
          return { code: `SharedString::from(${s}.to_uppercase())`, type: "SharedString" };
        case "toString":
          return o;
        case "startsWith":
        case "endsWith":
        case "includes": {
          const [a] = xs();
          const pat = a.lit !== undefined ? JSON.stringify(a.lit) : `&*${paren(this.coerce(a, "SharedString"))}`;
          return { code: `${s}.${m === "includes" ? "contains" : m === "startsWith" ? "starts_with" : "ends_with"}(${pat})`, type: "bool" };
        }
        case "indexOf":
        case "lastIndexOf": {
          const [a] = xs();
          if (!isStr(a.type)) this.todo(`${m} of a ${a.type}`, n);
          this.use("crate::js");
          const pat = a.lit !== undefined ? JSON.stringify(a.lit) : `&${paren(a.code)}`;
          return { code: `js::index_of(&${s}, ${pat}, ${m === "lastIndexOf"})`, type: "f64" };
        }
        case "matchAll": {
          const [a] = xs();
          if (a.type !== "Pattern/g") this.todo(`matchAll of a ${a.type}`, n);
          this.use("crate::js");
          this.use("crate::js::JsMatch");
          return { code: `js::match_all(&${s}, ${a.code})`, type: "Vec<JsMatch>" };
        }
        case "replace":
        case "replaceAll": {
          const [a, b] = xs();
          if (a.type.startsWith("Pattern") && (isStr(b.type))) {
            this.use("crate::js");
            return { code: `js::replace(&${s}, ${a.code}, &${paren(b.code)}, ${m === "replaceAll" || a.type === "Pattern/g"})`, type: "SharedString" };
          }
          if (isStr(a.type) && isStr(b.type)) {
            const pat = a.lit !== undefined ? JSON.stringify(a.lit) : `&*${paren(a.code)}`;
            const w = b.lit !== undefined ? JSON.stringify(b.lit) : `&*${paren(b.code)}`;
            return { code: `SharedString::from(${s}.${m === "replace" ? "replacen" : "replace"}(${pat}, ${w}${m === "replace" ? ", 1" : ""}))`, type: "SharedString" };
          }
          this.todo(`${m} of a ${a.type}`, n);
        }
        case "split": {
          const [a] = xs();
          if (!isStr(a.type)) this.todo(`split by a ${a.type}`, n);
          const pat = a.lit !== undefined ? JSON.stringify(a.lit) : `&*${paren(a.code)}`;
          return { code: `${s}.split(${pat}).map(|x| SharedString::from(x.to_string())).collect::<Vec<_>>()`, type: "Vec<SharedString>" };
        }
        case "slice":
        case "substring": {
          this.use("crate::js");
          const [a, b] = args;
          return { code: `js::slice(&${s}, ${this.num(a)}, ${b ? `Some(${this.num(b)})` : "None"})`, type: "SharedString" };
        }
      }
    }
    if (o.type.startsWith("Pattern") && m === "test" && args.length === 1) return { code: `${o.code.replace(/^&/, "")}.test(&${paren(this.coerce(this.expr(args[0]), "SharedString"))})`, type: "bool" };
    if (isNum(o.type)) {
      if (m === "toString" && !args.length) return { code: `SharedString::from(${paren(this.coerce(o, "f64"))}.to_string())`, type: "SharedString" };
      if (m === "toLocaleString") {
        this.use("crate::js");
        return { code: `js::locale_number(${this.coerce(o, "f64")})`, type: "SharedString" };
      }
      if (m === "toFixed" && args.length === 1) return { code: `SharedString::from(format!("{:.${this.index(args[0])}$}", ${this.coerce(o, "f64")}))`.replace(/\{:\.(\d+)\$\}/, "{:.$1}"), type: "SharedString" };
    }
    // A collection read as a clone (`xs.clone()`) where the method only borrows it: not cloned.
    if (/^(Vec|HashMap|HashSet)</.test(o.type) && /^[\w.]+\.clone\(\)$/.test(o.code) && !["concat"].includes(m)) o = { ...o, code: o.code.slice(0, -".clone()".length) };
    const map = o.type.match(/^HashMap<(.+?), (.+)>$/);
    if (map) {
      const v = paren(o.code);
      const key = () => this.coerce(this.expr(args[0]), map[1]);
      switch (m) {
        case "get":
          return { code: `${v}.get(&${paren(key())}).cloned()`, type: `Option<${map[2]}>` };
        case "has":
          return { code: `${v}.contains_key(&${paren(key())})`, type: "bool" };
        case "set":
          return { code: `${v}.insert(${key()}, ${this.exprAs(args[1], map[2]).code})`, type: "()" };
        case "delete":
          return { code: `${v}.remove(&${paren(key())}).is_some()`, type: "bool" };
      }
    }
    const set = o.type.match(/^HashSet<(.+)>$/);
    if (set) {
      const v = paren(o.code);
      const key = () => this.coerce(this.expr(args[0]), set[1]);
      switch (m) {
        case "has":
          return { code: `${v}.contains(&${paren(key())})`, type: "bool" };
        case "add":
          return { code: `${v}.insert(${key()})`, type: "()" };
        case "delete":
          return { code: `${v}.remove(&${paren(key())})`, type: "bool" };
      }
    }
    const item = vecOf(o.type);
    if (item !== undefined) {
      const v = paren(o.code);
      const lambda = (i: number) => {
        const f = args[i];
        if (!f || !(ts.isArrowFunction(f) || ts.isFunctionExpression(f))) this.todo(`a ${m} without a function`, n);
        const p = f.parameters[0];
        const pn = p && ts.isIdentifier(p.name) ? p.name.text : p ? "it" : "_";
        const names: Record<string, Name> = { [pn]: { read: isCopy(item) ? `*${rustName(pn)}` : `${rustName(pn)}.clone()`, type: item, kind: "value" } };
        // `({ id, name }) => ..`: the item's fields.
        if (p && !ts.isIdentifier(p.name)) for (const x of this.destructure(p.name, { code: `${rustName(pn)}`, type: item }, p)) names[x.name] = { read: isCopy(x.v.type) || /\.clone\(\)$|\)$/.test(x.v.code) ? x.v.code : `${x.v.code}.clone()`, type: x.v.type, kind: "value" };
        const body = this.within(names, () => this.lambdaBody(f));
        return { pn: pn === "_" ? "_" : rustName(pn), body };
      };
      switch (m) {
        case "forEach": {
          // `xs.forEach((x, i) => { .. })`: a for loop over the items (a `return` in it, the next
          // item's, is not taken).
          const f = args[0];
          if (!f || !(ts.isArrowFunction(f) || ts.isFunctionExpression(f)) || /\breturn\b/.test(f.body.getText())) this.todo("a forEach without a plain function", n);
          const [p, q] = f.parameters;
          const pn = p && ts.isIdentifier(p.name) ? p.name.text : "_";
          const qn = q && ts.isIdentifier(q.name) ? q.name.text : undefined;
          const names: Record<string, Name> = { [pn]: { read: isCopy(item) ? `*${rustName(pn)}` : `${rustName(pn)}.clone()`, type: item, kind: "value" } };
          if (qn) names[qn] = { read: `(${rustName(qn)} as f64)`, type: "f64", kind: "value" };
          const body = this.within(names, () => (ts.isBlock(f.body) ? this.block(f.body.statements) : `{ ${this.exprStmt(f.body as Expression)} }`));
          const head = qn ? `(${rustName(qn)}, ${pn === "_" ? "_" : rustName(pn)})` : pn === "_" ? "_" : rustName(pn);
          return { code: `for ${head} in ${v}.iter()${qn ? ".enumerate()" : ""} ${body}`, type: "()" };
        }
        case "includes": {
          const a = this.expr(args[0]);
          return { code: `${v}.contains(&${paren(this.coerce(a, item))})`, type: "bool" };
        }
        case "some":
        case "every": {
          const { pn, body } = lambda(0);
          return { code: `${v}.iter().${m === "some" ? "any" : "all"}(|${pn}| ${truthy(body)})`, type: "bool" };
        }
        case "filter": {
          // A type guard keeping the present items of a list of Options (`(x): x is string => x !==
          // null`): the items themselves, a list of what is in them.
          const g = args[0];
          const inner = optOf(item);
          if (inner !== undefined && g && (ts.isArrowFunction(g) || ts.isFunctionExpression(g)) && g.type && ts.isTypePredicateNode(g.type) && g.parameters.length === 1 && ts.isIdentifier(g.parameters[0].name)) {
            const pn0 = g.parameters[0].name.text;
            const b = ts.isBlock(g.body) ? undefined : g.body.getText().replace(/\s+/g, " ").trim();
            const present = b !== undefined && new RegExp(`^(${pn0} (!==|!=) (null|undefined)|(null|undefined) (!==|!=) ${pn0})$`).test(b);
            // A list written out (`[a, b, c].filter(..)`): an array, its items taken.
            if (present && /^\(?vec!\[/.test(v) && v.endsWith(v.startsWith("(") ? "])" : "]")) return { code: `${v.replace(/^(\(?)vec!\[/, "$1[")}.into_iter().flatten().collect::<Vec<_>>()`, type: `Vec<${inner}>` };
            if (present) return { code: `${v}.iter().flatten().cloned().collect::<Vec<_>>()`, type: `Vec<${inner}>` };
            const { pn, body } = lambda(0);
            return { code: `${v}.iter().filter(|${pn}| { let ${pn} = (*${pn}).clone(); ${truthy(body)} }).flatten().cloned().collect::<Vec<_>>()`, type: `Vec<${inner}>` };
          }
          const { pn, body } = lambda(0);
          return { code: `${v}.iter().filter(|${pn}| { let ${pn} = *${pn}; ${truthy(body)} }).cloned().collect::<Vec<_>>()`, type: o.type };
        }
        case "map": {
          const { pn, body } = lambda(0);
          return { code: `${v}.iter().map(|${pn}| ${body.code}).collect::<Vec<_>>()`, type: `Vec<${body.type}>` };
        }
        case "find": {
          const { pn, body } = lambda(0);
          return { code: `${v}.iter().find(|${pn}| { let ${pn} = *${pn}; ${truthy(body)} }).cloned()`, type: `Option<${item}>` };
        }
        case "findIndex": {
          const { pn, body } = lambda(0);
          return { code: `${v}.iter().position(|${pn}| ${truthy(body)}).map_or(-1.0, |i| i as f64)`, type: "f64" };
        }
        case "indexOf": {
          const a = this.expr(args[0]);
          return { code: `${v}.iter().position(|x| *x == ${this.coerce(a, item)}).map_or(-1.0, |i| i as f64)`, type: "f64" };
        }
        case "join": {
          if (!isStr(item)) this.todo(`join of ${item}`, n);
          const sep = args[0] ? this.expr(args[0]) : { code: "", type: "SharedString", lit: "," };
          return { code: `SharedString::from(${v}.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(${sep.lit !== undefined ? JSON.stringify(sep.lit) : `&${sep.code}`}))`, type: "SharedString" };
        }
        case "flatMap": {
          const { pn, body } = lambda(0);
          const inner = vecOf(body.type) ?? (optOf(body.type) !== undefined ? undefined : body.type);
          if (inner === undefined) this.todo(`a flatMap to a ${body.type}`, n);
          return { code: `${v}.iter().flat_map(|${pn}| ${vecOf(body.type) !== undefined ? body.code : `[${body.code}]`}).collect::<Vec<_>>()`, type: `Vec<${inner}>` };
        }
        case "reduce": {
          const f = args[0];
          if (!f || !(ts.isArrowFunction(f) || ts.isFunctionExpression(f)) || !args[1] || f.parameters.length < 2) this.todo("a reduce without a function and an initial value", n);
          const init = this.expr(args[1]);
          const t = init.type === "?" ? this.todo("a reduce of no type", n) : jsType(init.type);
          const [pa, px] = f.parameters.map((p) => (ts.isIdentifier(p.name) ? p.name.text : this.todo("a destructured parameter", p)));
          const body = this.within(
            { [pa]: { read: isCopy(t) ? rustName(pa) : `${rustName(pa)}.clone()`, type: t, kind: "value" }, [px]: { read: isCopy(item) ? `*${rustName(px)}` : `${rustName(px)}.clone()`, type: item, kind: "value" } },
            () => this.lambdaBody(f, t),
          );
          return { code: `${v}.iter().fold(${this.coerce(init, t)}, |${rustName(pa)}, ${rustName(px)}| ${body.code})`, type: t };
        }
        case "slice": {
          const [a, b] = args;
          // A negative index counts from the end, as JS's (`path.slice(0, -1)`).
          const neg = (x: Node | undefined) => !!x && ts.isPrefixUnaryExpression(unwrap(x)) && (unwrap(x) as ts.PrefixUnaryExpression).operator === ts.SyntaxKind.MinusToken;
          if (neg(a) || neg(b)) {
            this.use("crate::js");
            return { code: `js::slice_list(${/^w$/.test(v) ? v : `&${v}`}, ${a ? this.num(a) : "0.0"}, ${b ? `Some(${this.num(b)})` : "None"})`, type: o.type };
          }
          const from = a ? this.index(a) : "0";
          return { code: `${v}.iter().skip(${from}).take(${b ? `${this.index(b)}.saturating_sub(${from})` : "usize::MAX"}).cloned().collect::<Vec<_>>()`, type: o.type };
        }
        case "concat": {
          const xs = args.map((a) => this.expr(a));
          return { code: `${v}.iter().cloned()${xs.map((x) => (vecOf(x.type) === item ? `.chain(${paren(x.code)}.iter().cloned())` : `.chain([${this.coerce(x, item)}])`)).join("")}.collect::<Vec<_>>()`, type: o.type };
        }
        case "at": {
          const i = unwrap(args[0]);
          if (ts.isPrefixUnaryExpression(i) && i.operator === ts.SyntaxKind.MinusToken && ts.isNumericLiteral(i.operand)) {
            return { code: `${v}.iter().rev().nth(${Number(i.operand.text) - 1}).cloned()`, type: `Option<${item}>` };
          }
          return { code: `${v}.get(${this.index(args[0])}).cloned()`, type: `Option<${item}>` };
        }
      }
    }
    this.todo(`.${m}() of a ${o.type}`, n);
  }

  /** A promise's `then(ok, err)`, `catch(err)`, `finally(f)`: an async block awaiting it, then
   * running the callback for how it settled (a callback returning a promise is awaited too). */
  then(o: Val, t: string, m: string, args: import("typescript").NodeArray<Expression>, n: Node): Val {
    const res = t.match(/^Result<(.+), \(\)>$/);
    const call = (f: Expression | undefined, arg: Val | undefined): Val => {
      if (!f) return { code: "()", type: "()" };
      const u = unwrap(f);
      if (!(ts.isArrowFunction(u) || ts.isFunctionExpression(u))) this.todo("a then of no function", f);
      const p = u.parameters[0];
      const names: Record<string, Name> = {};
      if (p && ts.isIdentifier(p.name) && arg) names[p.name.text] = { read: isCopy(arg.type) ? "v" : "v.clone()", type: arg.type, kind: "value" };
      this.asyncDepth++;
      try {
        const v = this.within(names, () => (ts.isBlock(u.body) ? { code: this.fnBody(u, {}), type: "()" } : this.expr(u.body)));
        const ft = futureOf(v.type);
        return ft !== undefined ? { code: `${paren(v.code)}.await`, type: ft } : v;
      } finally {
        this.asyncDepth--;
      }
    };
    const ok = res ? { code: "v", type: res[1] } : { code: "v", type: t };
    const v = (code: string) => (/(?<![\w.])v\b/.test(code) ? "v" : "_");
    if (m === "finally") {
      const f = call(args[0], undefined);
      return { code: `async move { let v = ${paren(o.code)}.await; ${f.code}; v }`, type: o.type };
    }
    if (m === "catch") {
      if (!res) return o;
      const e = call(args[0], undefined);
      return { code: `async move { match ${paren(o.code)}.await { Ok(v) => Ok(v), Err(_) => { ${e.code}; Ok(Default::default()) } } }`, type: o.type };
    }
    const a = call(args[0], ok);
    if (res && args[1]) {
      const b = call(args[1], undefined);
      const rt = unify(a.type, b.type) ?? this.todo(`then's branches of ${a.type} and ${b.type}`, n);
      return { code: `async move { match ${paren(o.code)}.await { Ok(${v(a.code)}) => ${this.coerce(a, rt)}, Err(_) => ${this.coerce(b, rt)} } }`, type: `Future<${rt}>` };
    }
    if (res) {
      // No rejection handler: a failure passes on.
      const inner = a.type === "()" ? "()" : a.type;
      return { code: `async move { match ${paren(o.code)}.await { Ok(${v(a.code)}) => Ok(${a.code}), Err(e) => Err(e) } }`, type: `Future<Result<${inner}, ()>>` };
    }
    return { code: `async move { let ${v(a.code)} = ${paren(o.code)}.await; ${a.code} }`, type: `Future<${a.type}>` };
  }

  /** A call of a function value (`dyn Fn(A) -> R`): its arguments converted to its types. */
  callFn(f: Val, args: import("typescript").NodeArray<Expression>, n: Node): Val {
    const sig = fnOf(f.type);
    if (!sig) this.todo(`a call of a ${f.type}`, n);
    if (args.length > sig.args.length) this.todo("a call with more arguments than its function takes", n);
    const xs = sig.args.map((t, i) => (args[i] ? this.exprAs(args[i], t).code : optOf(t) !== undefined ? "None" : this.todo("a missing argument", n)));
    // An argument is a value on its own: `(i as f64)` without its parentheses.
    return { code: `(${f.code})(${xs.map(unparenArg).join(", ")})`, type: sig.ret };
  }

  /** A call of an optional function (`f?.(a)`): made while there is one; nothing (`None`) else. */
  callOptionalFn(f: Val, args: import("typescript").NodeArray<Expression>, n: Node): Val {
    const r = this.callFn({ code: "f", type: optOf(f.type)! }, args, n);
    if (r.type === "()") return { code: `if let Some(f) = ${f.code.replace(/^\((.*)\)$/s, "$1")} { ${r.code}; }`, type: "()" };
    return { code: `${paren(f.code)}.map(|f| ${r.code})`, type: `Option<${r.type}>` };
  }

  /** A function value where a stored function of `args → ret` is wanted (a struct of accessors'
   * field): an arrow function, a closure of the body, a state's setter, a callback prop. */
  fnValue(n: Node, args: string[], ret: string): string {
    const u = unwrap(n);
    const sig = `std::rc::Rc<${fnType(args, ret)}>`;
    if (ts.isArrowFunction(u) || ts.isFunctionExpression(u)) {
      const names: Record<string, Name> = {};
      const ps = u.parameters.map((p, i) => {
        if (!ts.isIdentifier(p.name)) this.todo("a destructured parameter", p);
        const t = args[i] ?? this.todo("a parameter the function type has not", p);
        names[p.name.text] = { read: isCopy(t) ? rustName(p.name.text) : `${rustName(p.name.text)}.clone()`, type: t, kind: "value" };
        return `${rustName(p.name.text)}: ${t}`;
      });
      // Parameters the arrow function leaves out are still the function type's.
      for (let i = ps.length; i < args.length; i++) ps.push(`_: ${args[i]}`);
      const body = this.within(names, () => (ret === "()" ? this.fnBody(u, {}) : `{ ${this.lambdaBody(u, ret).code} }`));
      return `stored(std::rc::Rc::new(move |${ps.join(", ")}| ${body}) as ${sig})`;
    }
    if (ts.isIdentifier(u)) {
      const v = this.lookup(u.text);
      const ps = args.map((t, i) => `a${i}: ${t}`);
      const as = args.map((_, i) => `a${i}`);
      if (v?.kind === "setter" && args.length === 1) return `stored(std::rc::Rc::new(move |a0: ${args[0]}| ${v.target}.set(${this.coerce({ code: "a0", type: args[0] }, v.type)})) as ${sig})`;
      // A closure of the body: stored as it is (its parameters are the function type's).
      if (v?.kind === "fn") return `stored(std::rc::Rc::new(${v.read}) as ${sig})`;
      if (v?.kind === "callback") {
        const call = this.scope.call?.(u.text, args.map((t, i) => ({ code: `a${i}`, type: t })));
        if (call && ret === "()") return `stored(std::rc::Rc::new(move |${ps.join(", ")}| ${call}) as ${sig})`;
      }
      if (v && fnOf(v.type)) return v.read.replace(/\.get\(\)$/, "");
    }
    this.todo("a function value of another form", n);
  }

  /** Inside an async function (`await` is `.await`), and inside a `try` there (`?`). */
  asyncDepth = 0;
  tryDepth = 0;
  /** The error types a `try`'s awaits fail with (`()`, a reply's message `SharedString`). */
  tryErrors = new Set<string>();

  /** `onX(a, b)` or `onX?.(a, b)` of a callback prop, awaited: the event with a reply. */
  awaitedCall(e: Node): Val | undefined {
    const c = unwrap(e);
    if (!ts.isCallExpression(c) || !ts.isIdentifier(unwrap(c.expression))) return undefined;
    const f = (unwrap(c.expression) as import("typescript").Identifier).text;
    if (this.lookup(f)?.kind !== "callback" || !this.scope.awaitCall) return undefined;
    return this.scope.awaitCall(f, c.arguments.map((a) => this.expr(a))) ?? this.todo("an awaited callback of this form", e);
  }

  /** `setX(v)` or `setX((prev) => f(prev))`. */
  setState(v: Name, args: import("typescript").NodeArray<Expression>, n: Node): string {
    const a = args[0];
    if (!a) this.todo("a setter without a value", n);
    const sig = v.target!;
    const au = unwrap(a);
    if (ts.isArrowFunction(au) || ts.isFunctionExpression(au)) {
      const p = au.parameters[0];
      const pn = p && ts.isIdentifier(p.name) ? p.name.text : "_prev";
      const body = this.within({ [pn]: { read: isCopy(v.type) ? rustName(pn) : `${rustName(pn)}.clone()`, type: v.type, kind: "value" } }, () => {
        if (ts.isBlock(au.body)) this.todo("a setter's block body", au);
        return this.expr(au.body);
      });
      return `{ let ${rustName(pn)} = ${sig}.get_untracked(); ${sig}.set(${this.coerce(body, v.type)}) }`;
    }
    return `${sig}.set(${this.exprAs(a, v.type).code})`;
  }

  /** A callback's body as a value (a list method's, a reducer's): an expression, or a block whose
   * `return`s give its value (the last one its tail). */
  lambdaBody(f: import("typescript").ArrowFunction | import("typescript").FunctionExpression, want?: string): Val {
    if (!ts.isBlock(f.body)) return want ? this.exprAs(f.body, want) : this.expr(f.body);
    const stmts = f.body.statements;
    const last = stmts[stmts.length - 1];
    if (!last || !ts.isReturnStatement(last) || !last.expression) this.todo("a callback body that does not end in a return", f);
    const saved = this.ret;
    const seen: string[] = [];
    this.ret = { kind: "value", type: want, seen };
    try {
      return this.within({}, () => {
        const head = stmts.slice(0, -1).map((x) => this.stmt(x));
        const tail = want ? this.exprAs(last.expression!, want) : this.expr(last.expression!);
        let t = tail.type;
        for (const x of seen) t = unify(t, x) ?? this.todo(`returns of types ${t} and ${x}`, f);
        return { code: head.length ? `{ ${head.join(" ")} ${this.coerce(tail, t)} }` : tail.code, type: t };
      });
    } finally {
      this.ret = saved;
    }
  }

  /** A TS type annotation (a parameter's, a local's) as Rust: the simple ones (`tsTypeToRust`), and
   * the module's data structs and enums by name (`session: TerminalSession`, `by: SortBy`), in
   * Options and lists (`readonly ViewerFile[]`, `ImageMark | undefined`), literal unions as the
   * module's enum of them. */
  typeOf(text: string): string | undefined {
    let t = text.trim().replace(/^readonly\s+/, "");
    while (/^\(.*\)$/.test(t) && !/^\([^()]*\)\s*=>/.test(t)) t = t.slice(1, -1).trim();
    const simple = tsTypeToRust(t);
    if (simple) return simple;
    const members = splitTop(t, "|").map((m) => m.trim());
    if (members.length > 1) {
      const absent = members.filter((m) => m === "undefined" || m === "null");
      const rest = members.filter((m) => !absent.includes(m));
      if (absent.length && rest.length) {
        const inner = this.typeOf(rest.join(" | "));
        return inner ? (optOf(inner) !== undefined ? inner : `Option<${inner}>`) : undefined;
      }
      if (rest.every((m) => /^"[^"]*"$/.test(m))) return this.scope.enumOfLiterals?.(rest.map((m) => m.slice(1, -1)));
      // A union of numbers (`by: 1 | -1`): a number.
      if (rest.every((m) => /^-?\d+(\.\d+)?$/.test(m))) return "f64";
      return undefined;
    }
    const arr = t.match(/^(?:readonly\s+)?(.+)\[\]$/) ?? t.match(/^(?:Readonly)?Array<(.+)>$/);
    if (arr) {
      const inner = this.typeOf(arr[1]);
      return inner ? `Vec<${inner}>` : undefined;
    }
    if (/^[A-Z]\w*$/.test(t)) {
      const e = this.scope.enumOf?.(t);
      if (e) return e;
      if (this.scope.struct?.(t) !== undefined) return t;
    }
    return undefined;
  }

  /** An arrow function as a value: a closure. */
  closure(f: import("typescript").ArrowFunction | import("typescript").FunctionExpression): Val {
    const names: Record<string, Name> = {};
    const ps: string[] = [];
    for (const p of f.parameters) {
      if (!ts.isIdentifier(p.name)) this.todo("a destructured parameter", p);
      const t = p.type ? this.typeOf(p.type.getText()) : undefined;
      if (!t) this.todo("a parameter of no simple type", p);
      names[p.name.text] = { read: isCopy(t) ? rustName(p.name.text) : `${rustName(p.name.text)}.clone()`, type: t, kind: "value" };
      ps.push(`${rustName(p.name.text)}: ${t}`);
    }
    // An async function: its body a task (nsh's `spawn`), which ends with the component.
    if (f.modifiers?.some((m) => m.kind === ts.SyntaxKind.AsyncKeyword)) {
      this.asyncDepth++;
      try {
        return { code: `move |${ps.join(", ")}| { spawn(async move ${this.fnBody(f, names)}); }`, type: "Fn" };
      } finally {
        this.asyncDepth--;
      }
    }
    // A function that gives a value (`(n) => n <= size`, a block ending in `return x`): its value.
    const last = ts.isBlock(f.body) ? f.body.statements[f.body.statements.length - 1] : undefined;
    const valued = !ts.isBlock(f.body) || (last && ts.isReturnStatement(last) && last.expression);
    if (valued) {
      const v = this.within(names, () => {
        const saved = this.ret;
        this.ret = { kind: "void" };
        try {
          return this.lambdaBody(f);
        } catch (e) {
          if (!(e instanceof Todo) || ts.isBlock(f.body)) throw e;
          return undefined;
        } finally {
          this.ret = saved;
        }
      });
      if (v && v.type !== "()" && v.type !== "?") return { code: `move |${ps.join(", ")}| ${ts.isBlock(f.body) ? v.code : v.code}`, type: "Fn", ret: v.type };
    }
    const body = this.fnBody(f, names);
    return { code: `move |${ps.join(", ")}| ${body}`, type: "Fn" };
  }

  /** A function's body as a Rust block (statements) or expression. */
  fnBody(f: Node, names: Record<string, Name>): string {
    f = unwrap(f);
    if (!(ts.isArrowFunction(f) || ts.isFunctionExpression(f))) {
      const v = this.expr(f);
      const fn = ts.isIdentifier(f) ? this.lookup(f.text) : undefined;
      if (fn?.kind === "fn") return `${fn.read}()`;
      this.todo(`a ${v.type} called as a function`, f);
    }
    return this.within(names, () => {
      const saved = this.ret;
      this.ret = { kind: "void" };
      try {
        if (ts.isBlock(f.body)) return this.body(f.body.statements);
        const v = this.expr(f.body);
        return v.type === "()" ? `{ ${v.code}; }` : `{ ${v.code}; }`;
      } finally {
        this.ret = saved;
      }
    });
  }

  /** The names a destructuring binds from `src` (`{ a, b: c, d: { e } }`, `[x, y]`), each with
   * the code reading it from `src` and its type. A default (`{ a = 1 }`) applies to an Option. */
  destructure(b: import("typescript").BindingName, src: Val, at: Node): { name: string; v: Val }[] {
    if (ts.isIdentifier(b)) return [{ name: b.text, v: src }];
    const out: { name: string; v: Val }[] = [];
    if (ts.isObjectBindingPattern(b)) {
      for (const el of b.elements) {
        if (el.dotDotDotToken) this.todo("a rest element", el);
        const key = el.propertyName ? (ts.isIdentifier(el.propertyName) || ts.isStringLiteral(el.propertyName) ? el.propertyName.text : undefined) : ts.isIdentifier(el.name) ? el.name.text : undefined;
        if (!key) this.todo("a computed key", el);
        let v = this.member(src, key, el);
        if (el.initializer) {
          const inner = optOf(v.type);
          if (inner === undefined) this.todo("a default of a value that is always there", el);
          const d = this.exprAs(el.initializer, inner);
          v = { code: `${paren(v.code)}.unwrap_or_else(|| ${d.code})`, type: inner };
        }
        out.push(...this.destructure(el.name, v, at));
      }
      return out;
    }
    const tuple = src.type.match(/^\((.*)\)$/)?.[1]?.split(/,\s*/);
    b.elements.forEach((el, i) => {
      if (ts.isOmittedExpression(el)) return;
      if (el.dotDotDotToken) this.todo("a rest element", el);
      const item = vecOf(src.type);
      const v: Val = tuple ? { code: `${paren(src.code)}.${i}`, type: tuple[i] } : item !== undefined ? { code: `${paren(src.code)}.get(${i}).cloned()`, type: `Option<${item}>` } : this.todo(`an array pattern on a ${src.type}`, at);
      out.push(...this.destructure(el.name, v, at));
    });
    return out;
  }

  // Statements ---------------------------------------------------------------

  /** A block of statements as `{ .. }`. */
  block(stmts: readonly Statement[]): string {
    return this.within({}, () => `{ ${stmts.map((s) => this.stmt(s)).join(" ")} }`);
  }

  /** A function's body: a block without a needless `return;` at its end. */
  body(stmts: readonly Statement[]): string {
    return this.block(stmts).replace(/(;|\}) return; \}$/, "$1 }");
  }

  stmt(s: Statement): string {
    if (ts.isBlock(s)) return this.block(s.statements);
    if (ts.isEmptyStatement(s)) return "";
    if (ts.isVariableStatement(s)) {
      const isConst = !!(s.declarationList.flags & ts.NodeFlags.Const);
      return s.declarationList.declarations
        .map((d) => {
          if (!d.initializer) this.todo("a declaration without a value", d);
          if (!ts.isIdentifier(d.name)) {
            // `const { a, b } = x`: x once, then each name from it.
            const src = this.expr(d.initializer);
            const tmp = `d${this.frames.length}`;
            const parts = this.destructure(d.name, { code: tmp, type: src.type }, d);
            return [
              `let ${tmp} = ${src.code};`,
              ...parts.map((x) => {
                const id = rustName(x.name);
                this.declare(x.name, { read: isCopy(x.v.type) ? id : `${id}.clone()`, type: x.v.type, kind: isConst ? "value" : "mutable", target: id });
                return `let ${isConst ? "" : "mut "}${id}: ${x.v.type} = ${x.v.code};`;
              }),
            ].join(" ");
          }
          const name = d.name.text;
          const t = d.type ? this.typeOf(d.type.getText()) : undefined;
          const v = t ? this.exprAs(d.initializer, t) : this.expr(d.initializer);
          const ty = t ?? (v.type === "?" ? undefined : v.type);
          if (!ty) this.todo("a declaration of no type", d);
          const code = this.coerce(v, ty);
          const id = rustName(name);
          if (ty === "Fn") {
            this.declare(name, { read: id, type: "Fn", kind: "fn", ret: "()" });
            return `let ${id} = ${code};`;
          }
          // A string a loop builds (`d += ..`): a `String` it appends to, not a text made again each time.
          if (!isConst && ty === "SharedString") {
            let body: Node | undefined = d.parent;
            while (body && !ts.isFunctionLike(body) && !ts.isSourceFile(body)) body = body.parent;
            if (body && new RegExp(`(^|[^\\w.])${name}\\s*\\+=`).test(body.getText())) {
              this.declare(name, { read: `${id}.clone()`, type: "String", kind: "mutable", target: id });
              return `let mut ${id}: String = ${code}.to_string();`;
            }
          }
          // A `const` array pushed to below (`const rest: string[] = []; .. rest.push(x)`): mutable in Rust.
          const scopeText = s.parent?.getText() ?? "";
          const grows = isConst && vecOf(ty) !== undefined && new RegExp(`(?<![\\w.])${name}\\.(push|pop|shift|unshift|splice)\\(`).test(scopeText);
          const mutable = !isConst || grows;
          // A task handle (a timer) is moved where it is used (its cleanup), never cloned.
          this.declare(name, { read: isCopy(ty) || ty.startsWith("Spawned") ? id : `${id}.clone()`, type: ty, kind: mutable ? "mutable" : "value", target: id });
          return `let ${mutable ? "mut " : ""}${id}${ty.startsWith("Spawned") ? "" : `: ${ty}`} = ${code};`;
        })
        .join(" ");
    }
    if (ts.isIfStatement(s)) {
      const nw = this.narrowing(s.expression);
      if (nw) {
        const a = this.within({ [nw.name]: nw.as }, () => this.branch(s.thenStatement));
        const b = s.elseStatement ? ` else ${this.branch(s.elseStatement)}` : "";
        return `if ${letSome(nw, a)} ${a}${b}`;
      }
      const c = this.cond(s.expression);
      const a = this.branch(s.thenStatement);
      const b = s.elseStatement ? ` else ${ts.isIfStatement(s.elseStatement) ? this.stmt(s.elseStatement) : this.branch(s.elseStatement)}` : "";
      return `if ${c} ${a}${b}`;
    }
    if (ts.isReturnStatement(s)) return this.returnStmt(s);
    if (ts.isTryStatement(s)) {
      // In a task: the try block an async block whose fallible awaits end it (`?`); the catch runs
      // on a failure, the finally after either.
      if (!this.asyncDepth) this.todo("a try outside an async function", s);
      const savedErrors = this.tryErrors;
      this.tryErrors = new Set();
      this.tryDepth++;
      let body: string;
      let errors: Set<string>;
      try {
        body = this.block(s.tryBlock.statements);
      } finally {
        this.tryDepth--;
        errors = this.tryErrors;
        this.tryErrors = savedErrors;
      }
      if (errors.size > 1) this.todo("a try awaiting failures of two kinds", s);
      const err = [...errors][0] ?? "()";
      // What was thrown, where the catch reads it: a reply's message (`reason.message`).
      const cv = s.catchClause?.variableDeclaration && ts.isIdentifier(s.catchClause.variableDeclaration.name) ? s.catchClause.variableDeclaration.name.text : undefined;
      const reads = cv !== undefined && new RegExp(`\\b${cv}\\b`).test(s.catchClause!.block.getText());
      if (reads && err !== "SharedString") this.todo("a catch that reads what was thrown", s);
      const tried = `let tried: Result<(), ${err}> = async { ${body.replace(/^\{ /, "").replace(/ \}$/, "")} Ok(()) }.await;`;
      const caught = !s.catchClause ? "" : reads ? ` if let Err(${rustName(cv!)}) = tried ${this.within({ [cv!]: { read: `${rustName(cv!)}.clone()`, type: "Thrown", kind: "value" } }, () => this.block(s.catchClause!.block.statements))}` : ` if tried.is_err() ${this.block(s.catchClause.block.statements)}`;
      const fin = s.finallyBlock ? ` ${this.block(s.finallyBlock.statements)}` : "";
      return `{ ${tried}${caught}${fin} }`;
    }
    if (ts.isForOfStatement(s)) return this.forOf(s);
    if (ts.isForInStatement(s)) {
      // `for (const k in record)`: its keys.
      const o = this.expr(s.expression);
      const map = o.type.match(/^HashMap<(.+?), (.+)>$/);
      if (!map || !ts.isVariableDeclarationList(s.initializer) || !ts.isIdentifier(s.initializer.declarations[0].name)) this.todo(`a for-in over a ${o.type}`, s);
      const k = s.initializer.declarations[0].name.text;
      return `for ${rustName(k)} in ${paren(o.code)}.keys().cloned() ${this.within({ [k]: { read: `${rustName(k)}.clone()`, type: map[1], kind: "value" } }, () => this.branch(s.statement))}`;
    }
    if (ts.isWhileStatement(s)) return `while ${this.cond(s.expression)} ${this.branch(s.statement)}`;
    if (ts.isForStatement(s)) return this.forStmt(s);
    if (ts.isBreakStatement(s) && !s.label) return "break;";
    if (ts.isContinueStatement(s) && !s.label) return "continue;";
    if (ts.isExpressionStatement(s)) return this.exprStmt(s.expression);
    this.todo(`statement ${ts.SyntaxKind[s.kind]}`, s);
  }

  /** `for (const x of xs)` over a Vec (its items cloned as they are read), a Map's entries, a Set's
   * items; a destructured item (`const [k, v]`, `const { id }`) binds its parts. */
  forOf(s: import("typescript").ForOfStatement): string {
    if (s.awaitModifier) this.todo("a for await", s);
    const init = s.initializer;
    if (!ts.isVariableDeclarationList(init) || init.declarations.length !== 1) this.todo("a for-of without a declaration", s);
    const o = this.expr(s.expression);
    const map = o.type.match(/^HashMap<(.+?), (.+)>$/);
    if (map) this.todo("a Map iterated in insertion order", s);
    const item = vecOf(o.type) ?? o.type.match(/^HashSet<(.+)>$/)?.[1];
    if (item === undefined) this.todo(`a for-of over a ${o.type}`, s);
    if (o.type.startsWith("HashSet")) this.todo("a Set iterated in insertion order", s);
    const b = init.declarations[0].name;
    const names: Record<string, Name> = {};
    let head = "x";
    if (ts.isIdentifier(b)) {
      head = rustName(b.text);
      names[b.text] = { read: isCopy(item) ? `*${head}` : `${head}.clone()`, type: item, kind: "value" };
    } else for (const x of this.destructure(b, { code: "x", type: item }, s)) names[x.name] = { read: isCopy(x.v.type) || /\)$/.test(x.v.code) ? x.v.code : `${x.v.code}.clone()`, type: x.v.type, kind: "value" };
    const src = /^[\w.]+\.clone\(\)$/.test(o.code) ? o.code.slice(0, -".clone()".length) : paren(o.code);
    return `for ${head} in ${src}.iter() ${this.within(names, () => this.branch(s.statement))}`;
  }

  /** `xs.forEach((x, i) => { .. })` as a statement: a `for` over the items (cloned as they are
   * read), its index an `f64`; a `return` in the callback goes on to the next item. */
  forEach(list: Expression, f: Expression, at: Node): string {
    const fn = unwrap(f);
    if (!(ts.isArrowFunction(fn) || ts.isFunctionExpression(fn))) this.todo("a forEach of no function", at);
    if (fn.modifiers?.some((m) => m.kind === ts.SyntaxKind.AsyncKeyword)) this.todo("an async forEach", at);
    const o = this.expr(list);
    const item = vecOf(o.type);
    if (item === undefined) this.todo(`a forEach over a ${o.type}`, at);
    const [p, pi] = fn.parameters;
    const names: Record<string, Name> = {};
    let head = "_";
    if (p && ts.isIdentifier(p.name)) {
      head = rustName(p.name.text);
      names[p.name.text] = { read: isCopy(item) ? `*${head}` : `${head}.clone()`, type: item, kind: "value" };
    } else if (p) {
      head = "x";
      for (const x of this.destructure(p.name, { code: "x", type: item }, p)) names[x.name] = { read: isCopy(x.v.type) || /\)$/.test(x.v.code) ? x.v.code : `${x.v.code}.clone()`, type: x.v.type, kind: "value" };
    }
    let ix = "";
    if (pi && ts.isIdentifier(pi.name)) {
      ix = rustName(pi.name.text);
      names[pi.name.text] = { read: `(${ix} as f64)`, type: "f64", kind: "value" };
    }
    const src = /^[\w.]+\.clone\(\)$/.test(o.code) ? o.code.slice(0, -".clone()".length) : paren(o.code);
    const saved = this.ret;
    this.ret = { kind: "continue" };
    try {
      const body = this.within(names, () => (ts.isBlock(fn.body) ? this.block(fn.body.statements) : `{ ${this.exprStmt(fn.body as Expression)} }`));
      // A list held in a signal or memo is read in place (`xs.with(|w| ..)`), not cloned whole.
      const held = o.code.match(/^([\w.]+)\.get\(\)$/);
      const from = held ? "w" : src;
      const loop = ix ? `for (${ix}, ${head}) in ${from}.iter().enumerate() ${body}` : `for ${head} in ${from}.iter() ${body}`;
      return held ? `${held[1]}.with(|w| ${loop});` : loop;
    } finally {
      this.ret = saved;
    }
  }

  /** `for (let i = a; c; i++) body`: the variable, then a loop that steps it before each pass but
   * the first, so a `continue` in the body steps it as JS's does. */
  forStmt(s: import("typescript").ForStatement): string {
    const init = s.initializer;
    const d = init && ts.isVariableDeclarationList(init) && init.declarations.length === 1 ? init.declarations[0] : undefined;
    if (!d || !ts.isIdentifier(d.name) || !d.initializer) this.todo("a for without one declaration", s);
    const id = rustName(d.name.text);
    const v = this.expr(d.initializer);
    return this.within({}, () => {
      this.declare((d.name as import("typescript").Identifier).text, { read: id, type: v.type, kind: "mutable", target: id });
      const c = s.condition ? this.cond(s.condition) : "true";
      const step = s.incrementor ? this.exprStmt(s.incrementor) : "";
      const first = `first_${id}`;
      return `{ let mut ${id}: ${v.type} = ${v.code}; let mut ${first} = true; loop { if !${first} { ${step} } ${first} = false; let go_${id}: bool = ${c}; if !go_${id} { break; } ${this.branch(s.statement)} } }`;
    });
  }

  branch(s: Statement): string {
    return ts.isBlock(s) ? this.block(s.statements) : `{ ${this.stmt(s)} }`;
  }

  returnStmt(s: import("typescript").ReturnStatement): string {
    const e = s.expression ? unwrap(s.expression) : undefined;
    if (this.ret.kind === "continue") {
      if (e) this.todo("a forEach callback returning a value", s);
      return "continue;";
    }
    if (this.ret.kind === "build") return this.ret.f(e as Expression | undefined, this);
    if (this.ret.kind === "effect") {
      if (!e) return "return;";
      // The cleanup an effect returns: run before it runs again and when it goes.
      if (ts.isArrowFunction(e) || ts.isFunctionExpression(e)) return `cleanup(move || ${this.fnBody(e, {})}); return;`;
      this.todo("an effect returning something other than a cleanup", s);
    }
    if (this.ret.kind === "value") {
      if (!e) this.todo("a return without a value", s);
      if (this.ret.type) return `return ${this.exprAs(e, this.ret.type).code};`;
      const v = this.expr(e);
      this.ret.seen?.push(v.type);
      return `return ${v.code};`;
    }
    if (e) {
      const v = this.expr(e);
      if (v.type !== "()") this.todo("a value returned from a handler", s);
      return `${v.code}; return;`;
    }
    return "return;";
  }

  exprStmt(e: Expression): string {
    e = unwrap(e) as Expression;
    const S = ts.SyntaxKind;
    if (ts.isBinaryExpression(e) && [S.EqualsToken, S.PlusEqualsToken, S.MinusEqualsToken].includes(e.operatorToken.kind)) {
      const l = unwrap(e.left);
      // `ref.current = v`: the cell's value.
      if (ts.isPropertyAccessExpression(l) && l.name.text === "current" && ts.isIdentifier(unwrap(l.expression))) {
        const r = this.lookup((unwrap(l.expression) as import("typescript").Identifier).text);
        if (r?.kind === "stored") {
          if (e.operatorToken.kind !== S.EqualsToken) {
            const v = this.num(e.right);
            return `${r.read}.set(${r.read}.get() ${e.operatorToken.kind === S.PlusEqualsToken ? "+" : "-"} ${this.coerce({ code: v, type: "f64" }, r.type)});`;
          }
          return `${r.read}.set(${this.coerce(this.expr(e.right), r.type)});`;
        }
      }
      if (ts.isIdentifier(l)) {
        const v = this.lookup(l.text);
        if (v?.kind === "mutable") {
          if (v.type === "String" && e.operatorToken.kind === S.PlusEqualsToken) {
            const r = this.expr(e.right);
            const f = r.code.match(/^SharedString::from\((format!\([\s\S]*\))\)$/)?.[1];
            return `${v.target}.push_str(&${f ?? (isStr(r.type) ? paren(r.code) : `${this.display(r)}.to_string()`)});`;
          }
          if (v.type === "String" && e.operatorToken.kind === S.EqualsToken) return `${v.target} = ${this.exprAs(e.right, "SharedString").code}.to_string();`;
          if (e.operatorToken.kind !== S.EqualsToken) return `${v.target} ${e.operatorToken.kind === S.PlusEqualsToken ? "+" : "-"}= ${this.coerce(this.expr(e.right), v.type)};`;
          return `${v.target} = ${this.exprAs(e.right, v.type).code};`;
        }
      }
      this.todo("an assignment", e);
    }
    if ((ts.isPostfixUnaryExpression(e) || ts.isPrefixUnaryExpression(e)) && (e.operator === S.PlusPlusToken || e.operator === S.MinusMinusToken)) {
      const l = unwrap(e.operand);
      const op = e.operator === S.PlusPlusToken ? "+" : "-";
      if (ts.isIdentifier(l)) {
        const v = this.lookup(l.text);
        if (v?.kind === "mutable") return `${v.target} ${op}= 1${v.type === "f64" ? ".0" : ""};`;
      }
      if (ts.isPropertyAccessExpression(l) && l.name.text === "current" && ts.isIdentifier(unwrap(l.expression))) {
        const r = this.lookup((unwrap(l.expression) as import("typescript").Identifier).text);
        if (r?.kind === "stored") return `${r.read}.set(${r.read}.get() ${op} 1${r.type === "f64" ? ".0" : ""});`;
      }
      this.todo("an increment", e);
    }
    // `cond && f()`: a call under a condition.
    if (ts.isBinaryExpression(e) && e.operatorToken.kind === S.AmpersandAmpersandToken) return `if ${this.cond(e.left)} { ${this.exprStmt(e.right)} }`;
    if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && ts.isIdentifier(unwrap(e.expression.expression))) {
      const on = (unwrap(e.expression.expression) as import("typescript").Identifier).text;
      const m = e.expression.name.text;
      const v = this.lookup(on);
      // `parts.push(<X/>)`: a row of a list of elements a render builds.
      if (v?.kind === "elements" && m === "push" && this.scope.push) return e.arguments.map((a) => this.scope.push!(on, a, this)).join(" ");
      // `xs.push(x)` on a local list.
      const item = v?.kind === "mutable" ? vecOf(v.type) : undefined;
      if (item !== undefined && m === "push") return e.arguments.map((a) => (ts.isSpreadElement(a) ? `${v!.target}.extend(${this.exprAs(a.expression, v!.type).code});` : `${v!.target}.push(${this.exprAs(a, item).code});`)).join(" ");
    }
    // `xs.forEach((x, i) => { .. })`: a loop over the items, a return going on to the next.
    // (One without a return is the list method's, which reads a held list in place.)
    if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && e.expression.name.text === "forEach" && e.arguments.length === 1 && /\breturn\b/.test(e.arguments[0].getText())) return this.forEach(e.expression.expression, e.arguments[0], e);
    // `ref.current?.focus()`: only while the element is there (an ElementRef is a no-op without one).
    const v = this.expr(e);
    // A promise not awaited: it runs as a task of its own.
    if (futureOf(v.type) !== undefined && !(ts.isAwaitExpression(e))) return `spawn(${v.code});`;
    return `${v.code};`;
  }
}

/** The names an early return's guard leaves narrowed below it (`if (!x) return` or
 * `if (!x || y) return`: x is there after it, TS's narrowing). */
export function guardNarrows(text: string): string[] {
  const e = parse(text);
  const out: string[] = [];
  const visit = (n: Node) => {
    n = unwrap(n);
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.BarBarToken) {
      visit(n.left);
      visit(n.right);
      return;
    }
    if (ts.isPrefixUnaryExpression(n) && n.operator === ts.SyntaxKind.ExclamationToken && ts.isIdentifier(unwrap(n.operand))) out.push((unwrap(n.operand) as import("typescript").Identifier).text);
    if (ts.isBinaryExpression(n) && [ts.SyntaxKind.EqualsEqualsEqualsToken, ts.SyntaxKind.EqualsEqualsToken].includes(n.operatorToken.kind)) {
      const r = unwrap(n.right);
      const l = unwrap(n.left);
      if ((r.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(r) && r.text === "undefined")) && ts.isIdentifier(l)) out.push(l.text);
    }
  };
  visit(e);
  return out;
}

/** The names a condition holds present where it is true (`x`, `x !== undefined`, `x && y.z`). */
export function truthNarrows(text: string): string[] {
  const out: string[] = [];
  const visit = (n: Node) => {
    n = unwrap(n);
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) {
      visit(n.left);
      visit(n.right);
      return;
    }
    if (ts.isIdentifier(n)) out.push(n.text);
    if (ts.isBinaryExpression(n) && [ts.SyntaxKind.ExclamationEqualsEqualsToken, ts.SyntaxKind.ExclamationEqualsToken].includes(n.operatorToken.kind)) {
      const r = unwrap(n.right);
      const l = unwrap(n.left);
      if ((r.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(r) && r.text === "undefined")) && ts.isIdentifier(l)) out.push(l.text);
    }
  };
  visit(parse(text));
  return out;
}

/** A name read where a guard above has returned without it: its value (an Option's, which is there;
 * `unwrap_or_default` keeps a binding that runs a last time as the guard flips from panicking). */
export function narrowed(v: Name, constant?: (t: string) => boolean): Name {
  const inner = optOf(v.type);
  if (inner === undefined || inner === "?" || v.kind === "setter" || v.kind === "callback" || v.kind === "fn") return v;
  // A struct of accessors (a context's value: made once, it does not change) has no default.
  if (constant?.(inner)) return { read: `${paren(v.read)}.unwrap()`, type: inner, kind: "value" };
  return { read: `${paren(v.read)}.unwrap_or_default()`, type: inner, kind: "value", enumName: v.enumName };
}

/** Rust's name for a JS one. */
export function rustName(n: string): string {
  const s = snakeName(n);
  if (/^(self|super|crate)$/.test(s)) return `${s}_`;
  return /^(as|async|await|break|const|continue|crate|dyn|else|enum|extern|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|static|struct|super|trait|true|type|unsafe|use|where|while|yield|box)$/.test(s) ? `r#${s}` : s;
}

/** A struct field's Rust name (a keyword raw). */
export function rustField(f: string): string {
  return /^(as|async|await|break|const|continue|crate|dyn|else|enum|extern|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|static|struct|super|trait|true|type|unsafe|use|where|while|yield|box)$/.test(f) ? `r#${f}` : f;
}

export function snakeName(n: string): string {
  return n.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
}

/** `text` split at `sep` outside brackets, parentheses, braces and strings. */
export function splitTop(text: string, sep: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let quote = "";
  let cur = "";
  for (const ch of text) {
    if (quote) {
      if (ch === quote) quote = "";
    } else if (ch === '"' || ch === "'" || ch === "`") quote = ch;
    else if ("([{<".includes(ch)) depth++;
    else if (")]}>".includes(ch)) depth--;
    else if (ch === sep && depth === 0) {
      out.push(cur);
      cur = "";
      continue;
    }
    cur += ch;
  }
  out.push(cur);
  return out;
}

/** A simple TS type annotation as Rust (numbers as `f64`). */
export function tsTypeToRust(t: string): string | undefined {
  t = t.trim();
  if (t === "number") return "f64";
  if (t === "string") return "SharedString";
  if (t === "boolean") return "bool";
  const opt = t.match(/^(.+?)\s*\|\s*(undefined|null)$/);
  if (opt) {
    const inner = tsTypeToRust(opt[1]);
    return inner ? `Option<${inner}>` : undefined;
  }
  const arr = t.match(/^(.+)\[\]$/);
  if (arr) {
    const inner = tsTypeToRust(arr[1]);
    return inner ? `Vec<${inner}>` : undefined;
  }
  return undefined;
}

/** JS's numbers in a Rust type: `number` is `f64`, whatever the field's own (a hint's `usize`). */
export function jsType(rust: string): string {
  if (isNum(rust)) return "f64";
  const o = optOf(rust);
  if (o !== undefined && isNum(o)) return "Option<f64>";
  const v = vecOf(rust);
  if (v !== undefined && isNum(v)) return "Vec<f64>";
  // A list of nodes is their text.
  if (rust === "Vec<AnyElement>" || rust === "Option<Vec<AnyElement>>") return rust.replace("AnyElement", "SharedString");
  return rust;
}

/** What a future (`Future<T>`, a promise) gives, if the type is one. */
export function futureOf(t: string): string | undefined {
  return t.match(/^Future<(.*)>$/)?.[1] ?? t.match(/^impl Future<Output = (.*)>$/)?.[1];
}

/** A value's JS truthiness. */
export function truthy(v: Val): string {
  if (v.type === "bool") return v.code;
  if (isNum(v.type)) return `${paren(v.code)} != 0.0`;
  if (isStr(v.type)) return `!${paren(v.code)}.is_empty()`;
  const inner = optOf(v.type);
  if (inner === "bool") return `${paren(v.code)} == Some(true)`;
  if (inner !== undefined && isStr(inner)) return `${paren(v.code)}.as_ref().is_some_and(|v| !v.is_empty())`;
  if (inner !== undefined && isNum(inner)) return `${paren(v.code)}.is_some_and(|v| v != 0.0)`;
  if (inner !== undefined) return `${paren(v.code)}.is_some()`;
  if (v.type === "?") return "false";
  if (v.type === "ElementRef") return "true";
  if (v.type === "Children") return `!${paren(v.code)}.is_empty()`;
  if (v.type === "crate::node::Node" || v.type === "crate::node::Content") return `${paren(v.code)}.is_some()`;
  if (optOf(v.type) === "crate::node::Content") return `${paren(v.code)}.as_ref().is_some_and(|c| c.is_some())`;
  if (vecOf(v.type) !== undefined || v.type === "Fn") return "true";
  throw new Todo(`the truthiness of a ${v.type}`, v.code);
}

function unify(a: string, b: string): string | undefined {
  if (a === b) return a;
  if (a === "Vec<?>" && vecOf(b) !== undefined) return b;
  if (b === "Vec<?>" && vecOf(a) !== undefined) return a;
  if (isNum(a) && isNum(b)) return "f64";
  if (a === "?") return optOf(b) !== undefined ? b : `Option<${b}>`;
  if (b === "?") return optOf(a) !== undefined ? a : `Option<${a}>`;
  if (optOf(a) === b) return a;
  if (optOf(b) === a) return b;
  if (isStr(a) && isStr(b)) return "SharedString";
  return undefined;
}

function num(text: string): string {
  const n = Number(text.replace(/_/g, ""));
  return Number.isInteger(n) ? `${n}.0` : String(n);
}

function esc(s: string): string {
  return s.replace(/\{/g, "{{").replace(/\}/g, "}}");
}

export function paren(code: string): string {
  return /^[\w.:]+(\(\))?$/.test(code) || /^[\w.:]+\([^()]*\)$/.test(code) || /^[\w:]+(\(\))?(\.\w+(\(\))?)+$/.test(code) ? code : `(${code})`;
}

/** An `if`'s test of a narrowed name: `let Some(x) = ..`, or `...is_some()` where the branch does
 * not read it. */
function letSome(nw: { id: string; code: string }, branch: string): string {
  return new RegExp(`(?<![\\w.])${nw.id}\\b`).test(branch) || nw.code.includes(" && ") ? `let Some(${nw.id}) = ${nw.code}` : `${paren(nw.code)}.is_some()`;
}

function not(c: string): string {
  if (/^!\(.*\)$/.test(c) && balanced(c.slice(2, -1))) return c.slice(2, -1);
  // `!x.is_empty()` (a truthy list, text or children): `x.is_empty()`.
  if (/^![\w.:()]+\.is_empty\(\)$/.test(c) && balanced(c.slice(1))) return c.slice(1);
  return /^[\w.:()]+$/.test(c) && balanced(c) ? `!${c}` : `!(${c})`;
}

function balanced(s: string): boolean {
  let d = 0;
  for (const ch of s) {
    if (ch === "(") d++;
    if (ch === ")" && --d < 0) return false;
  }
  return d === 0;
}

/** `(x as f64)` as a call's argument: without its parentheses. */
export function unparenArg(code: string): string {
  if (!/^\(.*\)$/s.test(code)) return code;
  let d = 0;
  for (let i = 0; i < code.length; i++) {
    if (code[i] === "(") d++;
    if (code[i] === ")" && --d === 0 && i < code.length - 1) return code;
  }
  return code.slice(1, -1);
}

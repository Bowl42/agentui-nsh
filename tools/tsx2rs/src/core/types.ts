// TS types → proposed Rust types. Each type that has no sound mapping keeps
// a reason (`unresolved`), so the back end can emit `todo!()` for it and the
// report can count why.
import type { RustType } from "./ir.ts";
import { ts } from "./ts.ts";

type Type = import("typescript").Type;
type Checker = import("typescript").TypeChecker;

export const pascal = (s: string) =>
  s
    .replace(/(^|[-_\s/.:]+)([a-zA-Z0-9])/g, (_, __, c: string) => c.toUpperCase())
    .replace(/[^A-Za-z0-9]/g, "")
    .replace(/^(\d)/, "N$1") || "Empty";

export const snake = (s: string) =>
  s
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/[-\s.]+/g, "_")
    .toLowerCase();

/** Rust's keywords, which a field or variant must not be. */
const keywords = new Set("as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self static struct super trait true type unsafe use where while yield box".split(" "));
/** `self`, `Self`, `super` and `crate` cannot be raw identifiers: they take a trailing `_`. */
export const rustIdent = (s: string) => (/^(self|Self|super|crate)$/.test(s) ? `${s}_` : keywords.has(s) ? `r#${s}` : s);

const f32Hint = /(size|width|height|gap|offset|opacity|radius|inset|padding|margin|scale|x|y|top|left|right|bottom|px)$/i;
const usizeHint = /(index|count|length|rows|columns|lines|max|min|limit|page|level|depth|step)$/i;

function isDomDeclared(type: Type): boolean {
  const decl = (type.aliasSymbol ?? type.getSymbol())?.declarations?.[0];
  const file = decl?.getSourceFile().fileName ?? "";
  return /lib\.dom(\.iterable)?\.d\.ts$/.test(file);
}

/** Whether the type is declared in a declaration file (a library's), not the project's sources. */
function fromLibrary(type: Type): boolean {
  const decl = (type.aliasSymbol ?? type.getSymbol())?.declarations?.[0];
  return !!decl?.getSourceFile().isDeclarationFile;
}

function declaredIn(type: Type): string {
  const decl = (type.aliasSymbol ?? type.getSymbol())?.declarations?.[0];
  return decl?.getSourceFile().fileName ?? "";
}

function isReactNode(checker: Checker, type: Type): boolean {
  const name = type.aliasSymbol?.name ?? type.getSymbol()?.name ?? "";
  const text = checker.typeToString(type);
  return (
    ["ReactNode", "ReactElement", "Element", "JSX.Element", "ReactPortal"].includes(name) ||
    /^(React\.)?(ReactNode|ReactElement|JSX\.Element)\b/.test(text)
  ) && /react|nsh/.test(declaredIn(type) || "react");
}

export interface MapContext {
  checker: Checker;
  /** A name for types that need one (enums from literal unions): the prop's. */
  hint: string;
  depth?: number;
  /** Where the type is written (a prop's or a field's type), for a union's written order. */
  node?: import("typescript").TypeNode;
}

/** A symbol's written type, where it has one (a property's, a parameter's, an alias's). */
export function writtenType(sym: import("typescript").Symbol | undefined): import("typescript").TypeNode | undefined {
  const d = sym?.declarations?.[0] as { type?: import("typescript").TypeNode } | undefined;
  return d && d.type && ts.isTypeNode(d.type) ? d.type : undefined;
}

/**
 * A string-literal union's members in the order they are written: the union's alias first,
 * else where the prop or field writes it, through aliases, parentheses and `keyof typeof x`
 * (the object's keys in order). TypeScript orders a union's members by when each literal type
 * was made, which depends on what else the program checked first, so an enum's variants (and
 * its `#[default]`) must not come from it. Members no source orders follow, sorted.
 */
export function writtenOrder(checker: Checker, parts: Type[], union: Type | undefined, node: import("typescript").TypeNode | undefined): Type[] {
  const order: string[] = [];
  const walk = (n: import("typescript").Node | undefined, depth: number): void => {
    if (!n || depth > 8) return;
    if (ts.isUnionTypeNode(n)) return n.types.forEach((t) => walk(t, depth + 1));
    if (ts.isParenthesizedTypeNode(n)) return walk(n.type, depth + 1);
    if (ts.isLiteralTypeNode(n) && ts.isStringLiteral(n.literal)) {
      order.push(n.literal.text);
      return;
    }
    if (ts.isTypeReferenceNode(n)) {
      let s = checker.getSymbolAtLocation(n.typeName);
      if (s && s.flags & ts.SymbolFlags.Alias) s = checker.getAliasedSymbol(s);
      const d = s?.declarations?.find(ts.isTypeAliasDeclaration);
      if (d) return walk(d.type, depth + 1);
    }
    if (ts.isTypeOperatorNode(n) && n.operator === ts.SyntaxKind.KeyOfKeyword) {
      for (const p of checker.getTypeFromTypeNode(n.type).getProperties()) order.push(p.name);
      return;
    }
  };
  const aliasDecl = union?.aliasSymbol?.declarations?.find(ts.isTypeAliasDeclaration);
  walk(aliasDecl?.type, 0);
  if (!order.length) walk(node, 0);
  const value = (t: Type) => (t as import("typescript").StringLiteralType).value;
  const rank = (t: Type) => {
    const i = order.indexOf(value(t));
    return i < 0 ? Number.MAX_SAFE_INTEGER : i;
  };
  return [...parts].sort((a, b) => rank(a) - rank(b) || (value(a) < value(b) ? -1 : value(a) > value(b) ? 1 : 0));
}

/** The Rust type for `type`. */
export function rustType(type: Type, ctx: MapContext): RustType {
  const { checker } = ctx;
  const depth = ctx.depth ?? 0;
  const sub = (t: Type, hint = ctx.hint) => rustType(t, { checker, hint, depth: depth + 1 });
  const text = checker.typeToString(type);
  if (depth > 6) return { rust: "()", unresolved: `too deep: ${text}` };
  const f = type.flags;
  if (f & (ts.TypeFlags.Any | ts.TypeFlags.Unknown)) return { rust: "()", unresolved: `${text}: no type to map` };
  if (f & ts.TypeFlags.Never) return { rust: "!", unresolved: "never" };
  if (f & (ts.TypeFlags.Void | ts.TypeFlags.Undefined | ts.TypeFlags.Null)) return { rust: "()" };
  if (f & ts.TypeFlags.BooleanLike) return { rust: "bool" };
  if (f & ts.TypeFlags.TypeParameter) return { rust: text };
  if (f & ts.TypeFlags.StringLike && !(f & ts.TypeFlags.Union)) {
    return { rust: "SharedString" };
  }
  if (f & ts.TypeFlags.NumberLike && !(f & ts.TypeFlags.Union)) {
    if (usizeHint.test(ctx.hint)) return { rust: "usize" };
    if (f32Hint.test(ctx.hint)) return { rust: "f32" };
    return { rust: "f64" };
  }
  if (isReactNode(checker, type)) return { rust: ctx.hint === "children" ? "Children" : "AnyElement" };
  if (type.isUnion()) {
    const parts = type.types;
    const nullish = parts.filter((t) => t.flags & (ts.TypeFlags.Undefined | ts.TypeFlags.Null | ts.TypeFlags.Void));
    const rest = parts.filter((t) => !nullish.includes(t));
    // `boolean` is `true | false`.
    if (rest.length && rest.every((t) => t.flags & ts.TypeFlags.BooleanLiteral)) {
      return nullish.length ? { rust: "Option<bool>" } : { rust: "bool" };
    }
    if (nullish.length && rest.length) {
      const inner = rest.length === 1 ? sub(rest[0]) : rustUnion(rest, ctx, sub, type);
      return { ...inner, rust: `Option<${inner.rust}>` };
    }
    return rustUnion(rest, ctx, sub, type);
  }
  if (type.isStringLiteral()) return { rust: "SharedString", unresolved: undefined };
  if (type.isNumberLiteral()) return { rust: "f64" };
  if (isDomDeclared(type)) return { rust: "()", unresolved: `DOM type ${text}` };
  if (/^(React\.)?CSSProperties$/.test(text)) return { rust: "()", unresolved: "inline CSS style object" };
  if (/^(React\.)?(Ref|RefObject|RefCallback|ForwardedRef|MutableRefObject)</.test(text)) return { rust: "ElementRef" };
  if (/^Date$/.test(text)) return { rust: "()", unresolved: "Date: choose a time type" };
  const calls = type.getCallSignatures();
  if (calls.length) {
    const sig = calls[0];
    const params = sig.getParameters().map((p) => {
      const pt = checker.getTypeOfSymbol(p);
      if (isDomDeclared(pt) || /Event</.test(checker.typeToString(pt))) return { rust: "()", unresolved: `DOM event ${checker.typeToString(pt)}`, name: p.name };
      return { ...sub(pt, p.name), name: p.name };
    });
    const ret = checker.getReturnTypeOfSignature(sig);
    if (isReactNode(checker, ret)) {
      return { rust: `Renderer<${params.map((p) => p.rust).join(", ") || "()"}>`, unresolved: firstReason(params) };
    }
    const r = sub(ret);
    const domEvent = params.find((p) => p.unresolved?.startsWith("DOM event"));
    const kept = params.filter((p) => !p.unresolved?.startsWith("DOM event"));
    return {
      rust: `Callback<(${kept.map((p) => p.rust).join(", ")}${kept.length === 1 ? "," : ""}), ${r.rust}>`,
      // A callback returning a promise is one the component awaits: an event with a reply
      //.
      unresolved: firstReason([...kept, r.unresolved?.startsWith("a Promise") ? { rust: r.rust } : r]),
      ...(domEvent ? {} : {}),
    };
  }
  if (checker.isTupleType(type)) {
    const items = checker.getTypeArguments(type as import("typescript").TypeReference).map((t) => sub(t));
    return { rust: `(${items.map((i) => i.rust).join(", ")})`, unresolved: firstReason(items) };
  }
  if (checker.isArrayType(type)) {
    const item = sub(checker.getTypeArguments(type as import("typescript").TypeReference)[0]);
    return { rust: `Vec<${item.rust}>`, unresolved: item.unresolved, defines: item.defines, ...(item.nested ? { nested: item.nested } : {}) };
  }
  const sym = type.getSymbol()?.name;
  if (sym === "Promise") {
    const arg = checker.getTypeArguments(type as import("typescript").TypeReference)[0];
    const inner = arg ? sub(arg) : { rust: "()" };
    return { rust: `impl Future<Output = ${inner.rust}>`, unresolved: "a Promise: an async fn or a spawned task" };
  }
  if (sym === "Map" || sym === "Set") {
    const args = checker.getTypeArguments(type as import("typescript").TypeReference).map((t) => sub(t));
    return { rust: sym === "Map" ? `HashMap<${args.map((a) => a.rust).join(", ")}>` : `HashSet<${args[0]?.rust}>`, unresolved: firstReason(args) };
  }
  const index = type.getStringIndexType();
  if (index && type.getProperties().length === 0) {
    const v = sub(index);
    return { rust: `HashMap<SharedString, ${v.rust}>`, unresolved: v.unresolved };
  }
  if (f & (ts.TypeFlags.Object | ts.TypeFlags.Intersection)) {
    const name = type.aliasSymbol?.name ?? (sym && sym !== "__type" && sym !== "__object" ? sym : undefined);
    const file = declaredIn(type);
    const libUtility = /typescript\/lib\/lib\./.test(file);
    if (sym === "ReadonlySet" || sym === "Set") {
      const arg = checker.getTypeArguments(type as import("typescript").TypeReference)[0];
      return { rust: `HashSet<${arg ? sub(arg).rust : "()"}>` };
    }
    if (sym === "ReadonlyMap") {
      const args = checker.getTypeArguments(type as import("typescript").TypeReference).map((t) => sub(t));
      return { rust: `HashMap<${args.map((a) => a.rust).join(", ")}>`, unresolved: firstReason(args) };
    }
    if (sym === "Iterable" || sym === "ReadonlyArray" || sym === "ArrayLike") {
      const arg = checker.getTypeArguments(type as import("typescript").TypeReference)[0];
      const item = arg ? sub(arg) : { rust: "()" };
      return { rust: `Vec<${item.rust}>`, unresolved: item.unresolved };
    }
    if ((/node_modules/.test(file) || fromLibrary(type)) && !libUtility) return { rust: name ?? "()", unresolved: `library type ${text}` };
    const props = type.getProperties();
    if (!props.length) return { rust: "()" };
    // `Partial<Labels>`: named after what it wraps.
    const wrapped = libUtility ? type.aliasTypeArguments?.[0] : undefined;
    const wrappedName = wrapped ? (wrapped.aliasSymbol?.name ?? wrapped.getSymbol()?.name) : undefined;
    const structName = libUtility ? `${name ?? ""}${wrappedName && wrappedName !== "__type" ? wrappedName : pascal(ctx.hint)}` : (name ?? pascal(ctx.hint));
    // Its members' own types (an enum a field is) follow it, for code that reads the fields.
    const nested: NonNullable<RustType["defines"]> = [];
    const members = props.slice(0, 40).map((p) => {
      const pt = checker.getTypeOfSymbol(p);
      const m = rustType(pt, { checker, hint: p.name, depth: depth + 1, node: writtenType(p) });
      for (const d of [...(m.defines ?? []), ...(m.nested ?? [])]) if (!nested.some((x) => x.name === d.name)) nested.push(d);
      // A node in data (`status?: React.ReactNode`): text or a node (crate::node::Content; rules.md
      // 11.1, "Typed parameters").
      // Its `children` too (a field, not the component's own children).
      return `${rustIdent(snake(p.name))}: ${/^(Option<)?(AnyElement|Children)>?$/.test(m.rust) ? "Option<crate::node::Content>" : m.rust}`;
    });
    const more = nested.filter((d) => d.name !== structName);
    return { rust: structName, defines: [{ kind: "struct", name: structName, members }], ...(more.length ? { nested: more } : {}) };
  }
  return { rust: "()", unresolved: `unmapped ${text}` };
}

function firstReason(xs: { unresolved?: string }[]): string | undefined {
  return xs.find((x) => x.unresolved)?.unresolved;
}

/** A union without null: string literals become an enum; anything else is unresolved. */
function rustUnion(parts: Type[], ctx: MapContext, sub: (t: Type) => RustType, union?: Type): RustType {
  if (parts.length === 1) return sub(parts[0]);
  if (parts.every((t) => t.isStringLiteral())) {
    parts = writtenOrder(ctx.checker, parts, union, ctx.node);
    const name = pascal(ctx.hint);
    const members = parts.map((t) => pascal((t as import("typescript").StringLiteralType).value));
    return { rust: name, defines: [{ kind: "enum", name, members, literals: parts.map((t) => (t as import("typescript").StringLiteralType).value) }] };
  }
  if (parts.every((t) => t.isNumberLiteral())) return { rust: "f64" };
  const strLits = parts.filter((t) => t.isStringLiteral());
  if (strLits.length && parts.some((t) => t.flags & ts.TypeFlags.String)) return { rust: "SharedString" };
  const nodeish = parts.filter((t) => isReactNode(ctx.checker, t));
  if (nodeish.length) return { rust: "AnyElement", unresolved: `element union ${parts.map((t) => ctx.checker.typeToString(t)).join(" | ")}` };
  return dataEnum(parts, ctx, sub);
}

/**
 * A union of different kinds → an enum with a variant per member: a
 * discriminated union by its tag (`{ kind: "rect" } | { kind: "path" }` →
 * `Rect(..) | Path(..)`), named types by name, primitives by kind.
 */
function dataEnum(parts: Type[], ctx: MapContext, sub: (t: Type, hint?: string) => RustType): RustType {
  const { checker } = ctx;
  const name = pascal(ctx.hint);
  const objects = parts.filter((t) => t.flags & ts.TypeFlags.Object && !t.getCallSignatures().length);
  let tag: string | undefined;
  if (objects.length === parts.length && objects.length > 1) {
    const first = objects[0].getProperties().map((p) => p.name);
    tag = first.find((k) =>
      objects.every((o) => {
        const p = o.getProperty(k);
        return p && checker.getTypeOfSymbol(p).isStringLiteral();
      }),
    );
  }
  const used = new Set<string>();
  const members: string[] = [];
  const reasons: string[] = [];
  parts.forEach((t, i) => {
    let variant: string;
    let payload: RustType;
    if (tag) {
      const lit = checker.getTypeOfSymbol(t.getProperty(tag)!) as import("typescript").StringLiteralType;
      variant = pascal(lit.value);
      payload = sub(t, `${ctx.hint}-${lit.value}`);
    } else if (t.flags & ts.TypeFlags.StringLike) {
      variant = t.isStringLiteral() ? pascal(t.value) : "Text";
      payload = t.isStringLiteral() ? { rust: "" } : { rust: "SharedString" };
    } else if (t.flags & ts.TypeFlags.NumberLike) {
      variant = "Number";
      payload = { rust: "f64" };
    } else if (t.flags & ts.TypeFlags.BooleanLike) {
      variant = t.flags & ts.TypeFlags.BooleanLiteral ? pascal(checker.typeToString(t)) : "Bool";
      payload = t.flags & ts.TypeFlags.BooleanLiteral ? { rust: "" } : { rust: "bool" };
    } else if (t.getCallSignatures().length) {
      variant = "Callback";
      payload = sub(t);
    } else {
      const n = t.aliasSymbol?.name ?? t.getSymbol()?.name;
      variant = n && !n.startsWith("__") ? pascal(n) : `Variant${i + 1}`;
      payload = sub(t, n && !n.startsWith("__") ? n : `${ctx.hint}-${i + 1}`);
    }
    while (used.has(variant)) variant += "_";
    used.add(variant);
    members.push(payload.rust ? `${variant}(${payload.rust})` : variant);
    if (payload.unresolved) reasons.push(payload.unresolved);
  });
  return { rust: name, defines: [{ kind: "enum", name, members }], unresolved: reasons[0] };
}

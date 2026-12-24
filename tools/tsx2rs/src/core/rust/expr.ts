// TS expressions (kept as text in the IR) → Rust. A small, total translator:
// what it knows becomes Rust, anything else a `Todo` the caller turns into
// `todo!()` with the TS source beside it.
import { ts } from "../ts.ts";

type Node = import("typescript").Node;

export class Todo extends Error {
  ts: string;
  constructor(what: string, text: string) {
    super(what);
    this.ts = text;
  }
}

export interface Scope {
  /** A prop by its TS name → how it reads: its Rust field and kind. */
  prop(name: string): { field: string; kind: "value" | "option" | "bool" | "enum"; enumName?: string } | undefined;
  /** A local of the body: its Rust form (`variant()`). */
  local?(name: string): string | undefined;
  /** An enum the expression compares a prop with: `orientation === "vertical"` → `Enum::Vertical`. */
  variant?(enumName: string, literal: string): string | undefined;
  /** A condition this translator does not know, by the typed one (stmt.ts), or a Todo. */
  fallback?(text: string): string;
}

export function parseExpr(text: string): import("typescript").Expression {
  const sf = ts.createSourceFile("x.tsx", `(${text})`, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const st = sf.statements[0];
  if (!st || !ts.isExpressionStatement(st)) throw new Todo("not an expression", text);
  let e = st.expression;
  while (ts.isParenthesizedExpression(e)) e = e.expression;
  return e;
}

/** A condition (`a && !b`, `x === "y"`) as a Rust `bool` expression read inside a binding. */
export function cond(text: string, scope: Scope): string {
  try {
    return boolOf(parseExpr(text), scope, text);
  } catch (e) {
    if (e instanceof Todo && scope.fallback) return scope.fallback(text);
    throw e;
  }
}

function unwrap(e: Node): Node {
  while (ts.isParenthesizedExpression(e) || ts.isNonNullExpression(e) || ts.isAsExpression(e)) e = e.expression;
  return e;
}

function boolOf(n: Node, scope: Scope, src: string): string {
  n = unwrap(n);
  if (ts.isPrefixUnaryExpression(n) && n.operator === ts.SyntaxKind.ExclamationToken) {
    const inner = boolOf(n.operand, scope, src);
    return /^[\w.:()]+$/.test(inner) ? `!${inner}` : `!(${inner})`;
  }
  if (ts.isBinaryExpression(n)) {
    const op = n.operatorToken.kind;
    if (op === ts.SyntaxKind.AmpersandAmpersandToken || op === ts.SyntaxKind.BarBarToken) {
      // An `||` under an `&&` keeps its parentheses (`a && (b || c)`).
      const side = (x: Node) => {
        const u = unwrap(x);
        const b = boolOf(x, scope, src);
        return op === ts.SyntaxKind.AmpersandAmpersandToken && ts.isBinaryExpression(u) && u.operatorToken.kind === ts.SyntaxKind.BarBarToken ? `(${b})` : b;
      };
      return `${side(n.left)} ${op === ts.SyntaxKind.AmpersandAmpersandToken ? "&&" : "||"} ${side(n.right)}`;
    }
    if ([ts.SyntaxKind.EqualsEqualsEqualsToken, ts.SyntaxKind.ExclamationEqualsEqualsToken, ts.SyntaxKind.EqualsEqualsToken, ts.SyntaxKind.ExclamationEqualsToken].includes(op)) {
      const neg = op === ts.SyntaxKind.ExclamationEqualsEqualsToken || op === ts.SyntaxKind.ExclamationEqualsToken;
      const l = unwrap(n.left);
      const r = unwrap(n.right);
      if (ts.isIdentifier(l) && (ts.isStringLiteral(r) || r.kind === ts.SyntaxKind.UndefinedKeyword || r.kind === ts.SyntaxKind.NullKeyword || (ts.isIdentifier(r) && r.text === "undefined"))) {
        const p = scope.prop(l.text);
        if (p && ts.isStringLiteral(r) && p.enumName) {
          const v = scope.variant?.(p.enumName, r.text);
          if (v) return `${p.field}.get() ${neg ? "!=" : "=="} ${p.kind === "option" ? `Some(${v})` : v}`;
        }
        if (p && !ts.isStringLiteral(r)) return `${p.field}.get().${neg ? "is_some" : "is_none"}()`;
      }
    }
  }
  if (ts.isIdentifier(n)) {
    // A local of the body shadows a prop of the same name (`sheet: sheetProp`, then `const sheet`).
    const l = scope.local?.(n.text);
    if (l) return l;
    const p = scope.prop(n.text);
    if (p?.kind === "bool") return `${p.field}.get()`;
    if (p?.kind === "option") return `${p.field}.get().is_some()`;
  }
  throw new Todo("condition", src);
}

/** A literal (string, number, boolean) as Rust, or undefined. */
export function literal(text: string): { rust: string; kind: "string" | "number" | "bool" } | undefined {
  let e: Node;
  try {
    e = unwrap(parseExpr(text));
  } catch {
    return undefined;
  }
  if (ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e)) return { rust: JSON.stringify(e.text), kind: "string" };
  if (ts.isNumericLiteral(e)) return { rust: e.text.includes(".") ? e.text : `${e.text}.0`, kind: "number" };
  if (e.kind === ts.SyntaxKind.TrueKeyword) return { rust: "true", kind: "bool" };
  if (e.kind === ts.SyntaxKind.FalseKeyword) return { rust: "false", kind: "bool" };
  return undefined;
}

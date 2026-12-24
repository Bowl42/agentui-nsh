// Counts the constructs a project uses, with the type checker: imports,
// hooks, React APIs, JSX, DOM APIs, language features, class strings and
// CSS-only constructs. Generic: it runs on the React input and on an nsh TSX
// answer key alike (there, "imported" counts nsh's signal/effect/View).
import { domCategories, looksLikeClasses } from "./react.ts";
import { moduleCategory, type Pack } from "./pack.ts";
import type { Project, SourceFile } from "./program.ts";
import { ts } from "./ts.ts";

type Node = import("typescript").Node;

export type Counts = Record<string, number>;

export interface FileInventory {
  file: string;
  lines: number;
  counts: Record<string, Counts>;
}

export interface Inventory {
  files: FileInventory[];
  totals: Record<string, Counts>;
  /** Class strings found, with their file, for class reporting. */
  classStrings: { file: string; value: string; dynamic: boolean }[];
}

const domIndex = new Map<string, string>();
for (const [cat, { names }] of Object.entries(domCategories)) for (const n of names) domIndex.set(n, cat);

const arrayMethods = new Set(["map", "filter", "reduce", "reduceRight", "find", "findIndex", "findLast", "findLastIndex", "some", "every", "forEach", "flatMap", "flat", "slice", "splice", "sort", "toSorted", "includes", "indexOf", "lastIndexOf", "join", "concat", "at", "push", "pop", "shift", "unshift", "reverse", "toReversed", "fill", "entries", "keys", "values"]);
const stringMethods = new Set(["split", "trim", "trimStart", "trimEnd", "replace", "replaceAll", "startsWith", "endsWith", "toLowerCase", "toUpperCase", "padStart", "padEnd", "match", "matchAll", "search", "localeCompare", "normalize", "charAt", "charCodeAt", "codePointAt", "substring", "repeat"]);

function bump(c: Record<string, Counts>, group: string, key: string, n = 1) {
  const g = (c[group] ??= {});
  g[key] = (g[key] ?? 0) + n;
}

export function inventory(project: Project, packs: Pack[], localPrefixes = ["./", "../", "@/"]): Inventory {
  const files: FileInventory[] = [];
  const classStrings: Inventory["classStrings"] = [];
  const checker = project.checker;
  const analyzer = packs.find((p) => p.classToken)?.classToken;
  for (const sf of project.files) {
    const rel = project.rel(sf.fileName);
    const counts: Record<string, Counts> = {};
    const imports = new Map<string, { module: string; imported: string }>();
    for (const st of sf.statements) {
      if (!ts.isImportDeclaration(st) || !ts.isStringLiteral(st.moduleSpecifier)) continue;
      const module = st.moduleSpecifier.text;
      const cat = moduleCategory(packs, module, localPrefixes);
      bump(counts, "import-module", cat === "local" ? "(local)" : module);
      bump(counts, "import-category", cat);
      const clause = st.importClause;
      if (clause?.name) imports.set(clause.name.text, { module, imported: "default" });
      const nb = clause?.namedBindings;
      if (nb && ts.isNamespaceImport(nb)) imports.set(nb.name.text, { module, imported: "*" });
      else if (nb) for (const el of nb.elements) imports.set(el.name.text, { module, imported: (el.propertyName ?? el.name).text });
    }
    /** `X.Y` rooted at an import → "module#path". */
    const ref = (e: Node): string | undefined => {
      const parts: string[] = [];
      while (ts.isPropertyAccessExpression(e)) {
        parts.unshift(e.name.text);
        e = e.expression;
      }
      if (!ts.isIdentifier(e)) return undefined;
      const imp = imports.get(e.text);
      if (!imp) return undefined;
      const head = imp.imported === "*" || imp.imported === "default" ? [] : [imp.imported];
      const cat = moduleCategory(packs, imp.module, localPrefixes);
      return `${cat === "local" ? "(local)" : imp.module}#${[...head, ...parts].join(".")}`;
    };
    const classText = (s: string, node: Node, dynamic: boolean) => {
      if (!analyzer || !s.trim() || !looksLikeClasses({ opts: { packs } }, s)) return;
      classStrings.push({ file: rel, value: s, dynamic });
      bump(counts, "class", dynamic ? "strings (in templates)" : "strings");
      for (const t of s.split(/\s+/).filter(Boolean)) {
        const info = analyzer(t);
        bump(counts, "class", "tokens");
        bump(counts, "class-status", info.status);
        if (info.construct) bump(counts, "css-construct", info.construct);
      }
      void node;
    };
    const visit = (n: Node, depth: number) => {
      // Hooks and calls of imported functions.
      if (ts.isCallExpression(n)) {
        const r = ref(n.expression);
        const callee = ts.isIdentifier(n.expression) ? n.expression.text : ts.isPropertyAccessExpression(n.expression) ? n.expression.name.text : "";
        if (r) bump(counts, "imported", r);
        if (/^use[A-Z0-9]/.test(callee)) {
          const origin = r?.split("#")[0] ?? "(same file)";
          bump(counts, origin === "react" ? "hook-react" : "hook-custom", callee);
        }
        if (ts.isPropertyAccessExpression(n.expression)) {
          const m = n.expression.name.text;
          const t = checker.getTypeAtLocation(n.expression.expression);
          if (arrayMethods.has(m) && (checker.isArrayType(t) || checker.isTupleType(t) || /readonly .*\[\]|\[\]$/.test(checker.typeToString(t)))) bump(counts, "array-method", m);
          else if (stringMethods.has(m) && t.flags & ts.TypeFlags.StringLike) bump(counts, "string-method", m);
        }
      }
      // JSX.
      if (ts.isJsxOpeningElement(n) || ts.isJsxSelfClosingElement(n)) {
        const tag = n.tagName.getText(sf);
        const r = ref(n.tagName);
        if (/^[a-z]/.test(tag)) bump(counts, "jsx-host", tag);
        else if (r && !r.startsWith("(local)")) bump(counts, "jsx-imported", r);
        else bump(counts, "jsx-component", r ? "(project)" : "(same file)");
        for (const a of n.attributes.properties) {
          if (ts.isJsxSpreadAttribute(a)) {
            bump(counts, "jsx-attr", "{...spread}");
            continue;
          }
          const name = a.name.getText(sf);
          const kind = /^on[A-Z]/.test(name) ? "on* handler" : name.startsWith("data-") ? "data-*" : name.startsWith("aria-") ? "aria-*" : ["className", "class", "style", "ref", "key", "render", "children", "asChild"].includes(name) ? name : "other";
          bump(counts, "jsx-attr", kind);
          if (kind === "on* handler") bump(counts, "event", name);
          const init = a.initializer;
          const expr = init && ts.isJsxExpression(init) ? init.expression : undefined;
          if ((name === "className" || name === "class") && expr) {
            const e = expr;
            const form = ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e) ? "literal" : ts.isCallExpression(e) ? (/cn|clsx|twMerge/.test(e.expression.getText(sf)) ? "cn(...)" : /[vV]ariants?$/.test(e.expression.getText(sf)) ? "variants(...)" : "call") : ts.isTemplateExpression(e) ? "template" : ts.isConditionalExpression(e) ? "ternary" : ts.isElementAccessExpression(e) ? "map[key]" : ts.isIdentifier(e) || ts.isPropertyAccessExpression(e) ? "reference" : "other";
            bump(counts, "class-expr", form);
          } else if ((name === "className" || name === "class") && init && ts.isStringLiteral(init)) bump(counts, "class-expr", "literal");
        }
      }
      if (ts.isJsxFragment(n)) bump(counts, "jsx-host", "<>fragment");
      if (ts.isJsxExpression(n) && n.expression && n.parent && (ts.isJsxElement(n.parent) || ts.isJsxFragment(n.parent))) {
        const e = n.expression;
        const form = ts.isConditionalExpression(e) ? "ternary" : ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken ? "&&" : ts.isBinaryExpression(e) && [ts.SyntaxKind.BarBarToken, ts.SyntaxKind.QuestionQuestionToken].includes(e.operatorToken.kind) ? "|| / ??" : ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && e.expression.name.text === "map" ? ".map()" : ts.isArrowFunction(e) || ts.isFunctionExpression(e) ? "function child" : "value";
        bump(counts, "jsx-child", form);
      }
      // DOM APIs, by declaration.
      if (ts.isIdentifier(n) && (domIndex.has(n.text) || n.text === "document" || n.text === "window" || n.text === "navigator")) {
        const sym = checker.getSymbolAtLocation(n);
        const file = sym?.declarations?.[0]?.getSourceFile().fileName ?? "";
        if (/lib\.dom/.test(file)) {
          const cat = domIndex.get(n.text) ?? "globals (window, document, navigator)";
          bump(counts, "dom", `${cat.split(" ")[0]}:${n.text}`);
          bump(counts, "dom-category", cat);
        }
      }
      // Language features.
      const lang = (k: string) => bump(counts, "language", k);
      if (ts.isArrowFunction(n) || ts.isFunctionExpression(n)) lang("closure");
      else if (ts.isPropertyAccessExpression(n) || ts.isElementAccessExpression(n) || ts.isCallExpression(n)) {
        if (n.questionDotToken) lang("optional chaining");
      }
      if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.QuestionQuestionToken) lang("?? nullish");
      if (ts.isTemplateExpression(n)) lang("template literal");
      if (ts.isTaggedTemplateExpression(n)) lang("tagged template");
      if (ts.isRegularExpressionLiteral(n)) lang("regex literal");
      if (ts.isNewExpression(n)) {
        const c = n.expression.getText(sf);
        lang(["Map", "Set", "WeakMap", "WeakSet", "Date", "Promise", "RegExp", "Error", "AbortController", "Intl.NumberFormat", "Intl.DateTimeFormat", "Intl.Segmenter", "Intl.RelativeTimeFormat"].includes(c) ? `new ${c}` : "new (other)");
      }
      if (ts.isClassDeclaration(n) || ts.isClassExpression(n)) lang("class");
      if (ts.isAwaitExpression(n)) lang("await");
      if ((ts.isFunctionDeclaration(n) || ts.isArrowFunction(n) || ts.isFunctionExpression(n) || ts.isMethodDeclaration(n)) && n.modifiers?.some((m) => m.kind === ts.SyntaxKind.AsyncKeyword)) lang("async function");
      if (ts.isPropertyAccessExpression(n) && ["then", "catch", "finally"].includes(n.name.text) && /Promise/.test(checker.typeToString(checker.getTypeAtLocation(n.expression)))) lang("promise .then/.catch");
      if (ts.isTryStatement(n)) lang("try/catch");
      if (ts.isForOfStatement(n) || ts.isForStatement(n) || ts.isForInStatement(n) || ts.isWhileStatement(n) || ts.isDoStatement(n)) lang("loop");
      if (ts.isSwitchStatement(n)) lang("switch");
      if (ts.isYieldExpression(n)) lang("generator");
      if (ts.isSpreadElement(n) || ts.isSpreadAssignment(n)) lang("spread");
      if (ts.isObjectBindingPattern(n) || ts.isArrayBindingPattern(n)) lang("destructuring");
      if (ts.isAsExpression(n)) lang("as cast");
      if (ts.isNonNullExpression(n)) lang("! non-null");
      if (ts.isTypeOfExpression(n)) lang("typeof");
      if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.InKeyword) lang("in");
      if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.InstanceOfKeyword) lang("instanceof");
      if (ts.isDeleteExpression(n)) lang("delete");
      if (ts.isTypeParameterDeclaration(n)) lang("generic type parameter");
      if (ts.isIdentifier(n) && ["JSON", "Math", "Number", "Object", "Array", "String", "Intl", "Symbol", "structuredClone"].includes(n.text) && n.parent && ts.isPropertyAccessExpression(n.parent) && n.parent.expression === n) bump(counts, "global", `${n.text}.${n.parent.name.text}`);
      // Module-level state.
      if (depth === 0 && ts.isVariableStatement(n)) {
        const isLet = !(n.declarationList.flags & ts.NodeFlags.Const);
        for (const d of n.declarationList.declarations) {
          const init = d.initializer?.getText(sf) ?? "";
          if (isLet) bump(counts, "module-state", "let");
          else if (/^new (Map|Set|WeakMap)/.test(init)) bump(counts, "module-state", "const Map/Set (mutable)");
          else if (d.initializer && ts.isCallExpression(d.initializer) && /createContext|context$/.test(d.initializer.expression.getText(sf))) bump(counts, "module-state", "context");
          else bump(counts, "module-state", "const");
        }
      }
      // Class strings: literals that read as class lists.
      if (ts.isStringLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) {
        const parent = n.parent;
        if (!(parent && (ts.isImportDeclaration(parent) || ts.isExportDeclaration(parent) || ts.isLiteralTypeNode(parent)))) classText(n.text, n, false);
      }
      if (ts.isTemplateExpression(n)) {
        classText([n.head.text, ...n.templateSpans.map((s) => s.literal.text)].join(" "), n, true);
      }
      ts.forEachChild(n, (c) => visit(c, depth + (ts.isBlock(n) || ts.isFunctionLike(n) ? 1 : 0)));
    };
    for (const st of sf.statements) visit(st, 0);
    files.push({ file: rel, lines: lineCountOf(sf), counts });
  }
  const totals: Record<string, Counts> = {};
  for (const f of files) for (const [g, c] of Object.entries(f.counts)) for (const [k, v] of Object.entries(c)) bump(totals, g, k, v);
  return { files, totals, classStrings };
}

function lineCountOf(sf: SourceFile) {
  return sf.getLineAndCharacterOfPosition(sf.end).line + 1;
}

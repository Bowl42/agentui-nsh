// The front end: a React TSX file → FileIR. Generic over React; what a library
// family adds (its primitives, class and variant helpers, hooks) comes from
// packs.
import { createHash } from "node:crypto";
import { reactApis, reactHooks } from "./hooks.ts";
import type {
  AttrIR,
  Blocker,
  ClassIR,
  ComponentIR,
  ConstIR,
  DeclIR,
  FileIR,
  FunctionIR,
  HookIR,
  HookUseIR,
  ImportIR,
  JsxIR,
  LocalIR,
  Loc,
  PropIR,
  ReturnIR,
  RustType,
  TypeIR,
  UnknownIR,
  VariantsIR,
} from "./ir.ts";
import { findHook, findPrimitive, isHelper, moduleCategory, type Pack } from "./pack.ts";
import type { Project } from "./program.ts";
import { ts } from "./ts.ts";
import { rustType, writtenType } from "./types.ts";

type Node = import("typescript").Node;
type Expression = import("typescript").Expression;
type SourceFile = import("typescript").SourceFile;
type Checker = import("typescript").TypeChecker;

/** What a DOM API is used for; the severity says whether a rule can lower it. */
export const domCategories: Record<string, { names: string[]; severity: "rule" | "override"; note: string }> = {
  measure: {
    names: ["getBoundingClientRect", "getClientRects", "offsetWidth", "offsetHeight", "offsetTop", "offsetLeft", "clientWidth", "clientHeight", "scrollWidth", "scrollHeight", "getComputedStyle", "elementFromPoint", "elementsFromPoint"],
    severity: "override",
    note: "a box read from the DOM synchronously: nsh's measure() is asynchronous and onLayout reports after layout",
  },
  "on-layout": { names: ["ResizeObserver"], severity: "rule", note: "an element's size followed: onLayout into a signal" },
  env: { names: ["innerWidth", "innerHeight", "devicePixelRatio", "visualViewport", "matchMedia", "MediaQueryList"], severity: "rule", note: "nsh's environment signals (windowSize, pixelRatio, keyboardFrame, colorScheme, reduceMotion, platform.idiom)" },
  viewability: { names: ["IntersectionObserver"], severity: "override", note: "visibility of an element: a List's viewability, or hand-written" },
  scroll: {
    names: ["scrollTop", "scrollLeft", "scrollTo", "scrollBy", "scrollIntoView", "scrollIntoViewIfNeeded"],
    severity: "override",
    note: "scroll position: a Scroll ref and onScroll in nsh",
  },
  "press-outside": { names: ["contains"], severity: "rule", note: "a press outside an element: Overlay's onPressOutside, or the primitive's own dismissal" },
  query: {
    names: ["querySelector", "querySelectorAll", "closest", "matches", "parentElement", "firstElementChild", "nextElementSibling", "previousElementSibling", "getElementById", "ownerDocument", "getRootNode", "dataset", "getAttribute", "setAttribute", "removeAttribute", "hasAttribute", "toggleAttribute", "classList", "style", "documentElement", "body", "createElement", "appendChild", "removeChild", "textContent", "innerText", "innerHTML"],
    severity: "override",
    note: "DOM tree, attribute or inline-style access: no DOM in nsh",
  },
  focus: { names: ["focus", "blur", "select", "setSelectionRange", "selectionStart", "selectionEnd", "activeElement"], severity: "rule", note: "an element ref's focus/blur, the input's selection" },
  keyboard: { names: [], severity: "rule", note: "key listeners: nsh's keymap or onKeyDown" },
  lifecycle: { names: [], severity: "rule", note: "visibility and focus of the app: nsh's lifecycle signals" },
  "global-events": { names: ["dispatchEvent", "CustomEvent"], severity: "override", note: "listeners on document/window: no equivalent" },
  "event-object": {
    names: ["preventDefault", "stopPropagation", "currentTarget", "target", "key", "code", "metaKey", "ctrlKey", "shiftKey", "altKey", "clientX", "clientY", "pointerId", "pointerType", "button", "buttons", "isComposing", "nativeEvent", "relatedTarget", "deltaY", "deltaX", "touches", "setPointerCapture", "releasePointerCapture"],
    severity: "rule",
    note: "a DOM event's fields: nsh events carry their own (key, position); preventDefault/stopPropagation drop",
  },
  timers: { names: ["requestAnimationFrame", "cancelAnimationFrame", "setTimeout", "clearTimeout", "setInterval", "clearInterval", "queueMicrotask", "requestIdleCallback", "performance"], severity: "rule", note: "set_timeout/set_interval/timer tasks" },
  clipboard: { names: ["clipboard", "ClipboardItem", "writeText", "readText"], severity: "rule", note: "nsh's Clipboard" },
  storage: { names: ["localStorage", "sessionStorage"], severity: "rule", note: "nsh's Storage" },
  selection: { names: ["getSelection", "createRange", "Range", "Selection", "caretRangeFromPoint", "caretPositionFromPoint"], severity: "override", note: "DOM text selection: nsh text selection is native" },
  fullscreen: { names: ["requestFullscreen", "exitFullscreen", "fullscreenElement", "requestPictureInPicture", "pictureInPictureElement"], severity: "override", note: "browser-only APIs" },
  media_elements: { names: ["play", "pause", "currentTime", "duration", "paused", "volume", "muted", "HTMLVideoElement", "HTMLAudioElement", "MediaRecorder", "getUserMedia", "AudioContext"], severity: "override", note: "media elements: nsh's Video/audio modules" },
  canvas: { names: ["getContext", "CanvasRenderingContext2D", "toDataURL", "toBlob", "drawImage", "OffscreenCanvas"], severity: "override", note: "canvas: nsh's Canvas has its own context" },
  url: { names: ["createObjectURL", "revokeObjectURL", "location", "history", "open"], severity: "rule", note: "openUrl, or a value" },
  listeners: { names: ["addEventListener"], severity: "override", note: "a listener on a DOM target" },
  other: { names: [], severity: "override", note: "another DOM API" },
};

/** A DOM listener by its event type → the category it lowers as. */
export function listenerCategory(type: string | undefined, target: string): string {
  if (!type) return "global-events";
  if (/^key(down|up|press)$/.test(type)) return "keyboard";
  if (/^(resize|orientationchange)$/.test(type)) return "env";
  if (/^(pointer(down|up|move)|mouse(down|up|move)|touch(start|end|move)|click|contextmenu)$/.test(type)) return /document|window/.test(target) ? "press-outside" : "event-object";
  if (/^(visibilitychange|focus|blur|pagehide|pageshow|focusin|focusout)$/.test(type)) return "lifecycle";
  if (/^(scroll|wheel|scrollend)$/.test(type)) return "scroll";
  if (/^(selectionchange|selectstart)$/.test(type)) return "selection";
  return "global-events";
}

const domIndex = new Map<string, string>();
for (const [cat, { names }] of Object.entries(domCategories)) for (const n of names) domIndex.set(n, cat);

/** Libraries that are not React's or a pack's primitives: whole editors, charts. */
const externalOverride = "external-library";

export interface FrontendOptions {
  packs: Pack[];
  /** Import prefixes that are the project's own (aliases such as "@/"). */
  localPrefixes?: string[];
}

interface Imported {
  module: string;
  /** The exported name ("default", "*" for a namespace). */
  imported: string;
}

class FileContext {
  imports = new Map<string, Imported>();
  stats = { nodes: 0, recognised: 0, unknown: 0, byKind: {} as Record<string, number> };
  sf: SourceFile;
  checker: Checker;
  opts: FrontendOptions;
  constructor(sf: SourceFile, checker: Checker, opts: FrontendOptions) {
    this.sf = sf;
    this.checker = checker;
    this.opts = opts;
  }

  loc(n: Node): Loc {
    const sf = this.sf;
    return {
      line: sf.getLineAndCharacterOfPosition(n.getStart(sf)).line + 1,
      end: sf.getLineAndCharacterOfPosition(n.end).line + 1,
    };
  }
  text(n: Node, max = 400): string {
    const t = n.getText(this.sf);
    return t.length > max ? `${t.slice(0, max)}…` : t;
  }
  count(kind: string, ok: boolean) {
    this.stats.nodes++;
    if (ok) this.stats.recognised++;
    else this.stats.unknown++;
    const key = `${ok ? "" : "unknown:"}${kind}`;
    this.stats.byKind[key] = (this.stats.byKind[key] ?? 0) + 1;
  }
  unknown(what: string, n: Node): UnknownIR {
    this.count(what, false);
    return { what, text: this.text(n), loc: this.loc(n) };
  }

  /** `X` or `X.Y.Z` rooted at an import: its module and the path from the export. */
  resolveRef(e: Node): { module: string; path: string } | undefined {
    const parts: string[] = [];
    let cur: Node = e;
    while (ts.isPropertyAccessExpression(cur) || ts.isJsxNamespacedName?.(cur)) {
      if (ts.isPropertyAccessExpression(cur)) {
        parts.unshift(cur.name.text);
        cur = cur.expression;
      } else break;
    }
    if (!ts.isIdentifier(cur)) return undefined;
    const imp = this.imports.get(cur.text);
    if (!imp) return undefined;
    const head = imp.imported === "*" || imp.imported === "default" ? [] : [imp.imported];
    return { module: imp.module, path: [...head, ...parts].join(".") };
  }

  category(module: string) {
    return moduleCategory(this.opts.packs, module, this.opts.localPrefixes);
  }

  isClassHelper(e: Expression) {
    const r = this.resolveRef(e);
    return !!r && this.opts.packs.some((p) => isHelper(p.classHelpers, r.module, r.path));
  }
  isVariantHelper(e: Expression) {
    const r = this.resolveRef(e);
    return !!r && this.opts.packs.some((p) => isHelper(p.variantHelpers, r.module, r.path));
  }
}

const isPascal = (s: string) => /^[A-Z]/.test(s);
const isHookName = (s: string) => /^use[A-Z0-9]/.test(s);

function containsJsx(n: Node): boolean {
  let found = false;
  const visit = (x: Node) => {
    if (found) return;
    if (ts.isJsxElement(x) || ts.isJsxSelfClosingElement(x) || ts.isJsxFragment(x)) {
      found = true;
      return;
    }
    // A nested function's JSX is its own.
    if (x !== n && (ts.isArrowFunction(x) || ts.isFunctionExpression(x) || ts.isFunctionDeclaration(x))) return;
    ts.forEachChild(x, visit);
  };
  visit(n);
  return found;
}

/** Identifiers in `n` that name one of `names` (not property names). */
function reads(n: Node, names: Set<string>): string[] {
  const out = new Set<string>();
  const visit = (x: Node) => {
    if (ts.isIdentifier(x) && names.has(x.text)) {
      const p = x.parent;
      const isName =
        (p && ts.isPropertyAccessExpression(p) && p.name === x) ||
        (p && ts.isPropertyAssignment(p) && p.name === x) ||
        (p && ts.isJsxAttribute(p));
      if (!isName) out.add(x.text);
    }
    ts.forEachChild(x, visit);
  };
  visit(n);
  return [...out];
}

function unwrapExpr(e: Expression): Expression {
  while (ts.isParenthesizedExpression(e) || ts.isAsExpression(e) || ts.isNonNullExpression(e) || ts.isSatisfiesExpression(e)) e = e.expression;
  return e;
}

/** The function of a component or hook declaration: `function X`, `const X = () =>`, `forwardRef(...)`, `memo(...)`. */
function functionOf(
  cx: FileContext,
  init: Expression,
): { fn: import("typescript").FunctionLikeDeclaration; wrappers: string[] } | undefined {
  const wrappers: string[] = [];
  let e = unwrapExpr(init);
  for (;;) {
    if (ts.isArrowFunction(e) || ts.isFunctionExpression(e)) return { fn: e, wrappers };
    if (ts.isCallExpression(e) && e.arguments.length) {
      const r = cx.resolveRef(e.expression);
      if (r && r.module === "react" && (r.path === "forwardRef" || r.path === "memo")) {
        wrappers.push(r.path);
        e = unwrapExpr(e.arguments[0]);
        continue;
      }
    }
    return undefined;
  }
}

/** `React.memo(X)`, `forwardRef(X)`, `memo(X, compare)` of a component named `X`. */
function aliasOf(cx: FileContext, init: Expression): { of: string; wrappers: string[] } | undefined {
  const wrappers: string[] = [];
  let e = unwrapExpr(init);
  while (ts.isCallExpression(e) && e.arguments.length) {
    const r = cx.resolveRef(e.expression);
    if (!(r && r.module === "react" && (r.path === "forwardRef" || r.path === "memo"))) return undefined;
    wrappers.push(r.path);
    e = unwrapExpr(e.arguments[0]);
  }
  return wrappers.length && ts.isIdentifier(e) ? { of: e.text, wrappers } : undefined;
}

/** `useRender({ defaultTagName, props, render })`: base-ui's polymorphic element, a JSX element in effect. */
function isRenderCall(e: Node | undefined): e is import("typescript").CallExpression {
  if (!e) return false;
  e = unwrapExpr(e as Expression);
  return ts.isCallExpression(e) && /(^|\.)useRender$/.test(e.expression.getText());
}

function returnsJsx(fn: import("typescript").FunctionLikeDeclaration): boolean {
  if (!fn.body) return false;
  if (!ts.isBlock(fn.body)) return containsJsx(fn.body) || isRenderCall(fn.body);
  let found = false;
  const visit = (x: Node) => {
    if (found) return;
    if (ts.isReturnStatement(x) && x.expression && (containsJsx(x.expression) || isRenderCall(x.expression))) found = true;
    if (ts.isArrowFunction(x) || ts.isFunctionExpression(x) || ts.isFunctionDeclaration(x)) return;
    ts.forEachChild(x, visit);
  };
  ts.forEachChild(fn.body, visit);
  return found;
}

export function analyzeFile(project: Project, sf: SourceFile, opts: FrontendOptions): FileIR {
  const cx = new FileContext(sf, project.checker, opts);
  const imports: ImportIR[] = [];
  const decls: DeclIR[] = [];

  for (const st of sf.statements) {
    if (ts.isImportDeclaration(st) && ts.isStringLiteral(st.moduleSpecifier)) {
      const module = st.moduleSpecifier.text;
      const names: string[] = [];
      const clause = st.importClause;
      if (clause?.name) {
        cx.imports.set(clause.name.text, { module, imported: "default" });
        names.push(clause.name.text);
      }
      const nb = clause?.namedBindings;
      if (nb && ts.isNamespaceImport(nb)) {
        cx.imports.set(nb.name.text, { module, imported: "*" });
        names.push(`* as ${nb.name.text}`);
      } else if (nb) {
        for (const el of nb.elements) {
          cx.imports.set(el.name.text, { module, imported: (el.propertyName ?? el.name).text });
          names.push(el.name.text);
        }
      }
      imports.push({ module, category: cx.category(module), names, typeOnly: !!clause?.isTypeOnly });
      cx.count("import", true);
    }
  }

  const exportedNames = new Set<string>();
  /** The name a declaration is exported under (`MemoLine as Line`). */
  const exportedAs = new Map<string, string>();
  for (const st of sf.statements) {
    if (ts.isExportDeclaration(st) && !st.moduleSpecifier && st.exportClause && ts.isNamedExports(st.exportClause)) {
      for (const el of st.exportClause.elements) {
        exportedNames.add((el.propertyName ?? el.name).text);
        exportedAs.set((el.propertyName ?? el.name).text, el.name.text);
      }
    }
  }
  // `const MemoLine = React.memo(Line)`, `forwardRef(Line)`: the component itself (nsh runs it
  // once; a memo's comparison has nothing to skip), under the name it is exported or rendered by.
  const aliases: { name: string; of: string; wrappers: string[]; exported: boolean }[] = [];
  for (const st of sf.statements) {
    if (ts.isImportDeclaration(st)) continue;
    const own = ts.canHaveModifiers(st) && !!ts.getModifiers(st)?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword);
    const named = (ts.isFunctionDeclaration(st) || ts.isInterfaceDeclaration(st) || ts.isTypeAliasDeclaration(st) || ts.isEnumDeclaration(st)) && st.name && exportedNames.has(st.name.text);
    const exported = own || !!named || (ts.isVariableStatement(st) && st.declarationList.declarations.some((d) => ts.isIdentifier(d.name) && exportedNames.has(d.name.text)));
    if (ts.isFunctionDeclaration(st) && st.name) {
      decls.push(functionDecl(cx, st.name.text, st, [], exported, st));
    } else if (ts.isVariableStatement(st)) {
      const isConst = !!(st.declarationList.flags & ts.NodeFlags.Const);
      for (const d of st.declarationList.declarations) {
        if (!ts.isIdentifier(d.name)) {
          decls.push({ kind: "unknown", ...cx.unknown("destructured module binding", d) });
          continue;
        }
        const name = d.name.text;
        const init = d.initializer;
        const al = init && aliasOf(cx, init);
        if (al && isPascal(name)) {
          aliases.push({ name, of: al.of, wrappers: al.wrappers, exported });
          continue;
        }
        const f = init && functionOf(cx, init);
        if (f && (isPascal(name) || isHookName(name))) {
          decls.push(functionDecl(cx, name, f.fn, f.wrappers, exported, d));
        } else if (init && ts.isCallExpression(unwrapExpr(init)) && cx.isVariantHelper((unwrapExpr(init) as import("typescript").CallExpression).expression)) {
          decls.push(variantsDecl(cx, name, unwrapExpr(init) as import("typescript").CallExpression, d));
        } else if (f) {
          decls.push(functionDecl(cx, name, f.fn, [], exported, d));
        } else {
          decls.push(constDecl(cx, name, d, exported, isConst));
        }
      }
    } else if (ts.isInterfaceDeclaration(st) || ts.isTypeAliasDeclaration(st)) {
      const type = project.checker.getTypeAtLocation(st.name);
      const t: TypeIR = {
        kind: "type",
        name: st.name.text,
        exported,
        loc: cx.loc(st),
        ts: cx.text(st, 300),
        type: rustType(type, { checker: project.checker, hint: st.name.text, node: ts.isTypeAliasDeclaration(st) ? st.type : undefined }),
      };
      cx.count("type", !t.type.unresolved);
      decls.push(t);
    } else if (ts.isExportDeclaration(st) || ts.isExportAssignment(st) || ts.isEmptyStatement(st)) {
      cx.count("export", true);
    } else if (ts.isExpressionStatement(st) && ts.isStringLiteral(st.expression)) {
      cx.count("directive", true); // "use client"
    } else if (ts.isEnumDeclaration(st)) {
      cx.count("enum", true);
      decls.push({ kind: "type", name: st.name.text, exported, loc: cx.loc(st), ts: cx.text(st, 300), type: { rust: st.name.text } });
    } else if (ts.isClassDeclaration(st)) {
      decls.push({ kind: "unknown", ...cx.unknown("class", st) });
    } else {
      decls.push({ kind: "unknown", ...cx.unknown(`module statement ${ts.SyntaxKind[st.kind]}`, st) });
    }
  }

  const aliasMap: Record<string, string> = {};
  for (const a of aliases) {
    const c = decls.find((d): d is ComponentIR => d.kind === "component" && d.name === a.of);
    if (!c) {
      decls.push({ kind: "unknown", ...cx.unknown(`${a.wrappers.join("/")} of ${a.of}, no component of this file`, sf) });
      continue;
    }
    c.wrappers = [...c.wrappers, ...a.wrappers];
    const pub = a.exported ? (exportedAs.get(a.name) ?? a.name) : undefined;
    if (pub) {
      // Exported: the component is, under its public name; the file's own uses follow it.
      if (pub !== c.name) aliasMap[c.name] = pub;
      c.name = pub;
      c.exported = true;
      if (a.name !== pub) aliasMap[a.name] = pub;
    } else aliasMap[a.name] = c.name;
  }
  cssBlockers(cx, decls);
  return {
    file: project.rel(sf.fileName),
    ...(Object.keys(aliasMap).length ? { aliases: aliasMap } : {}),
    sha256: createHash("sha256").update(sf.text).digest("hex"),
    declHashes: declarationHashes(sf),
    lines: sf.getLineAndCharacterOfPosition(sf.end).line + 1,
    imports,
    decls,
    stats: cx.stats,
  };
}

/**
 * CSS-only constructs in the classes a component or hook uses (its own
 * literals and the same file's class constants and variants it names): each
 * needs a class rule (rules.md), so it is a rule blocker.
 */
function cssBlockers(cx: FileContext, decls: DeclIR[]) {
  const analyzer = cx.opts.packs.find((p) => p.classToken)?.classToken;
  if (!analyzer) return;
  const nodes = topLevel(cx.sf);
  for (const d of decls) {
    if (d.kind !== "component" && d.kind !== "hook") continue;
    const own = nodes.get(d.name);
    if (!own) continue;
    const seen = new Set<string>([d.name]);
    const queue: Node[] = [own];
    const found = new Map<string, string>();
    while (queue.length) {
      const n = queue.shift()!;
      const visit = (x: Node) => {
        if ((ts.isStringLiteral(x) || ts.isNoSubstitutionTemplateLiteral(x) || ts.isTemplateHead(x) || ts.isTemplateMiddle(x) || ts.isTemplateTail(x)) && looksLikeClasses(cx, x.text)) {
          for (const t of x.text.split(/\s+/).filter(Boolean)) {
            const info = analyzer(t);
            if (info.status === "css-only" && info.construct && !found.has(info.construct)) found.set(info.construct, t);
          }
        }
        if (ts.isIdentifier(x) && !seen.has(x.text)) {
          const target = nodes.get(x.text);
          // Class constants and variants only: components and functions are their own.
          if (target && ts.isVariableDeclaration(target) && !(target.initializer && (ts.isArrowFunction(target.initializer) || ts.isFunctionExpression(target.initializer)))) {
            seen.add(x.text);
            queue.push(target);
          }
        }
        ts.forEachChild(x, visit);
      };
      visit(n);
    }
    const severity = cx.opts.packs.find((p) => p.constructSeverity)?.constructSeverity ?? {};
    for (const [construct, example] of found) {
      d.blockers.push({ key: `css-${construct}`, severity: severity[construct] ?? (construct.startsWith("variant:") ? "override" : "rule"), detail: `${construct} (e.g. \`${example}\`): a class rule`, loc: d.loc });
    }
  }
}

/** Top-level declarations by name, with their source text. */
function topLevel(sf: SourceFile): Map<string, Node> {
  const out = new Map<string, Node>();
  for (const st of sf.statements) {
    if ((ts.isFunctionDeclaration(st) || ts.isInterfaceDeclaration(st) || ts.isTypeAliasDeclaration(st) || ts.isEnumDeclaration(st) || ts.isClassDeclaration(st)) && st.name) out.set(st.name.text, st);
    else if (ts.isVariableStatement(st)) for (const d of st.declarationList.declarations) if (ts.isIdentifier(d.name)) out.set(d.name.text, d);
  }
  return out;
}

/** A declaration's hash covers its own text and, transitively, the file's declarations it names. */
export function declarationHashes(sf: SourceFile): Record<string, string> {
  const decls = topLevel(sf);
  const refs = new Map<string, Set<string>>();
  for (const [name, node] of decls) {
    const used = new Set<string>();
    const visit = (x: Node) => {
      if (ts.isIdentifier(x) && x.text !== name && decls.has(x.text)) used.add(x.text);
      ts.forEachChild(x, visit);
    };
    visit(node);
    refs.set(name, used);
  }
  const out: Record<string, string> = {};
  for (const name of decls.keys()) {
    const seen = new Set<string>([name]);
    const queue = [name];
    while (queue.length) for (const r of refs.get(queue.shift()!) ?? []) if (!seen.has(r)) (seen.add(r), queue.push(r));
    const h = createHash("sha256");
    for (const n of [...seen].sort()) h.update(`${n}\0${decls.get(n)!.getText(sf)}\0`);
    out[name] = h.digest("hex");
  }
  return out;
}

function constDecl(cx: FileContext, name: string, d: import("typescript").VariableDeclaration, exported: boolean, isConst: boolean): ConstIR {
  const init = d.initializer ? unwrapExpr(d.initializer) : undefined;
  const type = cx.checker.getTypeAtLocation(d.name);
  let form: ConstIR["form"] = isConst ? "value" : "mutable";
  if (init && (ts.isStringLiteral(init) || ts.isNoSubstitutionTemplateLiteral(init)) && looksLikeClasses(cx, init.text)) form = "class";
  else if (init && ts.isObjectLiteralExpression(init) && init.properties.length && init.properties.every((p) => ts.isPropertyAssignment(p) && isClassString(cx, p.initializer))) form = "class-map";
  else if (init && ts.isCallExpression(init) && cx.resolveRef(init.expression)?.path === "createContext") form = "context";
  const c: ConstIR = { kind: "const", name, exported, loc: cx.loc(d), form, ts: cx.checker.typeToString(type), type: rustType(type, { checker: cx.checker, hint: name, node: d.type }), text: cx.text(d, 300), ...(init ? { init: d.initializer!.getText(cx.sf) } : {}) };
  if (form === "context" && init && ts.isCallExpression(init)) {
    const ta = init.typeArguments?.[0];
    const vt = ta ? cx.checker.getTypeFromTypeNode(ta) : init.arguments[0] ? cx.checker.getTypeAtLocation(init.arguments[0]) : undefined;
    if (vt) c.context = { value: { ts: cx.checker.typeToString(vt), ...rustType(vt, { checker: cx.checker, hint: name.replace(/Context$/, ""), node: init.typeArguments?.[0] }) }, default: init.arguments[0]?.getText(cx.sf) ?? "undefined" };
  }
  cx.count(`const:${form}`, form !== "mutable");
  return c;
}

function isClassString(cx: FileContext, e: Expression): boolean {
  e = unwrapExpr(e);
  if (ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e)) return e.text === "" || looksLikeClasses(cx, e.text);
  if (ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.PlusToken) return isClassString(cx, e.left) && isClassString(cx, e.right);
  return false;
}

/** Whether a string reads as a class list: most tokens are known utilities to a pack. */
export function looksLikeClasses(cx: { opts: FrontendOptions }, s: string): boolean {
  const tokens = s.split(/\s+/).filter(Boolean);
  if (!tokens.length) return false;
  const analyzer = cx.opts.packs.find((p) => p.classToken)?.classToken;
  if (!analyzer) return false;
  const known = tokens.filter((t) => analyzer(t).status !== "unknown").length;
  return known / tokens.length >= 0.6;
}

function variantsDecl(cx: FileContext, name: string, call: import("typescript").CallExpression, d: Node): VariantsIR {
  const lit = (e: Expression | undefined): string => {
    if (!e) return "";
    e = unwrapExpr(e);
    if (ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e)) return e.text;
    if (ts.isArrayLiteralExpression(e)) return e.elements.map((x) => lit(x as Expression)).join(" ");
    if (ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.PlusToken) return `${lit(e.left)}${lit(e.right)}`;
    return `\${${cx.text(e, 80)}}`;
  };
  const obj = (e: Node | undefined) => (e && ts.isObjectLiteralExpression(e) ? e : undefined);
  const prop = (o: import("typescript").ObjectLiteralExpression | undefined, key: string) =>
    o?.properties.find((p): p is import("typescript").PropertyAssignment => ts.isPropertyAssignment(p) && p.name.getText(cx.sf).replace(/["']/g, "") === key)?.initializer;
  const config = obj(call.arguments[1]);
  const variants: Record<string, Record<string, string>> = {};
  for (const p of obj(prop(config, "variants"))?.properties ?? []) {
    if (!ts.isPropertyAssignment(p)) continue;
    const group: Record<string, string> = {};
    for (const q of obj(p.initializer)?.properties ?? []) {
      if (ts.isPropertyAssignment(q)) group[q.name.getText(cx.sf).replace(/["']/g, "")] = lit(q.initializer);
    }
    variants[p.name.getText(cx.sf).replace(/["']/g, "")] = group;
  }
  const defaults: Record<string, string> = {};
  for (const p of obj(prop(config, "defaultVariants"))?.properties ?? []) {
    if (ts.isPropertyAssignment(p)) defaults[p.name.getText(cx.sf)] = cx.text(p.initializer).replace(/["']/g, "");
  }
  const compoundNode = prop(config, "compoundVariants");
  const compound = compoundNode && ts.isArrayLiteralExpression(compoundNode) ? compoundNode.elements.map((e) => cx.text(e, 300)) : [];
  cx.count("variants", true);
  return { kind: "variants", name, fn: cx.resolveRef(call.expression)?.path ?? "cva", loc: cx.loc(d), base: lit(call.arguments[0]), variants, defaults, compound };
}

/** A top-level function: a component (PascalCase, returns JSX), a hook (use*), or a helper. */
function functionDecl(
  cx: FileContext,
  name: string,
  fn: import("typescript").FunctionLikeDeclaration,
  wrappers: string[],
  exported: boolean,
  at: Node,
): DeclIR {
  if (isPascal(name) && returnsJsx(fn)) return componentDecl(cx, name, fn, wrappers, exported, at);
  if (isHookName(name)) return hookDecl(cx, name, fn, exported, at);
  const sig = cx.checker.getSignatureFromDeclaration(fn);
  const f: FunctionIR = {
    kind: "function",
    name,
    exported,
    loc: cx.loc(at),
    params: fn.parameters.map((p) => {
      const t = cx.checker.getTypeAtLocation(p);
      const n = ts.isIdentifier(p.name) ? p.name.text : "arg";
      return { name: n, ts: cx.checker.typeToString(t), type: rustType(t, { checker: cx.checker, hint: n, node: p.type }) };
    }),
    returns: sig ? rustType(cx.checker.getReturnTypeOfSignature(sig), { checker: cx.checker, hint: name }) : { rust: "()" },
    features: features(cx, fn),
    hooks: [],
    blockers: [],
    // Its whole source as an arrow function, for the back end (a module function:).
    ...(fn.body ? { source: `(${fn.parameters.map((p) => p.getText(cx.sf)).join(", ")}) => ${fn.body.getText(cx.sf)}` } : {}),
  };
  const st: BodyState = { reactive: new Set(), mutables: new Set(), setters: new Set(), refs: new Set(), hooks: [], locals: [], returns: [], unknown: [], blockers: [] };
  scanBlockers(cx, fn, st);
  f.blockers = st.blockers;
  cx.count("function", true);
  return f;
}

/** Language features a function uses: the back end's to-do list for plain code. */
export function features(cx: { sf: SourceFile }, n: Node): string[] {
  const out = new Set<string>();
  const visit = (x: Node) => {
    if (ts.isRegularExpressionLiteral(x)) out.add("regex");
    else if (ts.isAwaitExpression(x)) out.add("await");
    else if (ts.isTemplateExpression(x)) out.add("template");
    else if (ts.isTryStatement(x)) out.add("try");
    else if (ts.isForOfStatement(x) || ts.isForStatement(x) || ts.isWhileStatement(x) || ts.isForInStatement(x)) out.add("loop");
    else if (ts.isYieldExpression(x)) out.add("generator");
    else if (ts.isNewExpression(x)) out.add(`new ${x.expression.getText(cx.sf)}`);
    else if ((ts.isPropertyAccessExpression(x) || ts.isCallExpression(x) || ts.isElementAccessExpression(x)) && x.questionDotToken) out.add("optional-chain");
    else if (ts.isSpreadElement(x) || ts.isSpreadAssignment(x)) out.add("spread");
    ts.forEachChild(x, visit);
  };
  visit(n);
  return [...out].sort();
}

interface BodyState {
  reactive: Set<string>;
  /** `let`s of the body, assigned in render. */
  mutables: Set<string>;
  setters: Set<string>;
  refs: Set<string>;
  hooks: HookUseIR[];
  locals: LocalIR[];
  returns: ReturnIR[];
  unknown: UnknownIR[];
  blockers: Blocker[];
  /** `if (!x) throw ..` guards of the body (a hook's `x` outside its provider): their conditions. */
  throws?: string[];
  build?: import("./ir.ts").BuildIR;
}

function hookUse(cx: FileContext, call: import("typescript").CallExpression, binds: string[], st: BodyState): HookUseIR | undefined {
  const callee = call.expression;
  const r = cx.resolveRef(callee);
  const name = r?.path.split(".").pop() ?? (ts.isIdentifier(callee) ? callee.text : ts.isPropertyAccessExpression(callee) ? callee.name.text : "");
  if (!isHookName(name) && name !== "use") return undefined;
  const from = r ? (cx.category(r.module) === "local" ? r.module : r.module) : "local";
  const depsArg = ["useEffect", "useLayoutEffect", "useMemo", "useCallback", "useImperativeHandle", "useInsertionEffect"].includes(name) ? call.arguments[name === "useImperativeHandle" ? 2 : 1] : undefined;
  const deps = depsArg && ts.isArrayLiteralExpression(depsArg) ? depsArg.elements.map((e) => cx.text(e, 80)) : depsArg ? [cx.text(depsArg, 80)] : name.startsWith("use") && ["useEffect", "useLayoutEffect", "useMemo", "useCallback"].includes(name) ? null : null;
  let rule = r?.module === "react" ? reactHooks[name] : findHook(cx.opts.packs, r?.module ?? "local", name);
  let note = rule?.note;
  let sound = rule?.sound ?? true;
  let scheme = rule?.scheme ?? (r && cx.category(r.module) === "local" ? "custom-hook" : r ? "unknown-hook" : "custom-hook");
  if (!rule && r && cx.category(r.module) !== "local") {
    sound = false;
    note = `a hook of ${r.module}`;
  }
  if (name === "useRef") {
    for (const b of binds) st.refs.add(b);
  }
  if ((name === "useEffect" || name === "useLayoutEffect") && depsArg === undefined) {
    scheme = "effect-tracked";
    note = "runs after every render: an effect tracking what it reads";
  }
  if ((name === "useEffect" || name === "useLayoutEffect") && deps && deps.length === 0) scheme = "on-mount";
  if (scheme === "unknown-hook") rule = undefined;
  const h: HookUseIR = { hook: name, from: r?.module ?? "local", binds, deps, scheme, sound, note, args: call.arguments.map((a) => a.getText(cx.sf)), loc: cx.loc(call) };
  // base-ui's `useRender` bound to a name (`const comp = useRender(..)`): the element it renders.
  if (name === "useRender" && binds.length === 1) h.jsx = renderElement(cx, call, st);
  // The bound names' types: a state's value, a memo's, a ref's `current`.
  const decl = call.parent;
  if (decl && ts.isVariableDeclaration(decl)) {
    const types: NonNullable<HookUseIR["types"]> = {};
    // A state's or memo's type argument (`useState<"idle" | "copied">`) orders its literals as written.
    const written = name === "useState" || name === "useMemo" ? call.typeArguments?.[0] : undefined;
    const typeOf = (t: import("typescript").Type, hint: string) => ({ ts: cx.checker.typeToString(t), ...rustType(t, { checker: cx.checker, hint, node: written }) });
    if (ts.isArrayBindingPattern(decl.name)) {
      const el = decl.name.elements[0];
      if (el && !ts.isOmittedExpression(el) && ts.isIdentifier(el.name)) types[el.name.text] = typeOf(cx.checker.getTypeAtLocation(el.name), el.name.text);
    } else if (ts.isIdentifier(decl.name)) {
      const t = cx.checker.getTypeAtLocation(decl.name);
      const cur = name === "useRef" ? t.getProperty("current") : undefined;
      types[decl.name.text] = typeOf(cur ? cx.checker.getTypeOfSymbol(cur) : t, decl.name.text);
    }
    h.types = types;
  }
  cx.count(`hook:${name}`, scheme !== "unknown-hook");
  return h;
}

function bindingNames(n: import("typescript").BindingName): string[] {
  if (ts.isIdentifier(n)) return [n.text];
  const out: string[] = [];
  for (const el of n.elements) {
    if (ts.isOmittedExpression(el)) continue;
    out.push(...bindingNames(el.name));
  }
  return out;
}

/** Walks a component's or hook's body into hooks, locals and returns. */
function walkBody(cx: FileContext, body: import("typescript").ConciseBody, st: BodyState, isComponent: boolean) {
  if (!ts.isBlock(body)) {
    st.returns.push({ jsx: jsxOf(cx, body, st), loc: cx.loc(body) });
    return;
  }
  const visitStatements = (stmts: readonly import("typescript").Statement[], guard?: string) => {
    for (let i = 0; i < stmts.length; i++) {
      const s = stmts[i];
      // A list of elements built by statements (`const parts: ReactNode[] = []`, pushed to in loops
      // and branches): those statements, to the final return, are the build.
      if (isComponent && stmts === body.statements && !st.build && elementLists(cx, s).length) {
        const last = stmts.length - 1;
        if (last > i && ts.isReturnStatement(stmts[last])) {
          st.build = buildOf(cx, stmts.slice(i, last), st);
          i = last - 1;
          continue;
        }
      }
      if (ts.isVariableStatement(s)) {
        const isConst = !!(s.declarationList.flags & ts.NodeFlags.Const);
        for (const d of s.declarationList.declarations) {
          const names = bindingNames(d.name);
          const init = d.initializer ? unwrapExpr(d.initializer) : undefined;
          if (init && ts.isCallExpression(init)) {
            const h = hookUse(cx, init, names, st);
            if (h) {
              if (ts.isObjectBindingPattern(d.name)) h.pattern = d.name.getText(cx.sf);
              st.hooks.push(h);
              if (h.hook === "useState" || h.hook === "useReducer") {
                if (names[0]) st.reactive.add(names[0]);
                if (names[1]) st.setters.add(names[1]);
              } else if (h.hook !== "useRef" && h.hook !== "useId") {
                for (const n of names) st.reactive.add(n);
              }
              continue;
            }
          }
          const r = init ? reads(init, st.reactive) : [];
          let form: LocalIR["form"];
          if (!isConst) form = "mutable";
          else if (init && (ts.isArrowFunction(init) || ts.isFunctionExpression(init))) form = "handler";
          else if (init && containsJsx(init)) form = "element";
          else form = r.length ? "derived" : "static";
          // A const derived from reactive values is itself reactive.
          if (form === "derived" || form === "element" || (form === "mutable" && r.length)) for (const n of names) st.reactive.add(n);
          const lt = ts.isIdentifier(d.name) ? cx.checker.getTypeAtLocation(d.name) : undefined;
          // A destructuring: its pattern and each bound name's type.
          const pattern = ts.isIdentifier(d.name) ? undefined : d.name.getText(cx.sf);
          const bound: Record<string, RustType & { ts: string }> = {};
          if (pattern) {
            const visit = (b: import("typescript").BindingName) => {
              if (ts.isIdentifier(b)) {
                const t = cx.checker.getTypeAtLocation(b);
                bound[b.text] = { ts: cx.checker.typeToString(t), ...rustType(t, { checker: cx.checker, hint: b.text }) };
                return;
              }
              for (const el of b.elements) if (!ts.isOmittedExpression(el)) visit(el.name);
            };
            visit(d.name);
          }
          const it = d.initializer ? cx.checker.getTypeAtLocation(d.initializer) : undefined;
          // An element local (`const more = menu && <ViewerMenu/>`): its JSX, placed where a child names it.
          const jsx = form === "element" && init && ts.isIdentifier(d.name) ? childExpr(cx, init, st) : undefined;
          st.locals.push({
            ...(jsx ? { jsx } : {}), name: names.join(", "), form, reads: r, text: cx.text(d, 300), init: d.initializer?.getText(cx.sf), ...(lt ? { type: { ts: cx.checker.typeToString(lt), ...rustType(lt, { checker: cx.checker, hint: "" }) } } : {}), ...(pattern ? { pattern, types: bound, ...(it ? { initType: { ts: cx.checker.typeToString(it), ...rustType(it, { checker: cx.checker, hint: "" }) } } : {}) } : {}), loc: cx.loc(d) });
          cx.count(`local:${form}`, true);
          if (form === "mutable") {
            for (const n of names) st.mutables.add(n);
            st.blockers.push({ key: "render-let", severity: "rule", detail: `\`let ${names.join(", ")}\` assigned in render: lowered to a closure over its assignments`, loc: cx.loc(d) });
          }
        }
      } else if (ts.isFunctionDeclaration(s) && s.name) {
        st.locals.push({ name: s.name.text, form: "handler", reads: reads(s, st.reactive), text: cx.text(s, 200), init: s.getText(cx.sf), loc: cx.loc(s) });
        cx.count("local:handler", true);
      } else if (ts.isExpressionStatement(s) && ts.isCallExpression(unwrapExpr(s.expression))) {
        const call = unwrapExpr(s.expression) as import("typescript").CallExpression;
        const h = hookUse(cx, call, [], st);
        if (h) st.hooks.push(h);
        else if (ts.isIdentifier(call.expression) && st.setters.has(call.expression.text)) {
          st.blockers.push({ key: "render-phase-set-state", severity: "rule", detail: `${call.expression.text}(…) during render (state derived from props): an effect on what it compares, writing the signal untracked`, loc: cx.loc(s) });
          st.unknown.push(cx.unknown("set state in render", s));
        } else st.unknown.push(cx.unknown("call in render", s));
      } else if (ts.isReturnStatement(s)) {
        st.returns.push({ when: guard, jsx: s.expression ? jsxOf(cx, s.expression, st) : null, loc: cx.loc(s) });
      } else if (ts.isIfStatement(s)) {
        const cond = cx.text(s.expression, 200);
        const then = ts.isBlock(s.thenStatement) ? s.thenStatement.statements : [s.thenStatement];
        const hasReturn = then.some((x) => ts.isReturnStatement(x));
        const thrown = then.length === 1 && ts.isThrowStatement(then[0]) && !s.elseStatement ? then[0] : undefined;
        if (thrown) {
          // A guard that throws (`if (!context) throw new Error(..)`): a panic with its message.
          st.blockers.push({ key: "guard-throw", severity: "rule", detail: `throw when ${cond}: ${cx.text(thrown.expression, 200)}`, loc: cx.loc(s) });
          cx.count("render-throw", true);
        } else if (hasReturn && !s.elseStatement) {
          if (isComponent) st.blockers.push({ key: "early-return", severity: "rule", detail: `early return when ${cond}: the body below becomes a dynamic(..) on it`, loc: cx.loc(s) });
          visitStatements(then, cond);
        } else if (then.every((x) => ts.isExpressionStatement(x) && ts.isCallExpression(x.expression) && ts.isIdentifier(x.expression.expression) && st.setters.has(x.expression.expression.text))) {
          st.blockers.push({ key: "render-phase-set-state", severity: "rule", detail: `state set during render when ${cond} (state derived from props): an effect on the condition, writing the signal untracked`, loc: cx.loc(s) });
          st.unknown.push(cx.unknown("set state in render", s));
        } else {
          st.blockers.push({ key: "render-statement", severity: "rule", detail: `if in render: ${cond}`, loc: cx.loc(s) });
          visitStatements(then, guard);
          if (s.elseStatement) visitStatements(ts.isBlock(s.elseStatement) ? s.elseStatement.statements : [s.elseStatement], guard);
          cx.count("render-if", true);
        }
      } else if (ts.isExpressionStatement(s) && ts.isBinaryExpression(s.expression) && s.expression.operatorToken.kind === ts.SyntaxKind.EqualsToken) {
        const left = cx.text(s.expression.left, 80);
        if (st.mutables.has(left)) {
          cx.count("render-let-assign", true);
        } else if (/\.current$/.test(left)) {
          st.blockers.push({ key: "ref-write-in-render", severity: "rule", detail: `${left} = … in render (a latest-value ref): a plain closure reads the accessor instead`, loc: cx.loc(s) });
          cx.count("ref-write-in-render", true);
        } else {
          st.unknown.push(cx.unknown("assignment in render", s));
          st.blockers.push({ key: "render-mutation", severity: "rule", detail: `assignment in render: ${left}`, loc: cx.loc(s) });
        }
      } else if (ts.isTypeAliasDeclaration(s) || ts.isInterfaceDeclaration(s) || ts.isEmptyStatement(s)) {
        cx.count("local-type", true);
      } else {
        st.unknown.push(cx.unknown(`statement ${ts.SyntaxKind[s.kind]}`, s));
        st.blockers.push({ key: "render-statement", severity: "rule", detail: `${ts.SyntaxKind[s.kind]} in render`, loc: cx.loc(s) });
      }
    }
  };
  visitStatements(body.statements);
}

/** The lists of elements a statement declares empty (`const parts: React.ReactNode[] = []`). */
function elementLists(cx: FileContext, s: import("typescript").Statement): string[] {
  if (!ts.isVariableStatement(s)) return [];
  const out: string[] = [];
  for (const d of s.declarationList.declarations) {
    if (!ts.isIdentifier(d.name) || !d.initializer) continue;
    const init = unwrapExpr(d.initializer);
    if (!ts.isArrayLiteralExpression(init) || init.elements.length) continue;
    const t = cx.checker.typeToString(cx.checker.getTypeAtLocation(d.name));
    if (/^(React\.)?(ReactNode|ReactElement|JSX\.Element)(<.*>)?\[\]$/.test(t)) out.push(d.name.text);
  }
  return out;
}

/** The statements building lists of elements, to the final return: their source and the JSX they push or return. */
function buildOf(cx: FileContext, stmts: readonly import("typescript").Statement[], st: BodyState): import("./ir.ts").BuildIR {
  const start = stmts[0].getStart(cx.sf);
  const end = stmts[stmts.length - 1].getEnd();
  const lists = stmts.flatMap((s) => elementLists(cx, s));
  const jsx: { at: number; jsx: JsxIR }[] = [];
  for (const s of stmts) {
    for (const n of bindingNamesOf(s)) st.reactive.add(n);
  }
  for (const l of lists) st.reactive.add(l);
  const visit = (x: Node, inFn: boolean) => {
    if (ts.isCallExpression(x) && ts.isPropertyAccessExpression(x.expression) && x.expression.name.text === "push" && ts.isIdentifier(x.expression.expression) && lists.includes(x.expression.expression.text)) {
      for (const a of x.arguments) {
        const e = unwrapExpr(a);
        if (containsJsx(e)) jsx.push({ at: e.getStart(cx.sf) - start, jsx: jsxOf(cx, e, st)! });
      }
    }
    if (!inFn && ts.isReturnStatement(x) && x.expression && containsJsx(x.expression)) {
      const e = unwrapExpr(x.expression);
      jsx.push({ at: e.getStart(cx.sf) - start, jsx: jsxOf(cx, e, st)! });
    }
    const fn = ts.isArrowFunction(x) || ts.isFunctionExpression(x) || ts.isFunctionDeclaration(x);
    ts.forEachChild(x, (c) => visit(c, inFn || fn));
  };
  for (const s of stmts) visit(s, false);
  cx.count("render-build", true);
  return { lists, source: cx.sf.text.slice(start, end), jsx, loc: { line: cx.loc(stmts[0]).line, end: cx.loc(stmts[stmts.length - 1]).end } };
}

/** The names a statement declares at its own level (a `const`, a `let`). */
function bindingNamesOf(s: import("typescript").Statement): string[] {
  return ts.isVariableStatement(s) ? s.declarationList.declarations.flatMap((d) => bindingNames(d.name)) : [];
}

/**
 * The function a blocker sits in, directly inside the component's body: an
 * effect's callback, a handler, an inline event prop. An override can replace
 * that unit alone and leave the rest of the component compiled.
 */
function unitOf(cx: FileContext, fn: Node, root: Node): { label: string; loc: Loc; sha256: string } {
  const p = fn.parent;
  // Labels do not carry line numbers, so an edit above a unit does not orphan
  // its override: a call's callback is named by its callee and its ordinal
  // among the component's calls of it (`useLayoutEffect#2`).
  const ordinal = (callee: string, call: Node) => {
    let n = 0;
    let found = 0;
    const visit = (x: Node) => {
      if (found) return;
      if (ts.isCallExpression(x) && x.expression.getText(cx.sf).split(".").pop() === callee) {
        n++;
        if (x === call) found = n;
      }
      ts.forEachChild(x, visit);
    };
    visit(root);
    return found || n;
  };
  let label = "function";
  if (p && ts.isCallExpression(p)) {
    const callee = p.expression.getText(cx.sf).split(".").pop() ?? "";
    const decl = p.parent;
    label = decl && ts.isVariableDeclaration(decl) ? `${decl.name.getText(cx.sf)}` : `${callee}#${ordinal(callee, p)}`;
  } else if (p && ts.isVariableDeclaration(p)) label = p.name.getText(cx.sf);
  else if (p && ts.isJsxExpression(p) && p.parent && ts.isJsxAttribute(p.parent)) {
    const attr = p.parent.name.getText(cx.sf);
    const tagOf = (a: Node) => (a.parent.parent as import("typescript").JsxOpeningLikeElement).tagName.getText(cx.sf);
    const tag = tagOf(p.parent);
    let n = 0;
    let found = 0;
    const visit = (x: Node) => {
      if (found) return;
      if (ts.isJsxAttribute(x) && x.name.getText(cx.sf) === attr && tagOf(x) === tag) {
        n++;
        if (x === p.parent) found = n;
      }
      ts.forEachChild(x, visit);
    };
    visit(root);
    label = `<${tag} ${attr}>#${found}`;
  } else if (ts.isFunctionDeclaration(fn) && fn.name) label = fn.name.text;
  return { label, loc: cx.loc(fn), sha256: createHash("sha256").update(fn.getText(cx.sf)).digest("hex") };
}

/** Uses of things that have no run-once or native equivalent, anywhere in the function. */
function scanBlockers(cx: FileContext, fn: Node, st: BodyState) {
  const seen = new Set<string>();
  let unit: Node | undefined;
  const add = (b: Blocker) => {
    const k = `${b.key}:${b.detail}:${unit?.pos ?? ""}`;
    if (seen.has(k)) return;
    seen.add(k);
    st.blockers.push(unit ? { ...b, unit: unitOf(cx, unit, fn) } : b);
  };
  const visit = (x: Node, inFunction: boolean) => {
    // DOM APIs, by where the checker says they are declared.
    if (ts.isIdentifier(x) && !(x.parent && ts.isJsxAttribute(x.parent))) {
      const name = x.text;
      if (domIndex.has(name) && name !== "removeEventListener") {
        const sym = cx.checker.getSymbolAtLocation(x);
        const file = sym?.declarations?.[0]?.getSourceFile().fileName ?? "";
        if (/lib\.dom(\.iterable)?\.d\.ts$/.test(file) || /typescript\/lib\/lib\.dom/.test(file)) {
          let cat = domIndex.get(name) ?? "other";
          if (name === "addEventListener") {
            const call = x.parent?.parent;
            const arg = call && ts.isCallExpression(call) ? call.arguments[0] : undefined;
            const target = x.parent && ts.isPropertyAccessExpression(x.parent) ? x.parent.expression.getText(cx.sf) : "";
            cat = listenerCategory(arg && ts.isStringLiteralLike(arg) ? arg.text : undefined, target);
          }
          const info = domCategories[cat];
          add({ key: `dom-${cat}`, severity: info.severity, detail: `${name}: ${info.note}`, loc: cx.loc(x) });
        }
      }
    }
    // `ref.current` read during render.
    if (!inFunction && ts.isPropertyAccessExpression(x) && x.name.text === "current" && ts.isIdentifier(x.expression) && st.refs.has(x.expression.text)) {
      const p = x.parent;
      const isWrite = p && ts.isBinaryExpression(p) && p.left === x && p.operatorToken.kind === ts.SyntaxKind.EqualsToken;
      if (!isWrite) add({ key: "ref-read-in-render", severity: "override", detail: `${x.expression.text}.current read during render: not reactive`, loc: cx.loc(x) });
    }
    if (ts.isCallExpression(x) || ts.isJsxOpeningElement(x) || ts.isJsxSelfClosingElement(x)) {
      const target = ts.isCallExpression(x) ? x.expression : x.tagName;
      const r = cx.resolveRef(target);
      if (r) {
        const api = r.module === "react" || r.module === "react-dom" ? reactApis[r.path.split(".")[0]] : undefined;
        if (api && !api.sound) add({ key: `react-${r.path.split(".")[0]}`, severity: "override", detail: `${r.path}: ${api.note ?? "no nsh equivalent"}`, loc: cx.loc(x) });
        const cat = cx.category(r.module);
        if (cat === "external") add({ key: externalOverride, severity: "override", detail: `${r.module} (${r.path}): a library with no nsh port`, loc: cx.loc(x) });
        if (cat === "primitive" && !findPrimitive(cx.opts.packs, r.module, r.path) && ts.isJsxOpeningLikeElement(x as Node)) {
          add({ key: "primitive-unmapped", severity: "rule", detail: `${r.module} ${r.path}: no rule yet`, loc: cx.loc(x) });
        }
      }
    }
    const isFn = ts.isArrowFunction(x) || ts.isFunctionExpression(x) || ts.isFunctionDeclaration(x);
    const entered = isFn && !inFunction;
    if (entered) unit = x;
    ts.forEachChild(x, (c) => visit(c, inFunction || isFn));
    if (entered) unit = undefined;
  };
  if ((fn as import("typescript").FunctionLikeDeclaration).body) ts.forEachChild((fn as import("typescript").FunctionLikeDeclaration).body!, (c) => visit(c, false));
  for (const h of st.hooks) {
    if (!h.sound) add({ key: `hook-${h.hook}`, severity: h.scheme === "external-signal" ? "rule" : "override", detail: `${h.hook}: ${h.note ?? "no sound scheme"}`, loc: h.loc });
  }
}

function propsOf(cx: FileContext, fn: import("typescript").FunctionLikeDeclaration, st: BodyState): { props: PropIR[]; rest?: string } {
  const p0 = fn.parameters[0];
  if (!p0) return { props: [] };
  const type = cx.checker.getTypeAtLocation(p0);
  const defaults = new Map<string, string>();
  const aliases = new Map<string, string>();
  let rest: string | undefined;
  if (ts.isObjectBindingPattern(p0.name)) {
    for (const el of p0.name.elements) {
      const local = ts.isIdentifier(el.name) ? el.name.text : undefined;
      if (el.dotDotDotToken) {
        rest = local;
        if (local) st.reactive.add(local);
        continue;
      }
      if (local) st.reactive.add(local);
      const key = el.propertyName ? el.propertyName.getText(cx.sf) : local;
      if (key && el.initializer) defaults.set(key, cx.text(el.initializer, 120));
      // `{ labels: labelsProp }`: the prop read under another name.
      if (key && local && key !== local) aliases.set(key, local);
    }
  } else if (ts.isIdentifier(p0.name)) {
    st.reactive.add(p0.name.text);
  }
  const props: PropIR[] = [];
  const inheritedFrom = new Map<string, number>();
  for (const sym of type.getProperties()) {
    const decl = sym.declarations?.[0];
    const file = decl?.getSourceFile().fileName ?? "";
    const t = cx.checker.getTypeOfSymbol(sym);
    const optional = !!(sym.flags & ts.SymbolFlags.Optional);
    if ((decl?.getSourceFile().isDeclarationFile || /node_modules/.test(file)) && !defaults.has(sym.name)) {
      // Inherited from a DOM element's or a primitive's props: summarised, passed on by `rest`.
      const parent = decl && ts.isPropertySignature(decl) && ts.isInterfaceDeclaration(decl.parent) ? decl.parent.name.text : file.replace(/.*node_modules\//, "").split("/").slice(0, 2).join("/");
      inheritedFrom.set(parent, (inheritedFrom.get(parent) ?? 0) + 1);
      continue;
    }
    const tsText = cx.checker.typeToString(t);
    const rust = rustType(t, { checker: cx.checker, hint: sym.name, node: writtenType(sym) });
    let role: PropIR["role"] = "value";
    if (sym.name === "children") role = "children";
    else if (sym.name === "className" || sym.name === "class") role = "class";
    else if (sym.name === "style") role = "style";
    else if (sym.name === "ref") role = "ref";
    else if (rust.rust.startsWith("Renderer<")) role = "render";
    else if (/^(Option<)?Callback</.test(rust.rust)) role = "callback";
    else if (/AnyElement|Children/.test(rust.rust)) role = "slot";
    // A required prop whose type takes `undefined` (`status: Status | undefined`, or an alias of one).
    const undefinable = !optional && t.isUnion() && t.types.some((x) => !!(x.flags & ts.TypeFlags.Undefined));
    props.push({ name: sym.name, ts: tsText, type: rust, optional, ...(undefinable ? { undefinable } : {}), default: defaults.get(sym.name), role, ...(aliases.has(sym.name) ? { local: aliases.get(sym.name) } : {}) });
    cx.count("prop", !rust.unresolved);
  }
  for (const [from, n] of inheritedFrom) {
    props.push({ name: `...${from}`, ts: `${n} props`, type: { rust: "()" }, optional: true, role: "value", inherited: from });
  }
  return { props, rest };
}

function componentDecl(cx: FileContext, name: string, fn: import("typescript").FunctionLikeDeclaration, wrappers: string[], exported: boolean, at: Node): ComponentIR {
  const st: BodyState = { reactive: new Set(), mutables: new Set(), setters: new Set(), refs: new Set(), hooks: [], locals: [], returns: [], unknown: [], blockers: [] };
  const { props, rest } = propsOf(cx, fn, st);
  if (fn.body) walkBody(cx, fn.body, st, true);
  scanBlockers(cx, fn, st);
  cx.count("component", true);
  return { kind: "component", name, exported, loc: cx.loc(at), wrappers, props, rest, hooks: st.hooks, locals: st.locals, returns: st.returns, unknown: st.unknown, blockers: st.blockers, ...(st.build ? { build: st.build } : {}) };
}

function hookDecl(cx: FileContext, name: string, fn: import("typescript").FunctionLikeDeclaration, exported: boolean, at: Node): HookIR {
  const st: BodyState = { reactive: new Set(), mutables: new Set(), setters: new Set(), refs: new Set(), hooks: [], locals: [], returns: [], unknown: [], blockers: [] };
  const params = fn.parameters.map((p) => {
    const t = cx.checker.getTypeAtLocation(p);
    const n = ts.isIdentifier(p.name) ? p.name.text : "arg";
    for (const b of bindingNames(p.name)) st.reactive.add(b);
    return { name: n, ts: cx.checker.typeToString(t), type: rustType(t, { checker: cx.checker, hint: n, node: p.type }) };
  });
  let returns = "void";
  let source: string | undefined;
  let returnsOnce = true;
  if (fn.body && ts.isBlock(fn.body)) {
    // A hook's body: hooks and locals as a component's; its return is a value.
    const stmts = fn.body.statements.filter((s) => !ts.isReturnStatement(s));
    const ret = fn.body.statements.find(ts.isReturnStatement);
    walkBody(cx, ts.factory.updateBlock(fn.body, stmts) as never, st, false);
    if (ret?.expression) returns = cx.text(ret.expression, 200);
    if (ret?.expression) source = ret.expression.getText(cx.sf);
    returnsOnce = fn.body.statements.filter(ts.isReturnStatement).length <= 1 && !containsReturnIn(fn.body.statements.filter((s) => !ts.isReturnStatement(s)));
  } else if (fn.body) {
    returns = cx.text(fn.body, 200);
    source = fn.body.getText(cx.sf);
  }
  const sig = cx.checker.getSignatureFromDeclaration(fn);
  const returnType = sig ? { ts: cx.checker.typeToString(cx.checker.getReturnTypeOfSignature(sig)), ...rustType(cx.checker.getReturnTypeOfSignature(sig), { checker: cx.checker, hint: name.replace(/^use/, "") }) } : undefined;
  scanBlockers(cx, fn, st);
  cx.count("hook-def", true);
  return { kind: "hook", name, exported, loc: cx.loc(at), params, hooks: st.hooks, locals: st.locals, returns, unknown: st.unknown, blockers: st.blockers, ...(st.throws ? { throws: st.throws } : {}), ...(source && returnsOnce ? { source } : {}), ...(returnType ? { returnType } : {}) };
}

// JSX ------------------------------------------------------------------------

function jsxOf(cx: FileContext, e: Expression, st: BodyState): JsxIR | null {
  e = unwrapExpr(e);
  if (e.kind === ts.SyntaxKind.NullKeyword) return null;
  if (ts.isJsxElement(e) || ts.isJsxSelfClosingElement(e) || ts.isJsxFragment(e)) return element(cx, e, st);
  if (isRenderCall(e)) return renderElement(cx, e, st);
  return childExpr(cx, e, st);
}

/**
 * `useRender({ defaultTagName: "span", props: mergeProps({ className }, props), render })`
 * → the element it renders by default; `render` (another tag or element in its
 * place) is recorded as a `render` attribute, which the back end lowers as the
 * TSX port did: one element per alternative the component offers (a link with
 * `href`, a button with `onPress`).
 */
function renderElement(cx: FileContext, call: import("typescript").CallExpression, st: BodyState): JsxIR {
  const arg = call.arguments[0];
  const obj = arg && ts.isObjectLiteralExpression(arg) ? arg : undefined;
  const get = (k: string) => obj?.properties.find((p) => p.name?.getText(cx.sf) === k);
  const tagProp = get("defaultTagName");
  const tag = tagProp && ts.isPropertyAssignment(tagProp) && ts.isStringLiteral(tagProp.initializer) ? tagProp.initializer.text : "div";
  const rule = findPrimitive(cx.opts.packs, "#host", tag);
  const attrs: AttrIR[] = [];
  const propsProp = get("props");
  const collect = (e: Expression) => {
    e = unwrapExpr(e);
    if (ts.isCallExpression(e) && /mergeProps$/.test(e.expression.getText(cx.sf))) {
      for (const a of e.arguments) collect(a);
    } else if (ts.isObjectLiteralExpression(e)) {
      for (const p of e.properties) {
        if (ts.isPropertyAssignment(p)) {
          const name = p.name.getText(cx.sf).replace(/["']/g, "");
          if (name === "className") attrs.push({ name, form: "class", value: cx.text(p.initializer, 300), class: classOf(cx, p.initializer) });
          else attrs.push({ name, form: /^on[A-Z]/.test(name) ? "handler" : name.startsWith("data-") ? "data" : name.startsWith("aria-") ? "aria" : reads(p.initializer, st.reactive).length ? "reactive" : "static", value: cx.text(p.initializer, 200) });
        } else if (ts.isShorthandPropertyAssignment(p)) {
          attrs.push({ name: p.name.text, form: "reactive", value: p.name.text });
        } else if (ts.isSpreadAssignment(p)) attrs.push({ name: "...", form: "spread", value: cx.text(p.expression) });
      }
    } else attrs.push({ name: "...", form: "spread", value: cx.text(e, 120) });
  };
  if (propsProp && ts.isPropertyAssignment(propsProp)) collect(propsProp.initializer);
  const renderProp = get("render");
  if (renderProp) attrs.push({ name: "render", form: "render", value: cx.text(renderProp, 120) });
  const stateProp = get("state");
  if (stateProp && ts.isPropertyAssignment(stateProp)) {
    attrs.push({ name: "state", form: "data", value: cx.text(stateProp.initializer, 200) });
    // base-ui's state is the element's data attributes (`slot: "marker"` → `data-slot="marker"`,
    // `variant` → `data-variant={variant}`), which classes test.
    const so = unwrapExpr(stateProp.initializer);
    if (ts.isObjectLiteralExpression(so)) {
      for (const p of so.properties) {
        const n = p.name?.getText(cx.sf).replace(/["']/g, "");
        if (!n) continue;
        const kebab = n.replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();
        if (ts.isPropertyAssignment(p) && ts.isStringLiteral(p.initializer)) attrs.push({ name: `data-${kebab}`, form: "data", value: p.initializer.text, str: true });
        else if (ts.isPropertyAssignment(p) && ts.isIdentifier(p.initializer)) attrs.push({ name: `data-${kebab}`, form: "data", value: p.initializer.text });
        else if (ts.isShorthandPropertyAssignment(p)) attrs.push({ name: `data-${kebab}`, form: "data", value: p.name.text });
      }
    }
  }
  cx.count("use-render", true);
  st.blockers.push({ key: "polymorphic-render", severity: "rule", detail: `useRender with a render prop: one element per alternative (${tag} by default)`, loc: cx.loc(call) });
  return { k: "el", tag, tagKind: "host", rule: rule?.nsh, attrs, children: [], loc: cx.loc(call) };
}

function tagOf(cx: FileContext, tag: import("typescript").JsxTagNameExpression): Pick<Extract<JsxIR, { k: "el" }>, "tag" | "tagKind" | "module" | "rule"> {
  const text = tag.getText(cx.sf);
  if (ts.isIdentifier(tag) && /^[a-z]/.test(text)) {
    const rule = findPrimitive(cx.opts.packs, "#host", text);
    cx.count(`host:${text}`, !!rule);
    return { tag: text, tagKind: "host", rule: rule?.nsh };
  }
  if (/\.Provider$/.test(text)) {
    cx.count("provider", true);
    return { tag: text, tagKind: "provider" };
  }
  const r = cx.resolveRef(tag);
  if (!r) {
    cx.count("component", true);
    return { tag: text, tagKind: ts.isIdentifier(tag) && isPascal(text) ? "component" : "dynamic" };
  }
  const cat = cx.category(r.module);
  if (cat === "local") {
    cx.count("component", true);
    return { tag: text, tagKind: "component", module: r.module };
  }
  if (r.module === "react" && r.path === "Fragment") return { tag: text, tagKind: "fragment" };
  const rule = findPrimitive(cx.opts.packs, r.module, r.path);
  if (cat === "primitive" || rule) {
    cx.count(`primitive`, !!rule);
    return { tag: `${r.path}`, tagKind: "primitive", module: r.module, rule: rule ? `${rule.how}:${rule.nsh}` : undefined };
  }
  cx.count(`external:${cat}`, cat !== "external");
  return { tag: text, tagKind: "external", module: r.module };
}

/**
 * `const Comp = asChild ? Slot : "button"; <Comp ..>`: Radix's asChild (and
 * any tag chosen by a condition) renders the DOM tag by default; the other
 * branch (the child taking the props) is recorded as a rule.
 */
function polymorphicTag(cx: FileContext, tag: import("typescript").JsxTagNameExpression, st: BodyState): Pick<Extract<JsxIR, { k: "el" }>, "tag" | "tagKind" | "module" | "rule"> | undefined {
  if (!ts.isIdentifier(tag)) return undefined;
  const decl = cx.checker.getSymbolAtLocation(tag)?.valueDeclaration;
  if (!decl || !ts.isVariableDeclaration(decl) || !decl.initializer) return undefined;
  const init = unwrapExpr(decl.initializer);
  if (!ts.isConditionalExpression(init)) return undefined;
  const lit = [init.whenTrue, init.whenFalse].map(unwrapExpr).find((b) => ts.isStringLiteral(b)) as import("typescript").StringLiteral | undefined;
  if (!lit) return undefined;
  const other = [init.whenTrue, init.whenFalse].map(unwrapExpr).find((b) => b !== lit);
  st.blockers.push({ key: "polymorphic-render", severity: "rule", detail: `${tag.text} is ${cx.text(init, 80)}: one element per alternative (${lit.text} by default, ${other ? cx.text(other, 40) : "?"} when ${cx.text(init.condition, 40)})`, loc: cx.loc(tag) });
  const rule = findPrimitive(cx.opts.packs, "#host", lit.text);
  cx.count(`host:${lit.text}`, true);
  return { tag: lit.text, tagKind: "host", rule: rule?.nsh };
}

function element(cx: FileContext, e: import("typescript").JsxElement | import("typescript").JsxSelfClosingElement | import("typescript").JsxFragment, st: BodyState): JsxIR {
  if (ts.isJsxFragment(e)) {
    cx.count("fragment", true);
    return { k: "el", tag: "", tagKind: "fragment", attrs: [], children: children(cx, e.children, st), loc: cx.loc(e) };
  }
  const opening = ts.isJsxElement(e) ? e.openingElement : e;
  const tag = polymorphicTag(cx, opening.tagName, st) ?? tagOf(cx, opening.tagName);
  const attrs: AttrIR[] = [];
  for (const a of opening.attributes.properties) {
    if (ts.isJsxSpreadAttribute(a)) {
      attrs.push({ name: "...", form: "spread", value: cx.text(a.expression, 120) });
      cx.count("attr:spread", true);
      continue;
    }
    const name = a.name.getText(cx.sf);
    const init = a.initializer;
    const expr = init && ts.isJsxExpression(init) ? init.expression : undefined;
    // A library's component map (react-day-picker's `components`) is read whole (its icons).
    const value = init ? (ts.isStringLiteral(init) ? init.text : expr ? cx.text(expr, name === "components" || /^on[A-Z]/.test(name) ? 100000 : 300) : cx.text(init)) : "true";
    let form: AttrIR["form"];
    let cls: ClassIR | undefined;
    if (name === "className" || name === "class") {
      form = "class";
      cls = init && ts.isStringLiteral(init) ? { k: "lit", v: init.text } : expr ? classOf(cx, expr) : undefined;
    } else if (name === "style") form = "style";
    else if (name === "key") form = "key";
    else if (name === "ref") form = "ref";
    else if (name === "render") form = "render";
    else if (/^on[A-Z]/.test(name)) form = "handler";
    else if (name.startsWith("data-")) form = "data";
    else if (name.startsWith("aria-")) form = "aria";
    else if (!init || ts.isStringLiteral(init) || (expr && (ts.isLiteralExpression(expr) || expr.kind === ts.SyntaxKind.TrueKeyword || expr.kind === ts.SyntaxKind.FalseKeyword))) form = "literal";
    else form = expr && reads(expr, st.reactive).length ? "reactive" : "static";
    // A library's class map (react-day-picker's `classNames`): each key's classes.
    const map = name === "classNames" && expr && ts.isObjectLiteralExpression(expr) ? Object.fromEntries(expr.properties.filter(ts.isPropertyAssignment).map((p) => [p.name.getText(cx.sf), classOf(cx, p.initializer)])) : undefined;
    // JSX given to another component's prop (`tools={onNew && <ViewerTool/>}`, `start={<>..</>}`):
    // its elements, as a child's.
    const given = expr && (form === "static" || form === "reactive") && containsJsx(expr) ? (jsxOf(cx, expr, st) ?? undefined) : undefined;
    attrs.push({ name, form, value, class: cls, ...(map ? { classes: map } : {}), ...(init && ts.isStringLiteral(init) ? { str: true } : {}), ...(given ? { jsx: given } : {}) });
    cx.count(`attr:${form}`, !(cls && cls.k === "dyn"));
  }
  let kids = ts.isJsxElement(e) ? children(cx, e.children, st) : [];
  // base-ui's render composition (`<Trigger render={<Button />}>Open</Trigger>`): the element the
  // part renders as gets the part's children. Static JSX merges here, at compile time, into the
  // innermost element a chain of render attributes names; a Rust component cannot merge children
  // into a slot's element at run time.
  const renderAttr = attrs.find((a) => a.form === "render");
  const renderInit = opening.attributes.properties.find((a): a is import("typescript").JsxAttribute => ts.isJsxAttribute(a) && a.name.getText(cx.sf) === "render")?.initializer;
  const renderExpr = renderInit && ts.isJsxExpression(renderInit) && renderInit.expression ? unwrapExpr(renderInit.expression) : undefined;
  if (renderAttr && renderExpr && (ts.isJsxElement(renderExpr) || ts.isJsxSelfClosingElement(renderExpr))) {
    renderAttr.jsx = mergeRenderChildren(element(cx, renderExpr, st), kids);
    if (kids.length) cx.count("render-merge", true);
    kids = [];
  }
  return { k: "el", ...tag, attrs, children: kids, loc: cx.loc(e) };
}

/** `children` merged into `el`, or into the element its own static `render` names (recursively),
 * after the children it has; the rendered element keeps its own. */
export function mergeRenderChildren(el: JsxIR, kids: JsxIR[]): JsxIR {
  if (!kids.length || el.k !== "el") return el;
  const inner = el.attrs.find((a) => a.form === "render" && a.jsx);
  if (inner && !el.children.length) return { ...el, attrs: el.attrs.map((a) => (a === inner ? { ...a, jsx: mergeRenderChildren(a.jsx!, kids) } : a)) };
  return { ...el, children: [...el.children, ...kids] };
}

/** JSX text as React reads it: each line's indentation and trailing space dropped except on the
 * text's first and last lines (spaces beside an expression on the same line are kept), lines
 * joined by one space, empty lines gone. */
export function jsxText(raw: string): string {
  const lines = raw.split(/\r\n|\n|\r/);
  const out: string[] = [];
  lines.forEach((line, i) => {
    let l = line.replace(/\t/g, " ");
    if (i > 0) l = l.replace(/^ +/, "");
    if (i < lines.length - 1) l = l.replace(/ +$/, "");
    if (l) out.push(l);
  });
  return out.join(" ").replace(/ {2,}/g, " ");
}

function children(cx: FileContext, nodes: import("typescript").NodeArray<import("typescript").JsxChild>, st: BodyState): JsxIR[] {
  const out: JsxIR[] = [];
  nodes.forEach((c, i) => {
    if (ts.isJsxText(c)) {
      const v = jsxText(c.text);
      // A space between two values on a line (`{count} {label}`) is JSX's text too.
      const between = !/\n/.test(c.text) && c.text.length > 0 && ts.isJsxExpression(nodes[i - 1] ?? c) && ts.isJsxExpression(nodes[i + 1] ?? c);
      if (v.trim() || between) {
        out.push({ k: "text", v });
        cx.count("text", true);
      }
    } else if (ts.isJsxExpression(c)) {
      if (c.expression) out.push(childExpr(cx, c.expression, st));
    } else {
      out.push(element(cx, c, st));
    }
  });
  return out;
}

function childExpr(cx: FileContext, e: Expression, st: BodyState): JsxIR {
  e = unwrapExpr(e);
  const loc = cx.loc(e);
  const text = cx.text(e, 100000);
  if (ts.isJsxElement(e) || ts.isJsxSelfClosingElement(e) || ts.isJsxFragment(e)) return element(cx, e, st);
  if (ts.isConditionalExpression(e)) {
    cx.count("cond", true);
    return { k: "expr", form: "cond", text: cx.text(e.condition, 200), then: childExpr(cx, e.whenTrue, st), else: childExpr(cx, e.whenFalse, st), loc };
  }
  if (ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) {
    cx.count("and", true);
    return { k: "expr", form: "and", text: cx.text(e.left, 200), then: childExpr(cx, e.right, st), loc };
  }
  if (ts.isBinaryExpression(e) && (e.operatorToken.kind === ts.SyntaxKind.BarBarToken || e.operatorToken.kind === ts.SyntaxKind.QuestionQuestionToken)) {
    cx.count("or", true);
    return { k: "expr", form: "or", text: cx.text(e.left, 200), else: childExpr(cx, e.right, st), loc };
  }
  if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && ["map", "flatMap"].includes(e.expression.name.text) && e.arguments[0] && (ts.isArrowFunction(e.arguments[0]) || ts.isFunctionExpression(e.arguments[0]))) {
    const f = e.arguments[0] as import("typescript").ArrowFunction;
    const body = ts.isBlock(f.body) ? f.body.statements.find(ts.isReturnStatement)?.expression : f.body;
    const inner = body ? jsxOf(cx, body, st) : null;
    const key = inner && inner.k === "el" ? inner.attrs.find((a) => a.name === "key")?.value : undefined;
    cx.count("map", !!inner);
    return { k: "expr", form: "map", text: cx.text(e.expression.expression, 100000), body: inner ?? undefined, key, params: f.parameters.map((p) => p.name.getText(cx.sf)), loc };
  }
  // `Array.from({ length: n }, (_, i) => <X />)`: a list of n, as a map.
  if (ts.isCallExpression(e) && ts.isPropertyAccessExpression(e.expression) && cx.text(e.expression) === "Array.from" && e.arguments[1] && (ts.isArrowFunction(e.arguments[1]) || ts.isFunctionExpression(e.arguments[1]))) {
    const f = e.arguments[1] as import("typescript").ArrowFunction;
    const body = ts.isBlock(f.body) ? f.body.statements.find(ts.isReturnStatement)?.expression : f.body;
    const inner = body ? jsxOf(cx, body, st) : null;
    const key = inner && inner.k === "el" ? inner.attrs.find((a) => a.name === "key")?.value : undefined;
    cx.count("map", !!inner);
    return { k: "expr", form: "map", text: cx.text(e.arguments[0], 200), body: inner ?? undefined, key, loc };
  }
  // A child naming an element local (`{more}`): the local's JSX, made where it is placed (React
  // makes an element per place too).
  if (ts.isIdentifier(e)) {
    const l = st.locals.find((x) => x.name === e.text && x.form === "element" && x.jsx);
    if (l?.jsx) return l.jsx;
  }
  if ((ts.isIdentifier(e) && e.text === "children") || (ts.isPropertyAccessExpression(e) && e.name.text === "children")) {
    cx.count("children", true);
    return { k: "expr", form: "children", text, loc };
  }
  if (ts.isCallExpression(e) && containsJsxReturning(cx, e)) {
    cx.count("call", true);
    return { k: "expr", form: "call", text, loc };
  }
  if (containsJsx(e)) return { k: "expr", form: "unknown", ...cx.unknown("jsx child expression", e), text } as JsxIR;
  const r = reads(e, st.reactive);
  cx.count(r.length ? "reactive" : "value", true);
  return { k: "expr", form: r.length ? "reactive" : "value", text, loc };
}

function containsJsxReturning(cx: FileContext, call: import("typescript").CallExpression): boolean {
  const t = cx.checker.getTypeAtLocation(call);
  return /Element|ReactNode/.test(cx.checker.typeToString(t));
}

/** A className expression → ClassIR. */
export function classOf(cx: FileContext, e: Expression): ClassIR {
  e = unwrapExpr(e);
  if (ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e)) return { k: "lit", v: e.text };
  if (ts.isCallExpression(e)) {
    if (cx.isClassHelper(e.expression)) return { k: "cn", fn: cx.text(e.expression), args: e.arguments.map((a) => classOf(cx, a)) };
    const callee = ts.isIdentifier(e.expression) ? e.expression.text : "";
    if (/Variants$|^variants$/.test(callee) || cx.isVariantHelper(e.expression)) return { k: "variants", fn: callee, args: e.arguments.map((a) => cx.text(a, 200)).join(", ") };
  }
  if (ts.isConditionalExpression(e)) return { k: "cond", test: cx.text(e.condition, 200), then: classOf(cx, e.whenTrue), else: classOf(cx, e.whenFalse) };
  if (ts.isBinaryExpression(e) && e.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) return { k: "cond", test: cx.text(e.left, 200), then: classOf(cx, e.right) };
  if (ts.isTemplateExpression(e)) {
    const parts: ClassIR[] = [];
    if (e.head.text) parts.push({ k: "lit", v: e.head.text });
    for (const span of e.templateSpans) {
      parts.push(classOf(cx, span.expression));
      if (span.literal.text) parts.push({ k: "lit", v: span.literal.text });
    }
    return { k: "tpl", parts };
  }
  if (ts.isIdentifier(e)) {
    // A module constant holding a class string (`const phoneSheetRow = "in-data-phone-sheet:min-h-11"`,
    // imported or the file's own): its classes.
    let sym = cx.checker.getSymbolAtLocation(e);
    if (sym && sym.flags & ts.SymbolFlags.Alias) sym = cx.checker.getAliasedSymbol(sym);
    const decl = sym?.valueDeclaration;
    if (decl && ts.isVariableDeclaration(decl) && decl.initializer && ts.getCombinedNodeFlags(decl) & ts.NodeFlags.Const && ts.isSourceFile(decl.parent.parent.parent)) {
      const init = unwrapExpr(decl.initializer);
      if (ts.isStringLiteral(init) || ts.isNoSubstitutionTemplateLiteral(init)) return { k: "lit", v: init.text };
    }
    // A const of the component's body holding classes (`const box = cn(..)`, `const ring = ".."`):
    // its classes where it is read (they read the body's names, as they would there).
    if (decl && ts.isVariableDeclaration(decl) && decl.initializer && ts.isIdentifier(decl.name) && ts.getCombinedNodeFlags(decl) & ts.NodeFlags.Const && !ts.isSourceFile(decl.parent.parent.parent) && decl.getSourceFile() === cx.sf) {
      const init = unwrapExpr(decl.initializer);
      if (ts.isStringLiteral(init) || ts.isNoSubstitutionTemplateLiteral(init)) return { k: "lit", v: init.text };
      if (ts.isCallExpression(init) && ts.isIdentifier(init.expression) && /^(cn|clsx|cx)$/.test(init.expression.text) && !init.arguments.some((a) => a === e)) return classOf(cx, init);
    }
  }
  if (ts.isIdentifier(e) || ts.isPropertyAccessExpression(e)) return { k: "ref", name: cx.text(e) };
  if (ts.isElementAccessExpression(e)) {
    // A module constant object of class strings read with a literal key
    // (`dialogStickyFooter["dialog-footer"]`, imported or the file's own): that string's classes.
    const key = unwrapExpr(e.argumentExpression);
    if (ts.isIdentifier(e.expression) && (ts.isStringLiteral(key) || ts.isNoSubstitutionTemplateLiteral(key))) {
      let sym = cx.checker.getSymbolAtLocation(e.expression);
      if (sym && sym.flags & ts.SymbolFlags.Alias) sym = cx.checker.getAliasedSymbol(sym);
      const decl = sym?.valueDeclaration;
      if (decl && ts.isVariableDeclaration(decl) && decl.initializer && ts.getCombinedNodeFlags(decl) & ts.NodeFlags.Const && ts.isSourceFile(decl.parent.parent.parent)) {
        const init = unwrapExpr(decl.initializer);
        if (ts.isObjectLiteralExpression(init)) {
          for (const p of init.properties) {
            if (!ts.isPropertyAssignment(p)) continue;
            const name = ts.isStringLiteral(p.name) || ts.isIdentifier(p.name) ? p.name.text : undefined;
            const v = unwrapExpr(p.initializer);
            if (name === key.text && (ts.isStringLiteral(v) || ts.isNoSubstitutionTemplateLiteral(v))) return { k: "lit", v: v.text };
          }
        }
      }
    }
    // A module constant record of class strings read by a key that is not a literal
    // (`marks[tone]`, `(grey ? greyMarks : marks)[tone]`): each entry's classes while the key is its
    // name, a choice of records the choice's condition over each.
    const recordOf = (x: import("typescript").Expression): ClassIR | undefined => {
      x = unwrapExpr(x);
      if (ts.isConditionalExpression(x)) {
        const a = recordOf(x.whenTrue);
        const b = recordOf(x.whenFalse);
        return a && b ? { k: "cond", test: cx.text(x.condition, 200), then: a, else: b } : undefined;
      }
      if (!ts.isIdentifier(x)) return undefined;
      let sym = cx.checker.getSymbolAtLocation(x);
      if (sym && sym.flags & ts.SymbolFlags.Alias) sym = cx.checker.getAliasedSymbol(sym);
      const decl = sym?.valueDeclaration;
      if (!(decl && ts.isVariableDeclaration(decl) && decl.initializer && ts.getCombinedNodeFlags(decl) & ts.NodeFlags.Const && ts.isSourceFile(decl.parent.parent.parent))) return undefined;
      const init = unwrapExpr(decl.initializer);
      if (!ts.isObjectLiteralExpression(init)) return undefined;
      const args: ClassIR[] = [];
      for (const p of init.properties) {
        if (!ts.isPropertyAssignment(p)) return undefined;
        const name = ts.isStringLiteral(p.name) || ts.isIdentifier(p.name) ? p.name.text : undefined;
        const v = unwrapExpr(p.initializer);
        if (name === undefined || !(ts.isStringLiteral(v) || ts.isNoSubstitutionTemplateLiteral(v))) return undefined;
        args.push({ k: "cond", test: `${cx.text(e.argumentExpression)} === ${JSON.stringify(name)}`, then: { k: "lit", v: v.text } });
      }
      return { k: "cn", fn: "record", args };
    };
    if (ts.isIdentifier(unwrapExpr(e.argumentExpression))) {
      const r = recordOf(e.expression);
      if (r) return r;
    }
    return { k: "map", map: cx.text(e.expression), key: cx.text(e.argumentExpression) };
  }
  // clsx's object form (`{ "size-2.5": indicator === "dot" }`): each key's classes under its value.
  if (ts.isObjectLiteralExpression(e) && e.properties.every((p) => ts.isPropertyAssignment(p) && (ts.isStringLiteral(p.name) || ts.isIdentifier(p.name)))) {
    return { k: "cn", fn: "clsx", args: e.properties.map((p) => {
      const a = p as import("typescript").PropertyAssignment;
      return { k: "cond", test: cx.text(a.initializer, 200), then: { k: "lit", v: (a.name as import("typescript").StringLiteral).text } } as ClassIR;
    }) };
  }
  return { k: "dyn", text: cx.text(e, 200) };
}

/** Every literal class string in a ClassIR, with whether it is conditional. */
export function classLiterals(c: ClassIR | undefined, conditional = false, out: { v: string; conditional: boolean }[] = []) {
  if (!c) return out;
  switch (c.k) {
    case "lit":
      out.push({ v: c.v, conditional });
      break;
    case "cn":
      c.args.forEach((a) => classLiterals(a, conditional, out));
      break;
    case "cond":
      classLiterals(c.then, true, out);
      classLiterals(c.else, true, out);
      break;
    case "tpl":
      c.parts.forEach((p) => classLiterals(p, conditional, out));
      break;
  }
  return out;
}

/** Whether statements return from inside a nested block (an early return in an `if`). */
function containsReturnIn(stmts: readonly import("typescript").Statement[]): boolean {
  let found = false;
  const visit = (n: Node) => {
    if (found || ts.isFunctionLike(n)) return;
    if (ts.isReturnStatement(n)) found = true;
    else ts.forEachChild(n, visit);
  };
  stmts.forEach(visit);
  return found;
}

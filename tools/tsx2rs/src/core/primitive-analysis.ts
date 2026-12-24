// Sorts every DOM site (dom-uses.ts) and library use into three kinds, maps
// each to a primitive (primitives.json), and re-estimates the classification
// as if the components used only the primitive layer.
//
//   a  wrong even on the web: components finding each other through the DOM
//      (queries for parts, walking up to an ancestor, reading attributes set
//      for CSS, writing styles, watching mutations). Refactor: props, context,
//      callbacks. Gone after the refactor.
//   b  a real platform need (measure, scroll, focus, press outside, keys,
//      timers, environment, ...): a primitive, lowered by rule.
//   c  reimplementing a platform component (a virtual scroller, a text clamp,
//      an editor, a highlighter, a markdown renderer): a component primitive;
//      the code moves into the primitive's web implementation.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { classify, type Classification } from "./classify.ts";
import type { DomUse } from "./dom-uses.ts";
import type { Blocker, FileIR } from "./ir.ts";
import type { Project } from "./program.ts";
import { ts } from "./ts.ts";

export interface Primitive {
  name: string;
  /** rn: React Native core; rn-desktop: react-native-macos/windows; rn-community: an established community library. */
  origin: "rn" | "rn-desktop" | "rn-community";
  /** The API it copies, by name. */
  source: string;
  group: string;
  /** The React Native API it copies, or "none". */
  rn: string;
  /** Where nsh's semantics differ from RN's. */
  differs: string;
  api: string;
  web: string;
  nsh: string;
  absorbs: string[];
  events?: string[];
  item?: Item;
}

const catalogue = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "primitives.json"), "utf8"));
export const primitives: Primitive[] = catalogue.primitives;
/** Candidates removed as smells: where their work goes. */
export const removed: { name: string; class: string; goesTo: string; why: string }[] = catalogue.removed;
/** DOM libraries: rebuilt from primitives, or kept as a rich-content primitive. */
export const rebuild: { name: string; verdict: string; from: string; note: string }[] = catalogue.rebuild;
/** Where a primitive ships: a registry item of its own. */
export type Item = { name: string; type: string };

export interface Reimplementation {
  file: string;
  decls?: string[];
  primitive: string;
  what: string;
  /** "library": stays the library's own code, written over primitives, and generated; default: moved into the primitive. */
  fate?: "primitive" | "library";
}

export interface PrimitiveOptions {
  reimplementations: Reimplementation[];
  /** Module (or prefix ending in "/") → the component primitive its integration moves behind. */
  libraries: Record<string, string>;
  /** Hooks (by name) that are a library's or built on the DOM: their blockers go with the primitive layer. */
  domHooks?: string[];
  /** Count the library's own code over primitives as moved into primitives (the first proposal). */
  rebuildAsPrimitive?: boolean;
  /** The registry's component files (prefixes): handled by pack rules, outside the lint; `own` are the library's own items. */
  registry?: { include: string[]; own: string[] };
  /** Declarations moved to another kind and primitive. */
  reclassify?: { file: string; decls: string[]; kind: Kind; primitive: string }[];
}

/** a, b, c as above; r: in the registry's components, handled by pack rules (outside the lint). */
export type Kind = "a" | "b" | "c" | "r";

export interface Site extends DomUse {
  kind: Kind;
  primitive: string;
  /** For kind a: the refactor. */
  refactor?: string;
}

const focusSelector = /tabindex|\[role=(option|radio|menuitem|tab)|contenteditable|:focus-visible|a\[href\]|button[,:\s"']|input,|\[cmdk-|focusable|enabled|skip/i;

const refactors: Record<string, string> = {
  part: "part lookup (`[data-slot=x]`): the part registers with its owner through context, or the owner renders it and keeps a ref",
  ancestor: "walking up (`closest`, `parentElement`): the ancestor provides what is needed through context",
  "id-lookup": "lookup by id or `aria-controls`: pass the ref or a callback through context",
  "attribute-read": "reading attributes set for CSS (`dataset`, `getAttribute`): the state as a prop or context value",
  "dom-write": "writing attributes or inline styles: state, rendered as props and classes",
  mutation: "`MutationObserver` on another component: the owner reports changes through a callback or a store",
  "synthetic-event": "dispatching synthetic events into another component: call its handler through a ref or context",
  "from-dom": "deriving data from the rendered DOM (`textContent`, headings, children): derive it from the source data",
};

function refactorOf(u: DomUse): string {
  const a = u.arg ?? "";
  if (u.purpose === "mutation-observer") return "mutation";
  if (u.purpose === "synthetic-event") return "synthetic-event";
  if (u.purpose === "inline-style" || /^(setAttribute|removeAttribute|toggleAttribute|classList)$/.test(u.name)) return "dom-write";
  if (u.purpose === "attributes") return u.name === "escape" ? "id-lookup" : "attribute-read";
  if (u.purpose === "dom-build" || u.purpose === "query-children") return "from-dom";
  if (/aria-controls|getElementById|#[a-z]/.test(a) || u.name === "getElementById") return "id-lookup";
  if (u.purpose === "query-ancestor") return "ancestor";
  if (/data-slot|data-[a-z-]+|:scope/.test(a)) return "part";
  return "from-dom";
}

function listenerPrimitive(u: DomUse): string {
  const type = (u.arg ?? "").replace(/^["'`]|["'`]$/g, "");
  for (const p of primitives) {
    for (const e of p.events ?? []) {
      const [ev, target] = e.split("@");
      if (ev === type && (!target || target === "document")) {
        if (target) return p.name;
        if (!target) return p.name;
      }
    }
  }
  return type ? `(listener: ${type})` : "(listener: dynamic type)";
}

function siteOf(u: DomUse, reimpl: Map<string, string>, declsWith: (decl: string, purpose: string) => boolean): Site {
  const r = reimpl.get(`${u.file}#${u.decl}`) ?? reimpl.get(`${u.file}#*`);
  if (r) return { ...u, kind: "c", primitive: r };
  const byPurpose = (purpose: string) => primitives.find((p) => p.absorbs.includes(purpose))?.name ?? `(${purpose})`;
  switch (u.purpose) {
    case "query-selector":
    case "query-ancestor":
    case "query-children":
    case "attributes":
    case "dom-build":
    case "mutation-observer":
    case "synthetic-event":
      if (focusSelector.test(u.arg ?? "")) return { ...u, kind: "b", primitive: "Modal / Overlay" };
      return { ...u, kind: "a", primitive: "(props, context, callbacks)", refactor: refactorOf(u) };
    case "inline-style":
      if (declsWith(u.decl, "pointer")) return { ...u, kind: "b", primitive: "Animated" };
      return { ...u, kind: "a", primitive: "(props, context, callbacks)", refactor: "dom-write" };
    case "measure":
      return { ...u, kind: "b", primitive: declsWith(u.decl, "resize-observer") ? "onLayout" : "element nodes: getBoundingClientRect, offset*, focus, blur" };
    case "listener":
      return { ...u, kind: "b", primitive: listenerPrimitive(u) };
    case "event-object":
      if (/^(key|code|metaKey|ctrlKey|shiftKey|altKey|isComposing)$/.test(u.name)) return { ...u, kind: "b", primitive: "onKeyDown / keyDownEvents" };
      return { ...u, kind: "b", primitive: "(event fields: the primitive's own event; propagation calls drop)" };
    case "text-highlight":
      return { ...u, kind: "b", primitive: "useTextSelection" };
    case "fullscreen":
      return { ...u, kind: "b", primitive: "(window mode: current_window().set_mode)" };
    default:
      return { ...u, kind: "b", primitive: byPurpose(u.purpose) };
  }
}

/** A library's primitive for a module, or undefined. */
export function libraryPrimitive(libraries: Record<string, string>, module: string): string | undefined {
  if (libraries[module]) return libraries[module];
  for (const [k, v] of Object.entries(libraries)) if (k.endsWith("/") && module.startsWith(k)) return v;
  return undefined;
}

/** `file#decl` of every top-level declaration that uses a name imported from a mapped library → its primitive. */
export function libraryDecls(project: Project, libraries: Record<string, string>): Map<string, string> {
  const out = new Map<string, string>();
  for (const sf of project.files) {
    const imported = new Map<string, string>();
    for (const st of sf.statements) {
      if (!ts.isImportDeclaration(st) || !ts.isStringLiteral(st.moduleSpecifier)) continue;
      const prim = libraryPrimitive(libraries, st.moduleSpecifier.text);
      if (!prim || prim.startsWith("(pure")) continue;
      const c = st.importClause;
      if (c?.name) imported.set(c.name.text, prim);
      const nb = c?.namedBindings;
      if (nb && ts.isNamespaceImport(nb)) imported.set(nb.name.text, prim);
      else if (nb) for (const el of nb.elements) imported.set(el.name.text, prim);
    }
    if (!imported.size) continue;
    const rel = project.rel(sf.fileName);
    for (const st of sf.statements) {
      if (ts.isImportDeclaration(st)) continue;
      const names: string[] = [];
      if ((ts.isFunctionDeclaration(st) || ts.isClassDeclaration(st) || ts.isInterfaceDeclaration(st) || ts.isTypeAliasDeclaration(st)) && st.name) names.push(st.name.text);
      else if (ts.isVariableStatement(st)) for (const d of st.declarationList.declarations) if (ts.isIdentifier(d.name)) names.push(d.name.text);
      if (!names.length) continue;
      let hit: string | undefined;
      const visit = (x: import("typescript").Node) => {
        if (hit) return;
        if (ts.isIdentifier(x) && imported.has(x.text)) hit = imported.get(x.text);
        ts.forEachChild(x, visit);
      };
      visit(st);
      if (hit) for (const n of names) out.set(`${rel}#${n}`, hit);
    }
  }
  return out;
}

export interface Lines {
  /** Generated as is, with rules, override: the classification of what stays generated. */
  classification: Classification;
  /** Moved into a component primitive (written per platform). */
  primitive: number;
  /** The registry's shadcn components: mapped to nsh-base by pack rules. */
  registry: number;
  /** The library's own registry components: mapped by its pack, with hand-written nsh counterparts. */
  registryOwn: number;
}

export interface PrimitiveAnalysis {
  sites: Site[];
  /** `file#decl` (or `file#*`) → component primitive, for kind c. */
  reimpl: Map<string, string>;
  /** Keys of `reimpl` that stay the library's own code (over primitives) and are generated. */
  rebuilt: Set<string>;
  /** Lines of the declarations moved into primitives. */
  cLines: number;
  before: Classification;
  /** After the refactor: a sites gone, b sites rules, c declarations moved into primitives, registry files by pack rules. */
  after: Lines;
  /** As `after`, with children inspection (`React.Children`, `cloneElement`, `isValidElement`) refactored to explicit slots too. */
  afterSlots: Lines;
}

/** Blockers the primitive layer removes: DOM uses, libraries, and the hooks the options name (a library's, or the project's built on the DOM). */
export function primitiveBlocker(opts: PrimitiveOptions): (key: string) => boolean {
  const hooks = new Set((opts.domHooks ?? []).map((h) => `hook-${h}`));
  return (key) => /^dom-/.test(key) || key === "external-library" || hooks.has(key);
}

export function inRegistry(opts: PrimitiveOptions, file: string): "shadcn" | "own" | undefined {
  if (!opts.registry || !opts.registry.include.some((p) => file.startsWith(p))) return undefined;
  return opts.registry.own.includes(file) ? "own" : "shadcn";
}

export function analyzePrimitives(project: Project, uses: DomUse[], irs: FileIR[], opts: PrimitiveOptions): PrimitiveAnalysis {
  const reimpl = new Map<string, string>();
  const rebuilt = new Set<string>();
  for (const r of opts.reimplementations) {
    const keys = r.decls ? r.decls.map((d) => `${r.file}#${d}`) : [`${r.file}#*`];
    for (const k of keys) {
      reimpl.set(k, r.primitive);
      if (r.fate === "library" && !opts.rebuildAsPrimitive) rebuilt.add(k);
    }
  }
  for (const [k, v] of libraryDecls(project, opts.libraries)) {
    if (reimpl.has(k)) continue;
    reimpl.set(k, v);
    if (v.startsWith("(registry") && !opts.rebuildAsPrimitive) rebuilt.add(k);
  }
  const reclass = new Map<string, { kind: Kind; primitive: string }>();
  for (const r of opts.reclassify ?? []) for (const d of r.decls) reclass.set(`${r.file}#${d}`, { kind: r.kind, primitive: r.primitive });
  const purposesByDecl = new Map<string, Set<string>>();
  for (const u of uses) {
    const k = `${u.file}#${u.decl}`;
    if (!purposesByDecl.has(k)) purposesByDecl.set(k, new Set());
    purposesByDecl.get(k)!.add(u.purpose);
  }
  const sites = uses.map((u): Site => {
    const reg = inRegistry(opts, u.file);
    if (reg) return { ...u, kind: "r", primitive: reg === "own" ? "(the library's own registry component: its pack)" : "(shadcn registry component: shadcn pack rule)" };
    const re = reclass.get(`${u.file}#${u.decl}`);
    if (re) return { ...u, ...re };
    return siteOf(u, reimpl, (decl, purpose) => !!purposesByDecl.get(`${u.file}#${decl}`)?.has(purpose));
  });
  const before = classify(irs);
  // Kind c moved into a primitive; the library's own code over primitives stays and is generated.
  const isC = (file: string, decl: string) => {
    if (inRegistry(opts, file)) return false;
    const k = reimpl.has(`${file}#${decl}`) ? `${file}#${decl}` : reimpl.has(`${file}#*`) ? `${file}#*` : undefined;
    return !!k && !rebuilt.has(k);
  };
  let cLines = 0;
  for (const ir of irs) for (const d of ir.decls) if (d.kind !== "unknown" && isC(ir.file, d.name)) cLines += d.loc.end - d.loc.line + 1;
  const isPrimitive = primitiveBlocker(opts);
  const scenario = (slots: boolean): Lines => {
    let primitive = 0;
    let registry = 0;
    let registryOwn = 0;
    const moved: FileIR[] = [];
    for (const ir of irs) {
      const reg = inRegistry(opts, ir.file);
      if (reg === "shadcn") {
        registry += ir.lines;
        continue;
      }
      if (reg === "own") {
        registryOwn += ir.lines;
        continue;
      }
      let removed = 0;
      const decls = ir.decls.flatMap((d) => {
        if (d.kind === "unknown") return [d];
        if (isC(ir.file, d.name)) {
          removed += d.loc.end - d.loc.line + 1;
          return [];
        }
        if (!("blockers" in d)) return [d];
        const blockers: Blocker[] = [];
        for (const b of d.blockers) {
          if (isPrimitive(b.key)) {
            // a: refactored away; b and libraries: a primitive (or a pack rule), lowered by rule.
            if (b.key === "dom-query") continue;
            blockers.push({ ...b, key: "primitive", severity: "rule" });
          } else if (slots && /^react-(Children|cloneElement|isValidElement)$/.test(b.key)) continue;
          else blockers.push(b);
        }
        return [{ ...d, blockers } as typeof d];
      });
      primitive += removed;
      moved.push({ ...ir, lines: ir.lines - removed, decls });
    }
    return { classification: classify(moved), primitive, registry, registryOwn };
  };
  return { sites, reimpl, rebuilt, cLines, before, after: scenario(false), afterSlots: scenario(true) };
}

export { refactors };

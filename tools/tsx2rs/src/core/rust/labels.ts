// Labels: agentui's `type XLabels = { more: string;
// lines: (n: number) => string }` with its defaults in a module const
// (`const defaultLabels: XLabels = {..}`), taken as `labels?:
// Partial<XLabels>` and read as `{ ...defaultLabels, ...labels }`.
//
// In Rust the type is one data struct whose fields default to agentui's
// defaults (`#[prop(default = ..)]`, so a TSX caller's partial object fills
// the rest, and `impl Default`, so a Rust caller writes `XLabels { more:
// "..".into(), ..Default::default() }`); a function field is a
// `crate::func::Func<dyn Fn(A) -> R>`. The prop is the whole struct, its
// default agentui's: the merge is the prop as it is, nothing at run time.
import type { FileIR, RustType } from "../ir.ts";

export interface LabelsField {
  /** The TS key (`longRunMore`). */
  ts: string;
  /** The Rust field (`long_run_more`). */
  field: string;
  /** The field's Rust type as declared (`SharedString`, `crate::func::Func<dyn Fn(f64) -> SharedString>`). */
  rust: string;
  /** As the translator reads it: a function's `dyn Fn(f64) -> SharedString`, else `rust`. */
  read: string;
  /** A function label's arguments and result. */
  fn?: { args: string[]; ret: string };
}

export interface LabelsDef {
  name: string;
  /** The module const holding agentui's defaults, and its source (for an intersection of labels
   * without one of its own, the first of `sources`, named for its doc). */
  defaults: { name: string; init: string };
  fields: LabelsField[];
  /** Where each field's default comes from, in order: a module const's object literal (its own,
   * or one of a part of the intersection), or another module's labels struct (its `Default`). */
  sources: LabelsSource[];
  /** The context that gives it (`createContext<XLabels>(defaultLabels)`): its readers merge their
   * own (a prop's `Partial<XLabels>`, the partial struct) over the provider's, level by level. */
  context?: string;
}

export type LabelsSource = { kind: "const"; name: string; init: string; fields: string[] } | { kind: "struct"; path: string; fields: string[] };

/** Another module's labels type this file imports (`CodeBlockLabels` from `@/components/ui/code-block`):
 * the Rust path of its struct and its fields (TS names). Set per file by the emitter. */
export type LabelsImports = (typeName: string) => { path: string; fields: string[] } | undefined;
const importsOf = new WeakMap<FileIR, LabelsImports>();
export function setLabelsImports(file: FileIR, f: LabelsImports) {
  importsOf.set(file, f);
}

type Def = NonNullable<RustType["defines"]>[number];

const split = (m: string) => [m.slice(0, m.indexOf(":")).trim(), m.slice(m.indexOf(":") + 1).trim()];
const camel = (k: string) => k.replace(/^r#/, "").replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());

function defs(file: FileIR): Map<string, Def> {
  const out = new Map<string, Def>();
  const add = (t: RustType | undefined) => {
    for (const d of [...(t?.defines ?? []), ...(t?.nested ?? [])]) if (!out.has(d.name)) out.set(d.name, d);
  };
  for (const d of file.decls) {
    if (d.kind === "type" || d.kind === "const") add(d.type);
    if (d.kind === "component") for (const p of d.props) add(p.type);
  }
  return out;
}

const cache = new WeakMap<FileIR, Map<string, LabelsDef | null>>();

/** The labels struct `name` of `file` (or `Partial<name>`'s, named `PartialX`), if it is one: a
 * struct of text and functions with a module const of its defaults, which no context gives. */
export function labelsOf(file: FileIR, name: string): LabelsDef | undefined {
  let m = cache.get(file);
  if (!m) cache.set(file, (m = new Map()));
  if (m.has(name)) return m.get(name) ?? undefined;
  const r = find(file, name);
  m.set(name, r ?? null);
  return r;
}

/** A prop typed `Partial<XLabels & ViewerLabels>` (a viewer's labels with its frame's): the prop's
 * struct, and the labels types it joins. */
function joinedProp(file: FileIR, by: (p: { ts: string; type: RustType }) => boolean): { def: Def; names: string[] } | undefined {
  for (const d of file.decls) {
    if (d.kind !== "component") continue;
    for (const p of d.props) {
      const m = p.ts.match(/^Partial<\s*([A-Z]\w*Labels(?:\s*&\s*[A-Z]\w*Labels)+)\s*>(?:\s*\|\s*undefined)?$/);
      if (!m || !by(p)) continue;
      const def = [...(p.type.defines ?? [])].find((x) => x.kind === "struct");
      if (def) return { def, names: m[1].split("&").map((x) => x.trim()) };
    }
  }
  return undefined;
}

function find(file: FileIR, name: string): LabelsDef | undefined {
  // `Partial<A & B>`'s anonymous struct: A's labels, joined (below).
  const asProp = joinedProp(file, (p) => (p.type.rust.match(/^Option<(.*)>$/)?.[1] ?? p.type.rust) === name);
  if (asProp) return labelsOf(file, asProp.names[0]);
  // A, joined with the labels a prop takes beside it: one struct of all their fields, each from
  // where its part keeps its default.
  const joined = joinedProp(file, (p) => p.ts.includes(`<${name} &`) || p.ts.includes(`<${name}&`));
  if (joined) {
    const own = defs(file).get(name);
    const fields: LabelsField[] = [];
    for (const mem of joined.def.members) {
      const [k, t0] = split(mem);
      const t = t0.replace(/^Option<(.*)>$/, "$1");
      const cb = t.match(/^Callback<\((.*?),?\), (.+)>$/);
      if (cb) {
        const args = cb[1] ? cb[1].split(/,\s*/).map(js) : [];
        const ret = js(cb[2]);
        const f = `dyn Fn(${args.join(", ")})${ret === "()" ? "" : ` -> ${ret}`}`;
        fields.push({ ts: camel(k), field: k, rust: `crate::func::Func<${f}>`, read: f, fn: { args, ret } });
        continue;
      }
      if (!/^(SharedString|f64|bool)$/.test(t)) return undefined;
      fields.push({ ts: camel(k), field: k, rust: t, read: t });
    }
    const left = new Set(fields.map((f) => f.ts));
    const sources: LabelsSource[] = [];
    const ownKeys = (own?.kind === "struct" ? own.members : []).map((m) => camel(split(m)[0]));
    const c = file.decls.find((d) => d.kind === "const" && d.form === "value" && d.type.rust === name && d.init?.trim().startsWith("{"));
    if (c?.kind === "const") {
      sources.push({ kind: "const", name: c.name, init: c.init!, fields: ownKeys.filter((k) => left.has(k)) });
      for (const k of ownKeys) left.delete(k);
    }
    const imp = importsOf.get(file);
    for (const n of joined.names.slice(1)) {
      const o = imp?.(n);
      if (!o) continue;
      const covers = o.fields.filter((k) => left.has(k));
      for (const k of covers) left.delete(k);
      if (covers.length) sources.push({ kind: "struct", path: o.path, fields: covers });
    }
    if (left.size || !c || c.kind !== "const") return undefined;
    return { name, defaults: { name: c.name, init: c.init! }, fields, sources };
  }
  if (/^Partial[A-Z]/.test(name)) {
    const whole = labelsOf(file, name.slice("Partial".length));
    if (whole) return whole;
  }
  const all = defs(file);
  const def = all.get(name);
  if (!def || def.kind !== "struct") return undefined;
  // A context's value is labels only where its default is the labels' defaults const
  // (`createContext<XLabels>(defaultLabels)`); else it is a struct of accessors.
  const ctx = file.decls.find((d) => d.kind === "const" && d.context && (d.context.value.rust === name || d.context.value.rust === `Option<${name}>`));
  const fields: LabelsField[] = [];
  for (const mem of def.members) {
    const [k, t] = split(mem);
    const cb = t.match(/^Callback<\((.*?),?\), (.+)>$/);
    if (cb) {
      const args = cb[1] ? cb[1].split(/,\s*/).map(js) : [];
      const ret = js(cb[2]);
      const f = `dyn Fn(${args.join(", ")})${ret === "()" ? "" : ` -> ${ret}`}`;
      fields.push({ ts: camel(k), field: k, rust: `crate::func::Func<${f}>`, read: f, fn: { args, ret } });
      continue;
    }
    if (!/^(SharedString|f64|bool|Option<SharedString>)$/.test(t)) return undefined;
    fields.push({ ts: camel(k), field: k, rust: t, read: t });
  }
  // Labels with no function are labels too when they are merged over their defaults (a prop's
  // `Partial` of them): one struct, its defaults agentui's.
  const sources = sourcesOf(file, name, def, all, fields);
  if (!sources) return undefined;
  const first = sources.find((x) => x.kind === "const");
  const defaults = first?.kind === "const" ? { name: first.name, init: first.init } : { name: (sources[0] as { path: string }).path, init: "" };
  if (ctx?.kind === "const") {
    if (ctx.context!.value.rust !== name || ctx.context!.default.trim() !== defaults.name) return undefined;
    return { name, defaults, fields, sources, context: ctx.name };
  }
  return { name, defaults, fields, sources };
}

/** Where each field's default is: the module const of the type's own (`const defaultLabels:
 * XLabels = {..}`), else, for an intersection of labels (`DiffLabels & CodeBlockLabels`,
 * `Omit<A, keyof B> & ..`), the consts of this file covering some of its fields and the structs of
 * the labels types it imports for the rest. */
function sourcesOf(file: FileIR, name: string, def: Def, all: Map<string, Def>, fields: LabelsField[]): LabelsSource[] | undefined {
  const keys = fields.map((f) => f.ts);
  const own = file.decls.find((d) => d.kind === "const" && d.form === "value" && d.type.rust === name && d.init?.trim().startsWith("{"));
  if (own?.kind === "const") return [{ kind: "const", name: own.name, init: own.init!, fields: keys }];
  const decl = file.decls.find((d) => d.kind === "type" && d.name === name);
  if (decl?.kind !== "type" || !/&/.test(decl.ts)) return undefined;
  void def;
  const out: LabelsSource[] = [];
  const left = new Set(keys);
  // The file's consts of labels covering some of the fields (a part's own defaults).
  for (const d of file.decls) {
    if (d.kind !== "const" || d.form !== "value" || !d.init?.trim().startsWith("{") || d.type.unresolved) continue;
    const t = all.get(d.type.rust);
    if (!t || t.kind !== "struct") continue;
    const covers = t.members.map((m) => camel(split(m)[0])).filter((k) => left.has(k));
    if (!covers.length || covers.length !== t.members.length) continue;
    for (const k of covers) left.delete(k);
    out.push({ kind: "const", name: d.name, init: d.init, fields: covers });
  }
  // The rest from the labels types it imports, named in the intersection.
  const imp = importsOf.get(file);
  const named = [...decl.ts.replace(/^[^=]*=/, "").matchAll(/(?<![\w."'])([A-Z]\w*Labels)\b/g)].map((m) => m[1]);
  for (const n of named) {
    if (!left.size) break;
    const o = imp?.(n);
    if (!o) continue;
    const covers = o.fields.filter((k) => left.has(k));
    if (!covers.length) continue;
    for (const k of covers) left.delete(k);
    out.push({ kind: "struct", path: o.path, fields: covers });
  }
  return left.size ? undefined : out;
}

/** Numbers are JS's (`f64`) where the translator reads them. */
function js(t: string): string {
  return /^(f32|usize|u32|i32|i64|u64)$/.test(t) ? "f64" : t.replace(/^Option<(f32|usize|u32|i32|i64|u64)>$/, "Option<f64>");
}

/** The struct as a module item: its fields defaulting to agentui's (each value translated by
 * `value`, a function a `Func` of a closure), and `Default` the same. */
export function labelsItem(l: LabelsDef, values: Record<string, string>): string {
  const from = (k: string) => {
    const src = l.sources.find((x) => x.fields.includes(k));
    return src?.kind === "struct" ? src.path.replace(/^.*::/, "") : src?.name ?? l.defaults.name;
  };
  const fields = l.fields.map((f) => `    /// Its \`${f.ts}\` (agentui's \`${from(f.ts)}\`'s by default).\n    #[prop(default = ${l.name}::default().${f.field})]\n    pub ${f.field}: ${f.rust},`);
  const named = [...new Set(l.fields.map((f) => from(f.ts)))].map((n) => `\`${n}\``).join(" and ");
  const inits = l.fields.map((f) => `            ${f.field}: ${values[f.ts]},`);
  return [
    `/// agentui's \`${l.name}\`: its text${l.fields.some((f) => f.fn) ? " and the functions that say a count" : ""}, each agentui's ${named}'s unless given (a TSX caller's partial object, or a Rust caller's \`..Default::default()\`).`,
    "#[derive(Debug, Clone, PartialEq, JsObject)]",
    `pub struct ${l.name} {`,
    ...fields,
    "}",
    "",
    `impl Default for ${l.name} {`,
    "    fn default() -> Self {",
    "        Self {",
    ...inits,
    "        }",
    "    }",
    "}",
    ...(l.context ? ["", partialItem(l)] : []),
  ].join("\n");
}

/** A context's labels: the partial a reader takes (`Partial<XLabels>`, each field an Option) and the
 * merge of one over the labels around it (`{ ...inherited, ...own }`), field by field. */
export function partialItem(l: LabelsDef): string {
  const fields = l.fields.map((f) => `    /// Its \`${f.ts}\`, or the one around it.\n    #[prop(default)]\n    pub ${f.field}: Option<${f.rust}>,`);
  const sets = l.fields.map((f) => `        if let Some(v) = &own.${f.field} {\n            self.${f.field} = v.clone();\n        }`);
  return [
    `/// agentui's \`Partial<${l.name}>\`: the labels a part sets over the ones its \`${l.context}\` gives (the rest stay the provider's).`,
    "#[derive(Debug, Clone, PartialEq, Default, JsObject)]",
    `pub struct Partial${l.name} {`,
    ...fields,
    "}",
    "",
    `impl ${l.name} {`,
    `    /// These labels with \`own\`'s set over them (JS's \`{ ...inherited, ...own }\`).`,
    `    pub fn merged(mut self, own: &Partial${l.name}) -> Self {`,
    ...sets,
    "        self",
    "    }",
    "}",
  ].join("\n");
}

// The answer key: each agentui React file beside its TSX port in this
// repository, with what each side uses, so the rules can be read off how the
// port resolved each construct (and the generated Rust checked against the
// port's behaviour later).
import type { FileIR } from "../../core/ir.ts";
import { inventory, type Counts } from "../../core/inventory.ts";
import type { Pack } from "../../core/pack.ts";
import type { Project } from "../../core/program.ts";
import { counterpart } from "./project.ts";

export interface Pair {
  react: string;
  nsh?: string;
  reactLines: number;
  nshLines: number;
  reactHooks: Counts;
  nshReactive: Counts;
  reactPrimitives: Counts;
  nshBase: Counts;
  reactConstructs: Counts;
  nshConstructs: Counts;
}

export interface AnswerKey {
  pairs: Pair[];
  /** React file count and lines without a port. */
  unpaired: { files: number; lines: number };
  /** Port files that have no React file of their name (helpers the port split out). */
  portOnly: string[];
  /** For each React primitive module: the nsh/base (and nsh) elements its ports use, by how many ports. */
  primitiveMap: Record<string, Counts>;
  /** Totals over paired files: React hooks, and nsh's reactive API in their ports. */
  hookTotals: Counts;
  reactiveTotals: Counts;
  /** CSS-only constructs: in React classes, and what is left in the port's classes. */
  constructTotals: { react: Counts; nsh: Counts };
}

const reactive = new Set(["signal", "computed", "effect", "batch", "untracked", "cleanup", "context", "split", "resource", "mergeProps"]);

export function answerKey(react: Project, nsh: Project, packs: Pack[], irs: FileIR[]): AnswerKey {
  const rInv = inventory(react, packs);
  const nInv = inventory(nsh, packs, ["./", "../"]);
  const nshRels = nInv.files.map((f) => f.file);
  const byFile = new Map(nInv.files.map((f) => [f.file, f]));
  const pairs: Pair[] = [];
  const used = new Set<string>();
  const primitiveMap: Record<string, Counts> = {};
  const hookTotals: Counts = {};
  const reactiveTotals: Counts = {};
  const constructs = { react: {} as Counts, nsh: {} as Counts };
  let unpairedFiles = 0;
  let unpairedLines = 0;
  const add = (c: Counts, k: string, n = 1) => (c[k] = (c[k] ?? 0) + n);
  for (const rf of rInv.files) {
    const port = counterpart(rf.file, nshRels);
    const nf = port ? byFile.get(port) : undefined;
    if (!nf) {
      unpairedFiles++;
      unpairedLines += rf.lines;
    } else used.add(nf.file);
    const nshReactive: Counts = {};
    const nshBase: Counts = {};
    for (const [k, v] of Object.entries(nf?.counts.imported ?? {})) {
      const [mod, name] = k.split("#");
      if (mod === "nsh" && reactive.has(name)) nshReactive[name] = v;
    }
    for (const [k, v] of Object.entries(nf?.counts["jsx-imported"] ?? {})) if (/^nsh(\/|#)/.test(k)) nshBase[k] = v;
    const reactPrimitives: Counts = {};
    for (const [k, v] of Object.entries(rf.counts["jsx-imported"] ?? {})) reactPrimitives[k] = v;
    const pair: Pair = {
      react: rf.file,
      nsh: nf?.file,
      reactLines: rf.lines,
      nshLines: nf?.lines ?? 0,
      reactHooks: rf.counts["hook-react"] ?? {},
      nshReactive,
      reactPrimitives,
      nshBase,
      reactConstructs: rf.counts["css-construct"] ?? {},
      nshConstructs: nf?.counts["css-construct"] ?? {},
    };
    pairs.push(pair);
    if (!nf) continue;
    for (const [k, v] of Object.entries(pair.reactHooks)) add(hookTotals, k, v);
    for (const [k, v] of Object.entries(nshReactive)) add(reactiveTotals, k, v);
    for (const [k, v] of Object.entries(pair.reactConstructs)) add(constructs.react, k, v);
    for (const [k, v] of Object.entries(pair.nshConstructs)) add(constructs.nsh, k, v);
    const modules = new Set(Object.keys(reactPrimitives).map((k) => k.split("#")[0]).filter((m) => m !== "react"));
    for (const m of modules) for (const b of Object.keys(nshBase)) add((primitiveMap[m] ??= {}), b);
  }
  void irs;
  return {
    pairs,
    unpaired: { files: unpairedFiles, lines: unpairedLines },
    portOnly: nshRels.filter((r) => !used.has(r)),
    primitiveMap,
    hookTotals,
    reactiveTotals,
    constructTotals: constructs,
  };
}

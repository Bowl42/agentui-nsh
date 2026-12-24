// tsx2rs: React TSX → nsh Rust. The front end and its reports.
//
//   node tools/tsx2rs/src/cli.ts ir          IR per file under tools/tsx2rs/out/ (gitignored)
//   node tools/tsx2rs/src/cli.ts inventory   tools/tsx2rs/out/inventory.md (gitignored)
//   node tools/tsx2rs/src/cli.ts classes     tools/tsx2rs/out/classes.md (gitignored)
//   node tools/tsx2rs/src/cli.ts classify    tools/tsx2rs/out/classification.md (gitignored)
//   node tools/tsx2rs/src/cli.ts overrides   checks the overrides against the source
//   node tools/tsx2rs/src/cli.ts primitives  tools/tsx2rs/out/primitives.md (gitignored)
//   node tools/tsx2rs/src/cli.ts lint [--allow dir]...  DOM uses outside the primitive layer (exit 1)
//   node tools/tsx2rs/src/cli.ts rust [--crate] [name]...  Rust per React file (core/rust/), into out/rust/,
//                                    or into crates/agentui/src/{ui,components}/ with --crate; prints the gaps
//   node tools/tsx2rs/src/cli.ts all
//
// Maintainer-only tool. Input is agentui (React): $AGENTUI or an `agentui`
// checkout beside this repository. Report commands that need the TSX answer
// key require AGENTUI_NSH_REF pointing to a maintainer checkout of the
// earlier unpublished TSX library with `nsh check` run in its gallery/.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { answerKey, type AnswerKey } from "./packs/agentui/answer-key.ts";
import { agentuiPack, agentuiTokens, agentuiUtilities, agentuiVariants } from "./packs/agentui/index.ts";
import { agentuiRoot, nshConfig, reactConfig, repoRoot } from "./packs/agentui/project.ts";
import { shadcnPack } from "./packs/shadcn/index.ts";
import { classify, type Classification } from "./core/classify.ts";
import { inventory, type Inventory } from "./core/inventory.ts";
import type { FileIR } from "./core/ir.ts";
import { checkOverrides, formatReport } from "./core/override.ts";
import type { Pack } from "./core/pack.ts";
import { createProject, diagnostics, type Project } from "./core/program.ts";
import { analyzeFile } from "./core/react.ts";
import { classesReport } from "./packs/shadcn/classes-report.ts";
import { classificationReport, inventoryReport } from "./reports.ts";
import { domUses } from "./core/dom-uses.ts";
import { analyzePrimitives, type PrimitiveOptions } from "./core/primitive-analysis.ts";
import { lintSites, primitivesReport } from "./primitives-report.ts";
import { readFileSync } from "node:fs";
import { emitFixtures, emitRust, syncModules } from "./rust.ts";
import { reactFixture } from "../test/setup.ts";

const tool = join(dirname(fileURLToPath(import.meta.url)), "..");

export function packs(): Pack[] {
  return [agentuiPack(), shadcnPack({ tokens: agentuiTokens(), utilities: agentuiUtilities(), variants: agentuiVariants() })];
}

let reactProject: Project | undefined;
export function react(): Project {
  reactProject ??= createProject(reactConfig());
  return reactProject;
}

export function irs(project = react(), p = packs()): FileIR[] {
  return project.files.map((f) => analyzeFile(project, f, { packs: p }));
}

function rev(root: string): string {
  // An exported checkout (git archive) is no repository: AGENTUI_REV names its revision.
  if (process.env.AGENTUI_REV) return process.env.AGENTUI_REV;
  try {
    return execFileSync("git", ["-C", root, "rev-parse", "--short", "HEAD"], { encoding: "utf8" }).trim();
  } catch {
    return "unknown";
  }
}

function writeIr(all: FileIR[]) {
  const out = join(tool, "out", "react");
  let nodes = 0;
  let recognised = 0;
  const unknown: Record<string, number> = {};
  for (const ir of all) {
    const path = join(out, `${ir.file}.json`);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, `${JSON.stringify(ir, null, 1)}\n`);
    nodes += ir.stats.nodes;
    recognised += ir.stats.recognised;
    for (const [k, v] of Object.entries(ir.stats.byKind)) if (k.startsWith("unknown:")) unknown[k.slice(8)] = (unknown[k.slice(8)] ?? 0) + v;
  }
  const summary = {
    source: `agentui ${rev(agentuiRoot())}`,
    files: all.length,
    lines: all.reduce((n, i) => n + i.lines, 0),
    nodes,
    recognised,
    unknown: nodes - recognised,
    share: +(recognised / nodes).toFixed(4),
    unknownByKind: Object.fromEntries(Object.entries(unknown).sort((a, b) => b[1] - a[1])),
  };
  writeFileSync(join(tool, "out", "summary.json"), `${JSON.stringify(summary, null, 1)}\n`);
  console.log(`IR: ${all.length} files, ${nodes} nodes, ${recognised} recognised (${((100 * recognised) / nodes).toFixed(1)}%), ${nodes - recognised} unknown → out/react/, out/summary.json`);
}

function main() {
  const cmd = process.argv[2] ?? "all";
  if (cmd === "fixtures") {
    const project = createProject(reactFixture);
    const all = project.files.map((f) => analyzeFile(project, f, { packs: packs() }));
    emitFixtures(all, ["counter", "tone", "tone-label", "measured", "conversation", "basket", "notice", "copier", "shelf", "shelf-item", "tally", "namer", "lamp", "pieces", "tally-foot", "panel", "pane", "sender", "toolbox", "words", "sized", "fold", "signs", "facts"], ["conversation"]);
    console.log("crates/agentui/src/fixtures/");
    return;
  }
  if (cmd === "modules") {
    syncModules();
    console.log("crates/agentui/src/{ui,components}/mod.rs");
    return;
  }
  const p = packs();
  const project = react();
  const errors = diagnostics(project);
  if (errors.length) console.warn(`agentui: ${errors.length} type errors (first: ${errors[0]})`);
  const all = irs(project, p);
  const source = `agentui ${rev(agentuiRoot())}`;
  let inv: Inventory | undefined;
  let key: AnswerKey | undefined;
  let cls: Classification | undefined;
  const needInv = () => (inv ??= inventory(project, p));
  const needKey = () => (key ??= answerKey(project, createProject(nshConfig()), p, all));
  const needCls = () => (cls ??= classify(all));
  if (cmd === "ir" || cmd === "all") writeIr(all);
  const outDir = join(tool, "out");
  if (cmd === "inventory" || cmd === "all") {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, "inventory.md"), inventoryReport(source, all, needInv(), needKey(), needCls()));
    console.log("out/inventory.md");
  }
  if (cmd === "classes" || cmd === "all") {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, "classes.md"), classesReport(source, needInv(), p, needKey(), join(repoRoot, "theme.json")));
    console.log("out/classes.md");
  }
  if (cmd === "classify" || cmd === "all") {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, "classification.md"), classificationReport(source, all, needCls(), needKey()));
    console.log("out/classification.md");
  }
  const primitiveOptions = (): PrimitiveOptions => JSON.parse(readFileSync(join(tool, "src", "packs", "agentui", "primitives.json"), "utf8"));
  if (cmd === "primitives" || cmd === "all") {
    const opts = primitiveOptions();
    const uses = domUses(project);
    const analysis = analyzePrimitives(project, uses, all, opts);
    const first = analyzePrimitives(project, uses, all, { ...opts, rebuildAsPrimitive: true, registry: undefined });
    const data = JSON.parse(readFileSync(join(tool, "src", "packs", "agentui", "primitives.json"), "utf8"));
    const registry = JSON.parse(readFileSync(join(agentuiRoot(), "registry.json"), "utf8"));
    const registryItems = new Map<string, string>();
    for (const item of registry.items) for (const f of item.files ?? []) registryItems.set(f.path, item.name);
    const texts = project.files.map((f) => ({ file: project.rel(f.fileName), text: f.text, css: false }));
    texts.push({ file: "src/index.css", text: readFileSync(join(agentuiRoot(), "src", "index.css"), "utf8"), css: true });
    const extras = { registryItems, texts, measurement: data.measurement, gaps: data.gaps, cssLogic: data.cssLogic, registryNote: data.registry?.ownNote };
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, "primitives.md"), primitivesReport(source, all, analysis, opts, extras, first));
    console.log("out/primitives.md");
  }
  if (cmd === "lint") {
    const allow: string[] = [];
    for (let i = 3; i < process.argv.length; i++) if (process.argv[i] === "--allow") allow.push(process.argv[++i]);
    const opts = primitiveOptions();
    const bad = lintSites(analyzePrimitives(project, domUses(project), all, opts).sites, allow.length ? allow : ["src/primitives/"]);
    for (const s of bad.slice(0, 200)) console.log(`${s.file}:${s.line}: ${s.name} (${s.purpose}): use ${s.kind === "a" ? "props, context or callbacks" : s.primitive}`);
    console.log(`${bad.length} DOM uses outside the registry and ${allow.join(", ") || "src/primitives/"}`);
    if (bad.length) process.exitCode = 1;
  }
  if (cmd === "rust") {
    const args = process.argv.slice(3);
    emitRust(all, rev(agentuiRoot()), { crate: args.includes("--crate"), names: args.filter((a) => !a.startsWith("--")) });
    return;
  }
  if (cmd === "overrides" || cmd === "all") {
    // Overrides live in the crate beside the modules they are (a hand-written module's header).
    const dir = process.env.TSX2RS_OVERRIDES ?? join(repoRoot, "crates", "agentui", "src");
    const needs = new Set(needCls().decls.filter((d) => d.klass === "override").map((d) => d.id));
    const report = checkOverrides(dir, all, process.env.TSX2RS_OVERRIDES && existsSync(dir) ? needs : new Set());
    console.log(formatReport(report, tool));
    if (cmd === "overrides" && (report.stale.length || report.orphaned.length)) process.exitCode = 1;
  }
}

if (import.meta.url === `file://${process.argv[1]}`) main();

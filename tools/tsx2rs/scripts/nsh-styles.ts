// Writes src/packs/shadcn/nsh-styles.json: the typed style methods of
// nsh-core's `Styled` trait (and the state methods of its builders), read from
// the crate's sources, so the Tailwind rules name only methods that exist.
//
//   node tools/tsx2rs/scripts/nsh-styles.ts [path/to/nsh-core-x.y.z]
// Default: the newest nsh-core in ~/.cargo/registry/src.
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

function findCore(): string {
  const reg = join(homedir(), ".cargo", "registry", "src");
  const hits: string[] = [];
  for (const r of existsSync(reg) ? readdirSync(reg) : []) {
    for (const c of readdirSync(join(reg, r))) if (/^nsh-core-\d/.test(c)) hits.push(join(reg, r, c));
  }
  hits.sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs);
  if (!hits.length) throw new Error("nsh-core not found in ~/.cargo/registry/src: build anything nsh, or pass its path");
  return hits[0];
}

const core = process.argv[2] ?? findCore();
const macros = core.replace(/nsh-core-/, "nsh-macros-");
const style = readFileSync(join(core, "src/element/style.rs"), "utf8");
const builder = readFileSync(join(core, "src/element/builder.rs"), "utf8");
const lines = style.split("\n");
const start = lines.findIndex((l) => l.startsWith("pub trait Styled"));
let end = start;
while (end < lines.length && lines[end] !== "}") end++;
const trait = lines.slice(start, end).join("\n");

const methods: Record<string, string> = {};
for (const m of trait.matchAll(/^    fn ([a-z_0-9]+)\(\s*(?:mut )?self(?:,\s*([^)]*))?\)/gm)) {
  methods[m[1]] = (m[2] ?? "").replace(/\s+/g, " ").trim();
}
// style_helpers!{ name => [Keys], ... }: name(length) and name_<step>().
const helpers = [...trait.matchAll(/^\s+([a-z_]+) => \[[A-Za-z, ]+\],/gm)].map((m) => m[1]);
const stepsSrc = readFileSync(join(macros, "src/lib.rs"), "utf8");
const steps = [...stepsSrc.slice(stepsSrc.indexOf("const STEPS")).matchAll(/\("([0-9p]+)", ([0-9.]+)\)/g)].map((m) => [m[1], Number(m[2])]);
for (const h of helpers) {
  methods[h] = "length: impl IntoReactive<Length>";
  for (const [s] of steps) methods[`${h}_${s}`] = "";
}
const states: string[] = [];
for (const m of builder.matchAll(/^    fn ([a-z_]+)\(mut self, f: impl FnOnce\(StyleRefinement\) -> StyleRefinement\)/gm)) states.push(m[1]);
for (const m of trait.matchAll(/^    fn ([a-z_]+)\(\s*(?:mut )?self, f: impl FnOnce\(StyleRefinement\) -> StyleRefinement\)/gm)) states.push(m[1]);

const out = {
  source: core.split("/").pop(),
  steps: Object.fromEntries(steps),
  helpers,
  states: [...new Set(states)].sort(),
  methods: Object.fromEntries(Object.entries(methods).sort(([a], [b]) => a.localeCompare(b))),
};
const target = join(dirname(fileURLToPath(import.meta.url)), "..", "src", "packs", "shadcn", "nsh-styles.json");
writeFileSync(target, `${JSON.stringify(out, null, 1)}\n`);
console.log(`${Object.keys(out.methods).length} methods, ${out.states.length} states from ${out.source}`);

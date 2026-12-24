// The shadcn/ui rule pack: pack.json's data and the Tailwind analyzer.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Pack } from "../../core/pack.ts";
import { resolutions } from "./classes-report.ts";
import { type AnalyzerOptions, makeClassAnalyzer } from "./tailwind.ts";

const data = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "pack.json"), "utf8"));

/** The pack, with a library's own tokens and utilities known to its class analyzer. */
export function shadcnPack(opts: AnalyzerOptions = {}): Pack {
  return {
    name: "shadcn",
    modules: data.modules,
    classHelpers: data.classHelpers,
    variantHelpers: data.variantHelpers,
    primitives: data.primitives,
    hooks: data.hooks,
    classToken: makeClassAnalyzer(opts),
    constructSeverity: Object.fromEntries(Object.entries(resolutions).map(([k, r]) => [k, r.sound === "override" ? "override" : "rule"])),
  };
}

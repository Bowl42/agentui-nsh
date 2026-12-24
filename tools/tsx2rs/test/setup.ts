// Test setup: TypeScript from $TSX2RS_TYPESCRIPT, this tool's node_modules,
// or an agentui checkout's (the input project carries one). Without one,
// the suites that need it skip.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { defaultExclude, type ProjectConfig } from "../src/core/program.ts";
import { ts, useTypeScriptFrom } from "../src/core/ts.ts";

export const fixtures = join(dirname(fileURLToPath(import.meta.url)), "fixtures");

let agentui: string | undefined;
try {
  agentui = (await import("../src/packs/agentui/project.ts")).agentuiRoot();
} catch {
  agentui = undefined;
}
export const agentuiRoot = agentui && existsSync(join(agentui, "src")) ? agentui : undefined;

let ok = !!ts;
if (!ok && agentuiRoot) {
  try {
    useTypeScriptFrom(agentuiRoot);
    ok = true;
  } catch {
    ok = false;
  }
}
/** Why the TypeScript-backed suites skip, or false when they run. */
export const skipTs: string | false = ok ? false : "TypeScript not found (set TSX2RS_TYPESCRIPT)";

export const reactFixture: ProjectConfig = {
  root: join(fixtures, "react"),
  tsconfig: "tsconfig.json",
  include: ["src"],
  exclude: defaultExclude,
};

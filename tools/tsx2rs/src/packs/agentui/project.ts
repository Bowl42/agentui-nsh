// agentui's two projects: agentui (React), the compiler's input, and the
// earlier unpublished TSX reference (maintainer-only), used as an answer key
// for how React and CSS constructs map to nsh.
import { existsSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defaultExclude, type ProjectConfig } from "../../core/program.ts";

/** This repository (agentui-nsh). */
export const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..", "..");

/** agentui's checkout: $AGENTUI, else an `agentui` directory beside this repository or an ancestor. */
export function agentuiRoot(): string {
  if (process.env.AGENTUI) return resolve(process.env.AGENTUI);
  let dir = repoRoot;
  for (let i = 0; i < 6; i++) {
    const c = join(dir, "agentui");
    if (existsSync(join(c, "tsconfig.app.json"))) return c;
    const up = dirname(dir);
    if (up === dir) break;
    dir = up;
  }
  throw new Error("tsx2rs: agentui not found: set AGENTUI to its checkout");
}

export function reactConfig(root = agentuiRoot()): ProjectConfig {
  return {
    root,
    tsconfig: "tsconfig.app.json",
    include: ["src"],
    exclude: [...defaultExclude, /^src\/(stories|test|perf)\//],
  };
}

/** Maintainer-only: set AGENTUI_NSH_REF to a checkout of the earlier unpublished TSX library with gallery types generated. */
export function nshConfig(reference = process.env.AGENTUI_NSH_REF): ProjectConfig {
  if (!reference) {
    throw new Error("tsx2rs: maintainer-only command requires AGENTUI_NSH_REF pointing to a checkout of the earlier unpublished TSX library");
  }
  const root = resolve(reference);
  const types = join(root, "gallery", ".nsh", "tsconfig.json");
  if (!existsSync(types)) throw new Error(`tsx2rs: ${types} is missing: run \`nsh check\` in gallery/ first`);
  return {
    root,
    tsconfig: "gallery/.nsh/tsconfig.json",
    include: ["src"],
    exclude: [...defaultExclude],
    extraRoots: ["nsh/globals", "nsh/assets", "nsh/tokens", "nsh/translations"].map((f) => `gallery/.nsh/types/${f}.d.ts`),
  };
}

/**
 * The port of an agentui file in this repository, by its name: agentui's
 * components/ui/x is src/ui/x, components/agent-app/x and components/x are
 * src/components/x, hooks/x is src/ui/x, lib/x is src/lib/x or src/ui/x.
 */
export function counterpart(reactRel: string, nshRels: string[]): string | undefined {
  const name = basename(reactRel).replace(/\.tsx?$/, "");
  const prefer = reactRel.includes("/components/ui/") || reactRel.includes("/hooks/")
    ? ["src/ui/", "src/components/", "src/internal/", "src/lib/"]
    : reactRel.includes("/lib/")
      ? ["src/lib/", "src/ui/", "src/internal/", "src/components/"]
      : ["src/components/", "src/ui/", "src/internal/", "src/lib/"];
  for (const dir of prefer) {
    const hit = nshRels.find((r) => r.startsWith(dir) && r.slice(dir.length).replace(/\.tsx?$/, "") === name);
    if (hit) return hit;
  }
  return undefined;
}

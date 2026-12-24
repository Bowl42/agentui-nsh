// The TypeScript compiler API, found at run time so the tool needs no install
// of its own: $TSX2RS_TYPESCRIPT (a path to the `typescript` package), the
// tool's own node_modules (`npm install` in tools/tsx2rs), or the
// node_modules of the project being compiled (React projects carry one).
// `useTypeScriptFrom(root)` adds a project to search before `ts` is used.
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

type TS = typeof import("typescript");
const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);

function find(roots: string[]): TS | undefined {
  const dirs: string[] = [];
  if (process.env.TSX2RS_TYPESCRIPT) dirs.push(resolve(process.env.TSX2RS_TYPESCRIPT));
  dirs.push(join(here, "..", "..", "node_modules", "typescript"));
  for (const r of roots) dirs.push(join(r, "node_modules", "typescript"));
  for (const d of dirs) if (existsSync(join(d, "package.json"))) return require(d);
  return undefined;
}

/** The compiler API; set by `useTypeScriptFrom` or found on first import. */
export let ts: TS = find([process.cwd()]) as TS;

/** Loads TypeScript from `root`'s node_modules unless one was found already. */
export function useTypeScriptFrom(root: string): TS {
  if (!ts) {
    const found = find([root]);
    if (!found) {
      throw new Error(
        "tsx2rs: TypeScript not found: set TSX2RS_TYPESCRIPT, run `npm install` in tools/tsx2rs, " +
          `or install it in ${root}`,
      );
    }
    ts = found;
  }
  return ts;
}

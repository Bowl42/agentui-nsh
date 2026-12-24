// The agentui rule pack: its icons, hooks, utilities and theme tokens.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { ClassTokenInfo, Pack } from "../../core/pack.ts";
import { repoRoot } from "./project.ts";

const data = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "pack.json"), "utf8"));
type Lowering = Omit<ClassTokenInfo, "token" | "utility" | "variants">;

/** Token names of agentui's theme (this repository's theme.json, generated from it). */
export function agentuiTokens(theme = join(repoRoot, "theme.json")): string[] {
  const vars = JSON.parse(readFileSync(theme, "utf8")).cssVars;
  return [...new Set([...Object.keys(vars.theme ?? {}), ...Object.keys(vars.light ?? {}), ...Object.keys(vars.dark ?? {})])];
}

/** agentui's @utility classes: exact names, and `prefix-*` ones expanded on demand. */
export function agentuiUtilities(): Record<string, Lowering> {
  const exact: Record<string, Lowering> = data.utilities;
  const prefixes: Record<string, Lowering> = data.utilityPrefixes;
  return new Proxy(exact, {
    get(target, key: string) {
      if (key in target) return target[key];
      for (const [p, v] of Object.entries(prefixes)) if (typeof key === "string" && key.startsWith(p)) return v;
      return undefined;
    },
  });
}

/** agentui's @custom-variant names → the construct each is. */
export function agentuiVariants(): Record<string, string> {
  return data.variants;
}

export function agentuiPack(): Pack {
  return {
    name: "agentui",
    modules: data.modules,
    classHelpers: data.classHelpers,
    variantHelpers: data.variantHelpers,
    primitives: data.primitives,
    hooks: data.hooks,
  };
}

// Hand-kept overrides. A declaration the compiler cannot translate soundly is
// written by hand once, in an override file kept beside the generated output;
// the compiler emits the override in its place. Each override records the
// hash of the source it was written against (the declaration and the same
// file's declarations it names), and the source revision, so that when the
// source changes the build fails and names what to review:
//
//   // tsx2rs-override: src/components/ui/tooltip.tsx#TooltipContent
//   // source-sha256: 3f2a…
//   // source-rev: 00d0a93
//
// `check` reports each override as current, stale (the source changed:
// `git diff <rev> -- <file>` shows what to carry over; then `accept`
// restamps it), orphaned (the declaration is gone) or missing (a declaration
// that needs one has none).
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import type { FileIR } from "./ir.ts";

export interface OverrideHeader {
  id: string;
  sha256: string;
  rev?: string;
  path: string;
}

const headerRe = /^\/\/ tsx2rs-override: (\S+)\n\/\/ source-sha256: ([0-9a-f]{64})(?:\n\/\/ source-rev: (\S+))?/m;

export function readHeader(path: string): OverrideHeader | undefined {
  const m = readFileSync(path, "utf8").match(headerRe);
  return m ? { id: m[1], sha256: m[2], rev: m[3], path } : undefined;
}

export function header(id: string, sha256: string, rev?: string): string {
  return `// tsx2rs-override: ${id}\n// source-sha256: ${sha256}\n${rev ? `// source-rev: ${rev}\n` : ""}`;
}

function walk(dir: string, out: string[]) {
  if (!existsSync(dir)) return;
  for (const n of readdirSync(dir).sort()) {
    const p = join(dir, n);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (n.endsWith(".rs")) out.push(p);
  }
}

/** Every header of a file (a hand-written module overrides each declaration it stands for). */
export function readHeaders(path: string): OverrideHeader[] {
  const re = new RegExp(headerRe.source, "gm");
  return [...readFileSync(path, "utf8").matchAll(re)].map((m) => ({ id: m[1], sha256: m[2], rev: m[3], path }));
}

export function readOverrides(dir: string): OverrideHeader[] {
  const files: string[] = [];
  walk(dir, files);
  return files.flatMap(readHeaders);
}

export interface OverrideReport {
  current: OverrideHeader[];
  stale: (OverrideHeader & { now: string })[];
  orphaned: OverrideHeader[];
  /** Declarations that need an override (their blockers say so) and have none. */
  missing: string[];
}

/** `file#Name` of every declaration; a unit of one is `file#Name/unit`. */
export const declId = (file: string, name: string) => `${file}#${name}`;

export function checkOverrides(dir: string, irs: FileIR[], needs: Set<string> = new Set()): OverrideReport {
  const hashes = new Map<string, string>();
  for (const ir of irs) {
    for (const [name, h] of Object.entries(ir.declHashes)) hashes.set(declId(ir.file, name), h);
    // Units of a declaration (an effect, a handler): `file#Decl/unit`.
    for (const d of ir.decls) {
      if (!("blockers" in d)) continue;
      for (const b of d.blockers) if (b.unit) hashes.set(`${declId(ir.file, d.name)}/${b.unit.label}`, b.unit.sha256);
    }
  }
  const report: OverrideReport = { current: [], stale: [], orphaned: [], missing: [] };
  const have = new Set<string>();
  for (const o of readOverrides(dir)) {
    have.add(o.id);
    const now = hashes.get(o.id);
    if (!now) report.orphaned.push(o);
    else if (now !== o.sha256) report.stale.push({ ...o, now });
    else report.current.push(o);
  }
  for (const id of [...needs].sort()) if (!have.has(id)) report.missing.push(id);
  return report;
}

/** Restamps an override with the source's current hash (after a review). */
export function accept(o: OverrideHeader, sha256: string, rev?: string) {
  const text = readFileSync(o.path, "utf8");
  const re = new RegExp(headerRe.source, "gm");
  writeFileSync(o.path, text.replace(re, (m, id: string) => (id === o.id ? header(o.id, sha256, rev ?? o.rev).trimEnd() : m)));
}

export function formatReport(r: OverrideReport, root: string): string {
  const lines: string[] = [];
  for (const s of r.stale) lines.push(`stale     ${s.id} (${relative(root, s.path)}): the source changed${s.rev ? `; see \`git diff ${s.rev} -- ${s.id.split("#")[0]}\`` : ""}, update it, then accept (source-sha256 now ${s.now})`);
  for (const o of r.orphaned) lines.push(`orphaned  ${o.id} (${relative(root, o.path)}): no such declaration`);
  for (const m of r.missing) lines.push(`missing   ${m}: needs an override`);
  lines.push(`${r.current.length} current, ${r.stale.length} stale, ${r.orphaned.length} orphaned, ${r.missing.length} missing`);
  return lines.join("\n");
}

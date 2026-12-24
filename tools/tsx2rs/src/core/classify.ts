// Per declaration: does it compile as is, with rules the compiler would add,
// or only through a hand-kept override? Decided by its blockers: none →
// "compilable"; only rule blockers → "rules"; any override blocker →
// "override". Lines are counted per declaration; a file's lines outside its
// declarations (imports, blank lines) go with its most common class.
import type { Blocker, DeclIR, FileIR } from "./ir.ts";

export type Klass = "compilable" | "rules" | "override";

export interface DeclClass {
  id: string;
  file: string;
  name: string;
  kind: DeclIR["kind"];
  lines: number;
  klass: Klass;
  blockers: Blocker[];
  /** With overrides per unit (an effect, a handler): the units overridden and their lines; null when a blocker sits in render itself. */
  units: { labels: string[]; lines: number } | null;
}

export interface Classification {
  decls: DeclClass[];
  /** Lines per class, over every declaration. */
  lines: Record<Klass, number>;
  /** The same with overrides per unit where every override blocker sits in a unit. */
  unitLines: Record<Klass, number>;
  /** Components (and hooks) per class. */
  count: Record<Klass, number>;
  /** Blocker keys: how many declarations each blocks, and their lines. */
  byBlocker: Record<string, { severity: Blocker["severity"]; decls: number; lines: number }>;
  totalLines: number;
}

export function classOf(blockers: Blocker[]): Klass {
  if (blockers.some((b) => b.severity === "override")) return "override";
  if (blockers.length) return "rules";
  return "compilable";
}

export function classify(irs: FileIR[], opts: { downgrade?: Set<string> } = {}): Classification {
  const decls: DeclClass[] = [];
  const lines: Record<Klass, number> = { compilable: 0, rules: 0, override: 0 };
  const unitLines: Record<Klass, number> = { compilable: 0, rules: 0, override: 0 };
  const count: Record<Klass, number> = { compilable: 0, rules: 0, override: 0 };
  const byBlocker: Classification["byBlocker"] = {};
  let totalLines = 0;
  for (const ir of irs) {
    totalLines += ir.lines;
    let covered = 0;
    const fileLines: Record<Klass, number> = { compilable: 0, rules: 0, override: 0 };
    for (const d of ir.decls) {
      if (d.kind === "unknown") continue;
      const n = d.loc.end - d.loc.line + 1;
      covered += n;
      // A rule the caller decided to add moves its blockers from override to rule.
      const blockers = ("blockers" in d ? d.blockers : []).map((b) => (opts.downgrade?.has(b.key) ? { ...b, severity: "rule" as const } : b));
      const klass = classOf(blockers);
      lines[klass] += n;
      // Overrides per unit: the units' lines are overridden, the rest compiles with rules.
      let units: DeclClass["units"] = null;
      const over = blockers.filter((b) => b.severity === "override");
      if (klass !== "override") unitLines[klass] += n;
      else if (over.every((b) => b.unit)) {
        const ranges = new Map<string, [number, number]>();
        for (const b of over) ranges.set(b.unit!.label, [b.unit!.loc.line, b.unit!.loc.end]);
        // Nested units count once: merge ranges.
        const sorted = [...ranges.values()].sort((a, b) => a[0] - b[0]);
        let covered = 0;
        let end = -1;
        for (const [a, b] of sorted) {
          if (a > end) covered += b - a + 1;
          else if (b > end) covered += b - end;
          end = Math.max(end, b);
        }
        units = { labels: [...ranges.keys()], lines: covered };
        unitLines.override += covered;
        unitLines.rules += n - covered;
      } else unitLines.override += n;
      fileLines[klass] += n;
      if (d.kind === "component" || d.kind === "hook") count[klass]++;
      for (const key of new Set(blockers.map((b) => b.key))) {
        const e = (byBlocker[key] ??= { severity: blockers.find((b) => b.key === key)!.severity, decls: 0, lines: 0 });
        e.decls++;
        e.lines += n;
      }
      if (d.kind === "component" || d.kind === "hook" || blockers.length) {
        decls.push({ id: `${ir.file}#${d.name}`, file: ir.file, name: d.name, kind: d.kind, lines: n, klass, blockers, units });
      }
    }
    const rest = Math.max(0, ir.lines - covered);
    const main = (Object.entries(fileLines).sort((a, b) => b[1] - a[1])[0]?.[0] ?? "compilable") as Klass;
    lines[main] += rest;
    unitLines[main === "override" ? "rules" : main] += rest;
  }
  return { decls, lines, unitLines, count, byBlocker, totalLines };
}

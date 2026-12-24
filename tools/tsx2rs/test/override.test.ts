// Overrides: current while the source is the one they were written against,
// stale when it changes, orphaned when the declaration is gone.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import type { FileIR } from "../src/core/ir.ts";
import { accept, checkOverrides, header, readOverrides } from "../src/core/override.ts";

const ir = (hash: string): FileIR => ({
  file: "src/a.tsx",
  sha256: "x",
  lines: 1,
  imports: [],
  decls: [],
  declHashes: { Widget: hash, Other: "b".repeat(64) },
  stats: { nodes: 0, recognised: 0, unknown: 0, byKind: {} },
});

test("an override follows the source it was written against", () => {
  const dir = mkdtempSync(join(tmpdir(), "tsx2rs-"));
  const a = "a".repeat(64);
  writeFileSync(join(dir, "widget.rs"), `${header("src/a.tsx#Widget", a, "abc1234")}\npub fn widget() {}\n`);
  writeFileSync(join(dir, "gone.rs"), `${header("src/a.tsx#Gone", a)}\n`);
  let r = checkOverrides(dir, [ir(a)], new Set(["src/a.tsx#Widget", "src/a.tsx#Other"]));
  assert.deepEqual(r.current.map((o) => o.id), ["src/a.tsx#Widget"]);
  assert.deepEqual(r.orphaned.map((o) => o.id), ["src/a.tsx#Gone"]);
  assert.deepEqual(r.missing, ["src/a.tsx#Other"]);
  const c = "c".repeat(64);
  r = checkOverrides(dir, [ir(c)]);
  assert.equal(r.stale.length, 1);
  assert.equal(r.stale[0].rev, "abc1234");
  accept(r.stale[0], c, "def5678");
  assert.match(readFileSync(join(dir, "widget.rs"), "utf8"), /source-sha256: c{64}\n\/\/ source-rev: def5678\n\n?pub fn widget/);
  assert.equal(readOverrides(dir).find((o) => o.id === "src/a.tsx#Widget")?.sha256, c);
});

test("a unit override is checked against the unit's own text", () => {
  const dir = mkdtempSync(join(tmpdir(), "tsx2rs-"));
  const u = "d".repeat(64);
  const withUnit: FileIR = {
    ...ir("a".repeat(64)),
    decls: [
      {
        kind: "hook",
        name: "useThing",
        exported: true,
        loc: { line: 1, end: 9 },
        params: [],
        hooks: [],
        locals: [],
        returns: "void",
        unknown: [],
        blockers: [{ key: "dom-measure", severity: "override", detail: "", loc: { line: 3, end: 3 }, unit: { label: "useLayoutEffect#1", loc: { line: 2, end: 5 }, sha256: u } }],
      },
    ],
  };
  writeFileSync(join(dir, "unit.rs"), `${header("src/a.tsx#useThing/useLayoutEffect#1", u)}\n`);
  assert.equal(checkOverrides(dir, [withUnit]).current.length, 1);
});

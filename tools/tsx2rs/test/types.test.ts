// TS types to Rust types: a literal union's enum keeps the order its source writes, whatever
// order TypeScript made the literal types in.
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { ts } from "../src/core/ts.ts";
import { rustType, writtenType } from "../src/core/types.ts";
import { skipTs } from "./setup.ts";

test("a literal union's enum is in written order, not TypeScript's creation order", { skip: skipTs }, () => {
  const dir = mkdtempSync(join(tmpdir(), "tsx2rs-types-"));
  const file = join(dir, "order.ts");
  // The literals are made first in reverse order (`late` reads "c" before "a"), so the
  // checker's union lists them c, b, a.
  writeFileSync(
    file,
    [
      'export const late = ["c", "b", "a"] as const;',
      'export type Tone = "a" | "b" | "c";',
      'export interface Props { tone?: Tone; size: "sm" | "md" | "lg"; side?: keyof typeof sides }',
      'const sides = { top: 1, bottom: 2, left: 3 };',
      "export const x: Props = { size: \"md\" };",
    ].join("\n"),
  );
  const program = ts.createProgram([file], { strict: true, noEmit: true });
  const checker = program.getTypeChecker();
  // Force the literal types to be made in the reverse order before the union is read.
  const lateDecl = (program.getSourceFile(file)!.statements[0] as import("typescript").VariableStatement).declarationList.declarations[0];
  checker.getTypeAtLocation(lateDecl.name);
  const props = checker.getTypeAtLocation((program.getSourceFile(file)!.statements[2] as import("typescript").InterfaceDeclaration).name);
  const literals = (name: string) => {
    const sym = props.getProperty(name)!;
    const t = rustType(checker.getTypeOfSymbol(sym), { checker, hint: name, node: writtenType(sym) });
    return t.defines?.find((d) => d.kind === "enum")?.literals;
  };
  // The test means something only while the checker's own order is not the written one.
  const raw = (checker.getNonNullableType(checker.getTypeOfSymbol(props.getProperty("tone")!)) as import("typescript").UnionType).types.map((t) => (t as import("typescript").StringLiteralType).value);
  assert.notDeepEqual(raw, ["a", "b", "c"]);
  assert.deepEqual(literals("tone"), ["a", "b", "c"]);
  assert.deepEqual(literals("size"), ["sm", "md", "lg"]);
  assert.deepEqual(literals("side"), ["top", "bottom", "left"]);
  // Without a written source: sorted, so still the same in every run.
  const late = checker.getTypeAtLocation((program.getSourceFile(file)!.statements[0] as import("typescript").VariableStatement).declarationList.declarations[0].name);
  const item = checker.getIndexTypeOfType(late, ts.IndexKind.Number) ?? checker.getTypeArguments(late as import("typescript").TypeReference)[0];
  if (item?.isUnion()) assert.deepEqual(rustType(item, { checker, hint: "late" }).defines?.[0].literals, ["a", "b", "c"]);
});

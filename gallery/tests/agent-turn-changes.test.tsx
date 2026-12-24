// Verifies native change disclosure, parsed file totals and source-chip naming.
import { test, open, expect } from "nsh/test";
test("turn changes disclose file rows and invoke file and all callbacks", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:agent-turn-changes");
  expect(app.accessibility("id:changes-trigger")?.expanded).toBe(false);
  await app.press("id:changes-trigger");
  expect(app.accessibility("id:changes-trigger")?.expanded).toBe(true);
  expect(app.texts()).toContain("2 files changed");
  expect(app.texts()).toContain("+3 −1");
  // agentui's row is named by its status's words, its path and its counts.
  await app.press("id:changes-card >> role:button[added src/example.ts +1 −0]");
  expect(app.texts()).toContain("Opened: src/example.ts");
  await app.press("role:button[View all]");
  expect(app.texts()).toContain("Opened: all files");
  await app.press("id:changes-trigger");
  expect(app.accessibility("id:changes-trigger")?.expanded).toBe(false);
  expect(app.accessibility("role:link[example.com]")?.name).toBe("example.com");
});

test("string changes mount the shared native diff viewer", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 800 });
  await app.press("id:page:agent-turn-changes");
  expect(app.layout("id:changes-diff") !== null).toBe(true);
  expect(app.layout("id:changes-diff")!.height).toBeGreaterThan(0);
});

test("parsed changes and tool edits share the native diff renderer", async () => {
  using app = await open("fixtures/turn-diff.tsx", { platform: "macos", width: 720, height: 900 });
  expect(app.layout("id:parsed-summary:diff")!.height).toBeGreaterThan(0);
  await app.press("Edited app.ts");
  expect(app.layout("id:turn-diff:parsed-edit")!.height).toBeGreaterThan(0);
});

test("Several keeps directory ink faint and counts plain beside actionable basenames", async () => {
  using app = await open("../App.tsx", { platform: "macos", width: 1100, height: 1000 });
  await app.press("id:page:agent-turn-changes");
  await app.press("id:changes-trigger");
  // agentui's row is named by its status's words, its path and its counts.
  const row = "id:changes-card >> role:button[added src/example.ts +1 −0]";
  const prefix = app.spanStyle(`${row} >> text:src/`);
  const count = app.spanStyle(`${row} >> text:+1 −0`);
  expect(prefix.color).toBe(count.color);
  expect(count.fontWeight).toBe(400);
  await app.press(row);
  expect(app.texts()).toContain("Opened: src/example.ts");
});

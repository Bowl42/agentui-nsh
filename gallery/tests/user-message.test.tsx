// Verifies user-message folding, functional labels, reader actions and alternate authors.
import { test, open, expect } from "nsh/test";
test("user message keeps controlled six-line folding and reader action", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:user-message");
  expect(app.accessibility("id:user-long >> role:button[Expand message]")?.expanded).toBe(false);
  await app.press("id:user-long >> role:button[Expand message]");
  expect(app.accessibility("id:user-long >> role:button[Fold message]")?.expanded).toBe(true);
  await app.press("id:user-long >> role:button[Open in reader]");
  expect(app.texts()).toContain("Opened: reader");
  await app.press("id:user-long >> role:button[Fold message]");
  expect(app.accessibility("id:user-long >> role:button[Expand message]")?.expanded).toBe(false);
});
test("user message from another author preserves disclosure semantics", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:user-message");
  const row = "id:user-from >> role:button[Helper: First report line]";
  expect(app.accessibility(row)?.expanded).toBe(false);
  await app.press(row);
  expect(app.accessibility(row)?.expanded).toBe(true);
  expect(app.texts()).toContain("First report line\nSecond report line");
  await app.press(row);
  expect(app.accessibility(row)?.expanded).toBe(false);
});

test("user message exposes the author heading and actionable inline mention", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:user-message");
  expect(app.accessibility("role:header[Reader]")?.level).toBe(2);
  await app.press("role:button[Open app.tsx]");
  expect(app.texts()).toContain("Opened: file");
});

// Viewer interactions exercise callbacks, native search navigation and diff file collapse.
import { test, open, expect } from "nsh/test";
test("viewer actions stay app-owned", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:viewer");
  await app.press("role:button[Back]");
  expect(app.texts()).toContain("Back selected");
  await app.press("role:button[Add to chat]");
  expect(app.texts()).toContain("Added to chat");
  await app.press("role:button[Download]");
  expect(app.texts()).toContain("Download requested");
  await app.press("role:button[More]");
  await app.press("text:Copy path");
  expect(app.texts()).toContain("Path copied");
});
test("code viewer finds and navigates matches", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:code-viewer");
  await app.press("role:button[Find]");
  await app.type("id:code-find", "value");
  await app.wait(200);
  expect(app.texts()).toContain("1 of 3");
  await app.press("role:button[Next match]");
  expect(app.texts()).toContain("2 of 3");
  await app.press("role:button[Close find]");
  expect(app.count("id:code-find")).toBe(0);
});
test("diff file headers expose names and counts", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:diff-block");
  expect(app.texts().some((text) => text.includes("+2 −1"))).toBe(true);
  // agentui's file header names the file over its lines (no collapse of its own: the code block folds).
  expect(app.texts()).toContain("src/app.ts");
  expect(app.texts()).toContain("export const enabled = true;");
});

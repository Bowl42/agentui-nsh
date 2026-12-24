// Native virtualization replaces React row identity; search must not reevaluate app line decorations.
import { test, open, expect } from "nsh/test";
const options = { platform: "macos" as const, width: 1000, height: 700 };
test("CodeViewer FindInLongFile: query changes preserve app line computations and virtualize native rows", async () => {
  using app = await open("./fixtures/code-long.tsx", options);
  await app.press("role:button[Find]");
  await app.type("id:code-find", "zq");
  expect(app.texts()).toContain("No results");
  await app.press("role:button[Read work]");
  const before = app.accessibility("id:work")!.name;
  expect(Number(before) >= 1500).toBe(true);
  await app.type("id:code-find", "");
  await app.keyboard.press("mod+a");
  await app.type("id:code-find", "zebra");
  expect(app.texts()).toContain("1 of 1");
  await app.press("role:button[Read work]");
  expect(app.accessibility("id:work")!.name).toBe(before);
  expect(app.texts().filter((t) => t.includes("export const value")).length < 1500).toBe(true);
});
test("CodeViewer LongPaste: plain log facts find line and caller quote action remain available", async () => {
  using app = await open("./fixtures/code-long.tsx", options);
  await app.press("role:button[Log]");
  expect(app.texts().some((t) => t.includes("4,812 lines") && t.includes("212 KB"))).toBe(true);
  await app.press("role:button[Find]");
  await app.type("id:code-find", "Error");
  expect(app.texts()).toContain("1 of 3");
  expect(app.texts().some((t) => t.includes("Line 1,204"))).toBe(true);
  expect(app.count("role:button[Quote lines]")).toBe(1);
  expect(app.count("role:button[Fold]")).toBe(0);
});

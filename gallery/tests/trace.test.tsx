// Native trace disclosures keep labels, nested state, result alignment and source actions.
import { expect, open, test } from "nsh/test";

test("trace rows disclose commands and open searchable results", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:trace");
  const row = app.layout("id:trace:command")!;
  const result = app.layout("id:trace:result")!;
  expect(row.x + row.width - result.x - result.width).toBeLessThan(24);
  expect(app.accessibility("id:trace:command")?.expanded).toBe(false);
  await app.press("id:trace:command");
  expect(app.accessibility("id:trace:command")?.expanded).toBe(true);
  expect(app.texts()).toContain("v24.0.0");
  await app.press("id:trace:command");
  expect(app.accessibility("id:trace:command")?.expanded).toBe(false);
  await app.press("Search example documentation");
  expect(app.shows("role:dialog[Example search]")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.shows("role:dialog[Example search]")).toBe(false);
});

test("trace failed tool opens and closes its error detail", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:trace");
  await app.press("id:trace:failed");
  expect(app.texts()).toContain("command not found: example-tool");
  await app.press("id:trace:failed");
  expect(app.accessibility("id:trace:failed")?.expanded).toBe(false);
});

test("trace reasoning opens with reduced motion and nested folds persist", async () => {
  const app = await open("../App.tsx", { reducedMotion: true, platform: "macos" });
  await app.press("id:page:trace");
  await app.press("id:trace:reasoning");
  expect(app.texts()).toContain(
    "Check the example build log first.\n\nThe example cache is empty, so the assets are rebuilt.",
  );
  await app.press("id:trace:reasoning");
  expect(app.accessibility("id:trace:reasoning")?.expanded).toBe(false);
  expect(app.texts()).toContain("The example cache is empty.");
  await app.press("Investigating example build");
  expect(app.texts()).not.toContain("The example cache is empty.");
  await app.press("Investigating example build");
  expect(app.texts()).toContain("The example cache is empty.");
});

test("trace source links route to the caller", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:trace");
  for (const name of ["Caching example outputs", "Example asset reference", "Example build hooks"]) {
    expect(app.shows(`role:link[${name}]`)).toBe(true);
    await app.press(`role:link[${name}]`);
    expect(app.texts()).toContain(`Opened ${name}`);
  }
});

test("trace scrolled steps retain words and stop their running state", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:trace");
  await app.scroll("id:trace:scroll", 2000);
  expect(app.accessibility("id:trace:step:30")?.busy).toBe(true);
  await app.press("Stop running");
  expect(app.accessibility("id:trace:step:30")?.busy).toBe(false);
});

test("WholeTurn closes and restores its failed-turn summary", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000, platform: "macos" });
  await app.press("id:page:trace");
  const row = "role:button[Worked for 2 minutes, 1 command failed]";
  expect(app.accessibility(row)?.expanded).toBe(true);
  expect(app.texts()).toContain("Read the example documentation next.");
  await app.press(row);
  expect(app.accessibility(row)?.expanded).toBe(false);
  expect(app.texts()).not.toContain("Read the example documentation next.");
  await app.press(row);
  expect(app.accessibility(row)?.expanded).toBe(true);
  expect(app.texts()).toContain("Read the example documentation next.");
});

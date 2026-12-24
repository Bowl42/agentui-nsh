// Source marker interactions and separator/border geometry use native keyboard controls.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/marker-stories.tsx";
test("default marker keeps readable muted text within its row", async () => {
  const app = await open(fixture, { platform: "macos" });
  const row = app.layout("id:plain")!,
    text = app.layout("text:A default marker")!;
  expect(row.height).toBeGreaterThanOrEqual(16);
  expect(text.y).toBeGreaterThanOrEqual(row.y);
  expect(text.y + text.height).toBeLessThanOrEqual(row.y + row.height);
  expect(app.spanStyle("text:A default marker").fontSize).toBe(14);
});
test("marker link precedes its keyboard action and activates exactly once", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.count("role:link[Marker as a link]")).toBe(1);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Actions: 1");
  expect(app.accessibility("id:running")?.role).toBe("group");
  expect(app.accessibility("id:running")?.name).toBe("Running the eval suite");
});
test("border markers reserve bottom padding and align their labels", async () => {
  const app = await open(fixture, { platform: "macos" });
  for (const [i, label] of [
    "Switched to release-candidate",
    "Reviewed 8 related files",
    "Opened implementation notes",
  ].entries()) {
    const row = app.layout(`id:border-${i}`)!,
      text = app.layout(`text:${label}`)!;
    expect(row.y + row.height - text.y - text.height).toBeGreaterThanOrEqual(8);
    expect(text.x - row.x).toBe(24);
  }
});
test("separator marker centers its smaller label between equal rules", async () => {
  const app = await open(fixture, { platform: "macos" });
  const row = app.layout("id:separator")!,
    text = app.layout("text:Conversation compacted")!;
  expect(row.height).toBe(24);
  expect(Math.abs(text.x + text.width / 2 - (row.x + row.width / 2))).toBeLessThan(1);
  expect(app.spanStyle("text:Conversation compacted").fontSize).toBe(12);
});
test("marker accordion expands from the keyboard and reveals work details", async () => {
  const app = await open(fixture, { platform: "macos" });
  for (let i = 0; i < 3; i++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:disclosure")?.expanded).toBe(true);
  expect(app.texts()).toContain("Listed the workspace, read three files and ran the tests.");
});
test("marker drawer opens with Enter closes with Escape and restores trigger focus", async () => {
  const app = await open(fixture, { platform: "macos", reducedMotion: true });
  for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitFor("role:dialog[File activity]");
  expect(app.texts()).toContain("lib/ai.ts");
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:dialog")).toBe(0);
  await app.keyboard.press("enter");
  await app.waitFor("role:dialog[File activity]");
});

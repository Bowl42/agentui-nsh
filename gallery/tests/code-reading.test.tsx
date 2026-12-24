// Source plain, progressive disclosure, fixed viewport and message composition behaviors.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/code-reading.tsx";
test("plain code without a header is the first keyboard focus target", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.count("id:plain:header")).toBe(0);
  await app.keyboard.press("tab");
  expect(app.texts()).toContain("Content focused");
  await app.keyboard.press("tab");
  expect(app.texts()).toContain("Content unfocused");
});
test("code show-more toggles by keyboard and retains the complete copied source", async () => {
  const app = await open("fixtures/code-show-more.tsx", { platform: "macos" });
  // The content (agentui's pre) folds; its code stays whole inside it.
  const before = app.layout("id:fold:content")!.height;
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("role:button[Show less 30 lines]")?.expanded).toBe(true);
  expect(app.layout("id:fold:content")!.height).toBeGreaterThan(before);
  await app.press("role:button[Copy]");
  expect(app.clipboard()!.split("\n").length).toBe(30);
  await app.press("role:button[Show less 30 lines]");
  expect(app.layout("id:fold:content")!.height).toBe(before);
});
test("fixed-height code scrolls its body while keeping the header still", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("role:button[Height]");
  const header = app.layout("id:height:header")!,
    content = app.layout("id:height:code")!;
  expect(app.layout("id:height:scroll")!.height).toBe(160);
  await app.scroll("id:height:scroll", 120);
  expect(app.layout("id:height:code")!.y).toBeLessThan(content.y);
  expect(app.layout("id:height:header")!.y).toBe(header.y);
});
test("wrapped code in a message stays inside the reading column", async () => {
  const app = await open(fixture, { platform: "macos" });
  await app.press("role:button[Message]");
  expect(app.layout("id:message-code")!.width).toBeLessThanOrEqual(320);
  expect(app.layout("id:message-code:code")!.height).toBeGreaterThan(40);
  expect(app.shows("text:The client reads the stream.")).toBe(true);
});

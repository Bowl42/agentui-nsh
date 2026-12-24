// Ports shared-frame play assertions to native bounds and control behavior.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/viewer-frame-stories.tsx",
  options = { width: 1000, height: 700, platform: "macos" as const };
test("Viewer Default: breadcrumb actions and edge-to-edge content retain the frame contract", async () => {
  using app = await open(fixture, options);
  for (const [button, result] of [
    ["Back", "Back selected"],
    ["acme", "Folder selected"],
    ["Add to chat", "Added"],
    ["Download", "Downloaded"],
  ]) {
    await app.press(`role:button[${button}]`);
    expect(app.texts()).toContain(result);
  }
  await app.press("role:button[More]");
  expect(app.count("role:menuitem[Copy path]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:menuitem[Copy path]")).toBe(0);
  expect(app.count("role:link[notes.txt]")).toBe(1);
  expect(app.texts()).toContain("Text · 1.2 KB");
  expect(app.layout("id:viewer-content")!.width).toBe(app.layout("role:region[notes.txt]")!.width);
});
test("Viewer ToolGroups: three separate 36-point islands and no empty tools", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[groups]");
  const groups = ["path", "tools", "actions"].map((name) => app.layout(`id:viewer-${name}-group`)!);
  for (const box of groups) expect(box.height).toBe(36);
  expect(groups[2]!.x - groups[1]!.x - groups[1]!.width >= 4).toBe(true);
  expect(groups[1]!.x - groups[0]!.x - groups[0]!.width > 40).toBe(true);
  expect(app.layout("role:button[Wrap lines]")!.height).toBe(28);
  await app.press("role:button[empty]");
  expect(app.count("id:viewer-tools-group")).toBe(0);
  expect(app.count("id:viewer-actions-group")).toBe(0);
});
test("Viewer MoreClosed: Escape returns focus without a tooltip until hover", async () => {
  using app = await open(fixture, options);
  // More, after the six modes, Back, the folder, Add to chat and Download (agentui's toolbar is a
  // row of buttons, no roving focus: its story focuses More).
  for (let i = 0; i < 11; i++) await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.count("role:menuitem[Copy path]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:menuitem[Copy path]")).toBe(0);
  expect(app.count("text:More")).toBe(0);
  await app.wait(200);
  await app.keyboard.press("enter");
  expect(app.count("role:menuitem[Copy path]")).toBe(1);
  await app.keyboard.press("escape");
  await app.hover("role:button[More]");
  await app.wait(800);
  expect(app.count("text:More")).toBe(1);
});
test("Viewer AmongOthers: side callbacks and position centered twelve points from content bottom", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[siblings]");
  await app.press("role:button[Next]");
  expect(app.texts()).toContain("Next requested");
  await app.press("role:button[Previous]");
  expect(app.texts()).toContain("Previous requested");
  const content = app.layout("id:viewer-content")!,
    pill = app.layout("id:viewer-position")!;
  expect(Math.abs(content.y + content.height - pill.y - pill.height - 12) < 1).toBe(true);
  expect(Math.abs(content.x + content.width / 2 - pill.x - pill.width / 2) < 1).toBe(true);
  expect(app.texts()).toContain("3 / 7");
});
test("Viewer AmongOthersFirst: first item has Next and position without Previous", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[first]");
  expect(app.count("role:button[Previous]")).toBe(0);
  expect(app.count("role:button[Next]")).toBe(1);
  expect(app.texts()).toContain("1 / 7");
});

test("Viewer DeepPath: collapsed ancestors retain their names and callbacks", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[deep]");
  // agentui's DeepPath: each folder shown has its name in sight, not cut (its width at least
  // its text's, to 16 points).
  expect(app.layout("role:button[T]")!.width >= Math.min(app.layout("text:T")!.width, 16) - 1).toBe(true);
  await app.press("role:button[Folders above]");
  await app.press("role:menuitem[example-long-folder]");
  expect(app.texts()).toContain("example-long-folder selected");
});

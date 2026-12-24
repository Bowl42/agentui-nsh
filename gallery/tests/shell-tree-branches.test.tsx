// Default source tree: aligned icons, elbows outside rows, selected descendant and independent navigation.
import { test, open, expect } from "nsh/test";
// On the Rust sidebar: a row is named by its title and status without " · "
// (agentui's).
test("Tree Default draws rounded branches outside the rows and retains parent navigation when folded", async () => {
  const app = await open("fixtures/shell-tree-branches.tsx", { platform: "macos", width: 1100, height: 800 });
  expect(app.count("role:button[Show all (5)]")).toBe(0);
  const parent = app.layout("id:sidebar-icon:parent")!;
  const child = app.layout("id:sidebar-icon:last")!;
  const row = app.layout("role:link[Check the config]")!;
  const elbow = app.layout("id:sidebar-branch:last")!;
  expect(child.x).toBe(app.layout("id:sidebar-title:parent")!.x);
  expect(app.layout("id:sidebar-icon:plain")!.x).toBe(parent.x);
  expect(elbow.x).toBe(parent.x + parent.width / 2);
  expect(elbow.x + elbow.width).toBe(row.x);
  expect(child.x - row.x).toBe(8);
  expect(elbow.y).toBeGreaterThanOrEqual(app.layout("role:link[Review the parser Running]")!.y + 32);
  expect(
    app.viewStyle("role:link[Check the config]")!.backgroundColor ===
      app.viewStyle("role:link[Fix retry test]")!.backgroundColor,
  ).toBe(false);
  expect(app.count("role:image[Waiting on a reply]")).toBe(1);
  await app.press("role:button[Hide 3 conversations under Review the parser]");
  expect(app.count("role:link[Second opinion]")).toBe(0);
  expect(app.count("role:link[Review the parser, 3 conversations Needs you]")).toBe(1);
  expect(app.accessibility("role:button[Show 3 conversations under Review the parser]")?.expanded).toBe(false);
  await app.press("role:link[Review the parser, 3 conversations Needs you]");
  expect(app.texts()).toContain("#/c/parent");
  await app.press("role:button[Show 3 conversations under Review the parser]");
  expect(app.count("role:link[Second opinion]")).toBe(1);
});

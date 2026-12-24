// Source Labels play plus expansion/helper labels, using distinct English caller words.
import { test, open, expect } from "nsh/test";
// On the Rust shell, agentui's panel bar: its title, the app's `actions` (here
// one expand button) and its close button; the TSX library's bar added an expand of its own.
test("Labels names the sidebar, pane splitter, breadcrumb and pane actions", async () => {
  const app = await open("fixtures/shell-labels-story.tsx", { platform: "macos", width: 1400, height: 800 });
  await app.waitFor("label:Files width");
  await app.waitUntil(() => app.count("label:Navigation width") === 0);
  expect(app.count("role:button[Show navigation]")).toBe(1);
  await app.press("role:button[Show navigation]");
  await app.waitFor("label:Navigation width");
  for (const label of ["Navigation width", "Files width"]) expect(app.count(`label:${label}`)).toBe(1);
  expect(app.count("role:navigation[Conversation path]")).toBe(1);
  expect(app.count("role:button[Toggle Sidebar]")).toBe(0);
  expect(app.count("role:button[Dismiss files]")).toBe(2);
  expect(app.count("role:button[Enlarge files]")).toBe(1);
  await app.press("role:button[Enlarge files] >> nth=0");
  expect(app.count("role:button[Reduce files]")).toBe(1);
  await app.press("role:button[Reduce files] >> nth=0");
  await app.press("role:button[Dismiss files] >> nth=1");
  expect(app.count("role:button[Enlarge files]")).toBe(0);
});

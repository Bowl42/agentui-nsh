// Source external-opening plays: keyboard activation proves the close destination.
import { test, open, expect } from "nsh/test";
// On the Rust shell: a press does not focus a button (as a native macOS
// button), and agentui's `returnFrom` moves only a focus that was in the panel, so the panel is
// closed from its Close button by the keyboard (the sixth Tab stop here, the fifth once the
// trigger is gone). With no trigger the focus goes to the main area, whose first stop is the
// sidebar's button: it opens the sidebar ("Projects").
const shell = () => open("./fixtures/panel-focus-stories.tsx", { platform: "macos", width: 1000, height: 800 });
async function closeByKeys(app: Awaited<ReturnType<typeof shell>>, stops: number) {
  for (let i = 0; i < stops; i++) await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.wait(300);
}
test("PanelOpenedByTheApp returns focus to the trigger", async () => {
  const app = await shell();
  await app.press("role:button[Show the file]");
  await app.waitFor("role:button[Close]");
  expect(app.count("role:button[Close]")).toBe(1);
  await closeByKeys(app, 6);
  expect(app.texts()).toContain("Closed: 1");
  expect(app.count("role:button[Close]")).toBe(0);
  await app.keyboard.press("space");
  await app.wait(300);
  expect(app.count("role:button[Close]")).toBe(1);
});
test("PanelWithoutTrigger returns focus to the main group", async () => {
  const app = await shell();
  await app.press("role:button[Remove trigger]");
  await app.press("role:button[Show the file]");
  await app.waitFor("role:button[Close]");
  await closeByKeys(app, 5);
  expect(app.texts()).toContain("Closed: 1");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.wait(300);
  expect(app.texts()).toContain("Projects");
});

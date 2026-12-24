// Checks native display wrappers against agentui interaction and accessibility behavior.
import { expect, open, test } from "nsh/test";
test("item row acts and disabled row refuses presses", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:item");
  await app.press("id:item:press");
  expect(app.texts()).toContain("Pressed 1");
  expect(app.accessibility("id:item:disabled")?.disabled).toBe(true);
  await expect(app.press("id:item:disabled")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  expect(app.texts()).toContain("Pressed 1");
});

test("item link covers the row and trailing actions remain siblings", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 1600 });
  await app.press("id:page:item");
  const row = app.accessibility("role:link[Example workspace]")!;
  expect(row.role).toBe("link");
  expect(JSON.stringify(row)).not.toContain('"role":"button"');
  await app.press("id:item:link", { position: { x: 4, y: 4 } });
  expect(app.texts()).toContain("Pressed 1");
  await app.press("id:item:action");
  expect(app.texts()).toContain("Pressed 11");
});

test("item keyboard visits row link then sibling action then button", async () => {
  const app = await open("fixtures/item.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Link opened");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action pressed");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Row pressed");
  expect(app.enabled("role:button[Archive]")).toBe(false);
});

test("item selected row exposes state and keeps a distinct background", async () => {
  const app = await open("fixtures/item.tsx", { platform: "macos" });
  expect(app.accessibility("id:current")?.selected).toBe(true);
  expect(app.viewStyle("id:current")?.backgroundColor).not.toBe(app.viewStyle("id:idle")?.backgroundColor);
});

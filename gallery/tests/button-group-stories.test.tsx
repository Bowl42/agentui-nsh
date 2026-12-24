// Source grouped-button and popup plays use ordinary sequential keyboard navigation.
import { test, open, expect } from "nsh/test";
test("button group basic visits Retry then Edit and invokes each action", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  expect(app.count("role:group[Chat actions] >> role:button")).toBe(2);
  for (const [id, value] of [
    ["retry", "Retry"],
    ["edit", "Edit"],
  ]) {
    await app.keyboard.press("tab");
    expect(app.viewStyle(`id:${id}`)?.opacity).toBe(0.75);
    await app.keyboard.press("enter");
    expect(app.texts()).toContain(`Action: ${value}`);
  }
});
test("button group input accepts typing before adjacent search action", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 3; n++) await app.keyboard.press("tab");
  await app.keyboard.press("a");
  expect(app.value("id:search")).toBe("a");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: Search");
});
test("button group text prefix stays outside tab order and names its input", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 5; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:model")?.opacity).toBe(0.75);
  await app.keyboard.press("tab");
  await app.keyboard.press("4");
  expect(app.value("id:tokens")).toBe("4");
  expect(app.accessibility("id:tokens")?.name).toBe("Max tokens");
});
test("button group dropdown traverses items and restores trigger focus on Escape", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 8; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:more")?.opacity).toBe(0.75);
  await app.keyboard.press("down");
  await app.waitFor("role:menu");
  expect(app.count("role:menuitem")).toBe(3);
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:menu")).toBe(0);
  expect(app.viewStyle("id:more")?.opacity).toBe(0.75);
});
test("button group select chooses the next currency with arrows", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 9; n++) await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.waitFor("role:listbox");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.count("role:listbox")).toBe(0);
  expect(app.texts()).toContain("Currency: eur");
});
test("button group field retains its name and independent step actions", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  expect(app.accessibility("id:width")?.name).toBe("Width");
  for (let n = 0; n < 12; n++) await app.keyboard.press("tab");
  await app.keyboard.press("mod+a");
  await app.type("id:width", "400");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.value("id:width")).toBe("399");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.value("id:width")).toBe("400");
});
test("button group pagination preserves boundaries and numbered page actions", async () => {
  const app = await open("fixtures/button-group-stories.tsx", { platform: "macos" });
  expect(app.enabled("role:button[Previous]")).toBe(false);
  await app.press("role:button[Next]");
  expect(app.texts()).toContain("Page: 2");
  await app.press("role:button[3]");
  expect(app.enabled("role:button[Next]")).toBe(false);
  await app.press("role:button[Previous]");
  expect(app.texts()).toContain("Page: 2");
});

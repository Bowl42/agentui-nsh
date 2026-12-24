// Source Default and regression coverage for composer focus forwarding.
import { test, open, expect } from "nsh/test";
test("addons and group padding focus their editor", async () => {
  const app = await open("./fixtures/input-group.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("text:12 results");
  expect(app.viewStyle("id:input")?.opacity).toBe(0.75);
  await app.keyboard.press("a");
  expect(app.value("id:input")).toBe("a");
  await app.press("text:Plain text");
  expect(app.viewStyle("id:editor")?.opacity).toBe(0.75);
  // agentui's add-ons focus the field; the group's own padding does not (the TSX library's did).
  await app.press("id:copy");
  expect(app.texts()).toContain("Actions: 1");
});

test("input group addon buttons activate by keyboard", async () => {
  const app = await open("./fixtures/input-group.tsx", { platform: "macos", width: 640, height: 480 });
  await app.press("text:12 results");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:copy")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Actions: 1");
});
test("input group disabled editor dims the group but disabled Send does not", async () => {
  const app = await open("./fixtures/input-group.tsx", { platform: "macos", width: 640, height: 480 });
  expect(app.viewStyle("id:disabled-group")?.opacity).toBe(0.5);
  expect(app.enabled("id:send")).toBe(false);
  expect(app.viewStyle("id:composer")?.opacity).toBe(1);
  await app.type("id:editor", "Summarise the run");
  expect(app.value("id:editor")).toBe("Summarise the run");
  await app.press("id:send");
  expect(app.texts()).toContain("Actions: 1");
});

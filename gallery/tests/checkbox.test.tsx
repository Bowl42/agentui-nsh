// Ports source checkbox Default, Disabled, WithTitle and InTable play behavior.
import { test, open, expect } from "nsh/test";
test("checkbox Space toggles once per press and disabled refuses input", async () => {
  const app = await open("./fixtures/checkbox.tsx", { platform: "macos", width: 640, height: 480 });
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:check")?.opacity).toBe(0.75);
  await app.keyboard.press("space");
  expect(app.accessibility("id:check")?.checked).toBe("true");
  expect(app.texts()).toContain("Calls: 1");
  await app.keyboard.press("space");
  expect(app.accessibility("id:check")?.checked).toBe("false");
  expect(app.texts()).toContain("Calls: 2");
  expect(app.enabled("label:Disabled notifications")).toBe(false);
});
test("checkbox description is part of its hit target and mixed selects all", async () => {
  const app = await open("./fixtures/checkbox.tsx", { platform: "macos", width: 640, height: 480 });
  expect(app.accessibility("id:title")?.checked).toBe("true");
  await app.press("text:You can enable or disable notifications.");
  expect(app.accessibility("id:title")?.checked).toBe("false");
  expect(app.accessibility("id:all")?.checked).toBe("mixed");
  await app.press("id:all");
  for (const id of ["all", "first", "second"]) expect(app.accessibility(`id:${id}`)?.checked).toBe("true");
  await app.press("id:all");
  for (const id of ["all", "first", "second"]) expect(app.accessibility(`id:${id}`)?.checked).toBe("false");
});

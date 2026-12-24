// Ports basic control Tab/Space/Enter and disabled stories using native controls.
import { test, open, expect } from "nsh/test";
test("switch and toggle keyboard activation precedes input typing", async () => {
  const app = await open("fixtures/control-stories.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility("id:switch")?.checked).toBe("true");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:switch")?.checked).toBe("false");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:toggle")?.pressed).toBe("true");
  await app.keyboard.press("space");
  expect(app.accessibility("id:toggle")?.pressed).toBe("false");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:input")?.opacity).toBe(0.75);
  await app.type("id:input", "sam");
  expect(app.value("id:input")).toBe("sam");
});
test("switch toggle and input disabled states reject interaction", async () => {
  const app = await open("fixtures/control-stories.tsx", { platform: "macos" });
  for (const id of ["disabled-switch", "disabled-toggle", "disabled-input"]) {
    expect(app.enabled(`id:${id}`)).toBe(false);
    await expect(app.press(`id:${id}`)).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  }
});

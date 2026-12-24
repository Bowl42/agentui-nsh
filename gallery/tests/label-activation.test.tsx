// Source Label WithCheckbox/WithInput/WithTextarea and Input WithLabel activation.
import { test, open, expect } from "nsh/test";
const fixture = "fixtures/label-activation.tsx";
test("checkbox label names and toggles its control exactly once", async () => {
  const app = await open(fixture, { platform: "macos" });
  expect(app.accessibility("id:terms")?.name).toBe("Accept terms and conditions");
  await app.press("text:Accept terms and conditions");
  expect(app.accessibility("id:terms")?.checked).toBe("true");
  expect(app.texts()).toContain("Changes: 1");
  await app.press("id:terms");
  expect(app.accessibility("id:terms")?.checked).toBe("false");
  expect(app.texts()).toContain("Changes: 2");
  // agentui: the label of a disabled control dims and takes no presses (pointer-events-none).
  await expect(app.press("text:Disabled checkbox")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  expect(app.accessibility("id:disabled-check")?.checked).toBe("false");
});
for (const [label, id, value] of [
  ["Username", "username", "sam"],
  ["Message", "message", "Read carefully"],
  ["Email", "email", "sam@example.com"],
] as const)
  test(`${label} label focuses its named editor`, async () => {
    const app = await open(fixture, { platform: "macos" });
    expect(app.accessibility(`id:${id}`)?.name).toBe(label);
    await app.press(`text:${label}`);
    await app.keyboard.press("a");
    expect(app.value(`id:${id}`)).toBe("a");
    // agentui: the label of a disabled control takes no presses (pointer-events-none).
    await expect(app.press("text:Disabled input")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
    await app.keyboard.press("b");
    expect(app.value("id:disabled")).toBe("");
    expect(app.value(`id:${id}`)).toBe("ab");
  });

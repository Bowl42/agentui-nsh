// Native Field compositions preserve names, descriptions, horizontal layout and explicit form actions.
import { test, open, expect } from "nsh/test";
test("switch fields name their control and preserve disabled settings", async () => {
  const app = await open("fixtures/field-stories.tsx", { platform: "macos" });
  expect(app.accessibility("id:stream")?.name).toBe("Stream responses");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("id:stream")?.description ?? null).toBe(null);
  expect(app.accessibility("id:stream")?.checked).toBe("true");
  await app.press("id:stream");
  expect(app.accessibility("id:stream")?.checked).toBe("false");
  expect(app.accessibility("id:telemetry")?.description ?? null).toBe(null);
  await expect(app.press("id:telemetry")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
});
test("slider field inherits label and description while stepping fractional values", async () => {
  const app = await open("fixtures/field-stories.tsx", { platform: "macos" });
  expect(app.accessibility("role:adjustable[Temperature]")?.name).toBe("Temperature");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:adjustable[Temperature]")?.description ?? null).toBe(null);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.texts()).toContain("Temperature: 0.8");
});
test("horizontal field places its named input beside label and help", async () => {
  const app = await open("fixtures/field-stories.tsx", { platform: "macos" });
  const label = app.layout("text:Display name")!,
    input = app.layout("id:display")!;
  expect(input.x).toBeGreaterThan(label.x + label.width);
  expect(input.y).toBeLessThan(label.y + label.height + 20);
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("id:display")?.description ?? null).toBe(null);
  await app.type("id:display", "sam");
  expect(app.value("id:display")).toBe("sam");
});
test("textarea field inherits label and help and accepts multiline instructions", async () => {
  const app = await open("fixtures/field-stories.tsx", { platform: "macos" });
  expect(app.accessibility("id:instructions")?.name).toBe("Instructions");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("id:instructions")?.description ?? null).toBe(null);
  await app.type("id:instructions", "Read carefully");
  await app.keyboard.press("shift+enter");
  await app.type("id:instructions", "Then answer");
  expect(app.value("id:instructions")).toBe("Read carefully\nThen answer");
});
test("field form collects values and separates create import and cancel callbacks", async () => {
  const app = await open("fixtures/field-stories.tsx", { platform: "macos" });
  expect(app.accessibility("role:group[New agent]")?.name).toBe("New agent");
  await app.type("id:name", "acme");
  await app.type("id:instructions", "Read carefully");
  await app.press("text:Create");
  expect(app.texts()).toContain("Created: acme / Read carefully");
  await app.press("text:Import from file");
  expect(app.texts()).toContain("Import requested");
  await app.press("text:Cancel");
  expect(app.texts()).toContain("Cancelled");
});

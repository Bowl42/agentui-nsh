// Source Button play assertions and size/accessible-name checks.
import { test, open, expect } from "nsh/test";
test("button Tab Enter invokes its callback once", async () => {
  const app = await open("fixtures/button.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:button")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Calls: 1");
});
test("disabled primary remains opaque and loading refuses duplicate presses", async () => {
  const app = await open("fixtures/button.tsx", { platform: "macos" });
  expect(app.viewStyle("id:disabled")?.effectiveOpacity).toBe(1);
  // agentui's loading button is disabled with a spinner; it does not say busy (no aria-busy).
  expect(app.accessibility("id:loading")?.busy).toBe(false);
  for (const id of ["disabled", "loading"]) {
    expect(app.enabled(`id:${id}`)).toBe(false);
    await expect(app.press(`id:${id}`)).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  }
  expect(app.texts()).toContain("Calls: 0");
});
test("button variants and icon targets preserve source size ladder and names", async () => {
  const app = await open("fixtures/button.tsx", { platform: "macos" });
  for (const [size, height] of [
    ["xs", 24],
    ["sm", 28],
    ["default", 32],
    ["lg", 36],
  ] as const) {
    for (const variant of ["default", "secondary", "outline", "ghost", "destructive", "link"]) {
      expect(app.layout(`id:${variant}-${size}`)?.height).toBe(height);
    }
    expect(app.layout(`id:icon-${size}`)?.width).toBe(height);
    expect(app.layout(`id:icon-${size}`)?.height).toBe(height);
    expect(app.accessibility(`id:icon-${size}`)?.name).toBe(`Add ${size}`);
  }
  expect(app.count("role:button[New chat]")).toBe(1);
  expect(app.count("role:button[Continue]")).toBe(1);
});

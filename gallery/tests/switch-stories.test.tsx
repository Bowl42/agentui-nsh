// Source switch description click and adjacent label activation through native content slots.
import { test, open, expect } from "nsh/test";
test("switch descriptive content toggles its control exactly once", async () => {
  const app = await open("fixtures/switch-stories.tsx", { platform: "macos" });
  await app.press("text:Tools that cannot change files or send data run without asking.");
  expect(app.accessibility("id:approve")?.checked).toBe("true");
  expect(app.accessibility("id:approve")?.name).toBe("Auto-approve read-only tools");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("id:approve")?.description ?? null).toBe(null);
  expect(app.texts()).toContain("Changes: 1");
  await app.press("text:Auto-approve read-only tools");
  expect(app.accessibility("id:approve")?.checked).toBe("false");
  expect(app.texts()).toContain("Changes: 2");
});
test("switch label content activates an initially checked switch", async () => {
  const app = await open("fixtures/switch-stories.tsx", { platform: "macos" });
  expect(app.accessibility("id:stream")?.checked).toBe("true");
  await app.press("text:Stream responses");
  expect(app.accessibility("id:stream")?.checked).toBe("false");
});

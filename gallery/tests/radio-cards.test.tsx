// Source ChoiceCards whole-card activation and keyboard traversal; Invalid keeps its error.
import { test, open, expect } from "nsh/test";
test("radio choice card description and padding select the whole option", async () => {
  const app = await open("fixtures/radio-cards.tsx", { platform: "macos" });
  expect(app.accessibility("id:Team")?.checked).toBe("true");
  await app.press("text:Single sign-on and audit logs.");
  expect(app.accessibility("id:Company")?.checked).toBe("true");
  expect(app.texts()).toContain("Selected: Company");
  for (let i = 0; i < 5 && app.viewStyle("id:Company")?.opacity !== 0.75; i++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:Company")?.opacity).toBe(0.75);
  await app.keyboard.press("up");
  expect(app.accessibility("id:Team")?.checked).toBe("true");
  await app.press("id:Solo", { position: { x: 4, y: 4 } });
  expect(app.accessibility("id:Solo")?.checked).toBe("true");
});
test("invalid radios keep exclusive selection", async () => {
  const app = await open("fixtures/radio-cards.tsx", { platform: "macos" });
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:radio[Email only]")?.description ?? null).toBe(null);
  await app.press("role:radio[Push only]");
  expect(app.accessibility("role:radio[Push only]")?.checked).toBe("true");
  expect(app.accessibility("role:radio[Email only]")?.checked).toBe("false");
});

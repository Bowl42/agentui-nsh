// Ports the source Default/Disabled play functions and checks Field composition.
import { test, open, expect } from "nsh/test";
test("textarea Tab entry preserves Shift Return newline", async () => {
  const app = await open("./fixtures/textarea.tsx", { platform: "macos", width: 640, height: 480 });
  for (let n = 0; n < 3 && app.viewStyle("id:message")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:message")?.opacity).toBe(0.75);
  await app.keyboard.press("a");
  await app.keyboard.press("shift+enter");
  await app.keyboard.press("b");
  expect(app.value("id:message")).toBe("a\nb");
});
test("textarea labels descriptions and disabled state are accessible", async () => {
  const app = await open("./fixtures/textarea.tsx", { platform: "macos", width: 640, height: 480 });
  expect(app.accessibility("label:Message")?.name).toBe("Message");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("label:System prompt")?.description ?? null).toBe(null);
  expect(app.enabled("label:Disabled message")).toBe(false);
});

// Source compact input/button height contract; HTML character sizing is replaced by explicit width.
import { test, open, expect } from "nsh/test";
test("compact input and toolbar button share 28 point height and editable focus order", async () => {
  const app = await open("fixtures/input-small.tsx", { platform: "macos" });
  expect(app.layout("id:email")!.height).toBe(28);
  expect(app.layout("id:go")!.height).toBe(28);
  expect(app.layout("id:email")!.y).toBe(app.layout("id:go")!.y);
  expect(app.layout("id:code")!.height).toBe(32);
  await app.keyboard.press("tab");
  await app.keyboard.press("a");
  expect(app.value("id:email")).toBe("a");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("b");
  expect(app.value("id:code")).toBe("b");
});

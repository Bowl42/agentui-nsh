// Manager API checks lifecycle, replacement and dismissal through the native stack.
import { test, open, expect } from "nsh/test";
test("toast manager replaces a loading notification and expires it", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:toast");
  await app.press("id:show-loading");
  expect(app.count("text:Saving workspace")).toBe(1);
  await app.press("id:show-managed");
  expect(app.count("text:Saving workspace")).toBe(0);
  expect(app.count("text:Workspace saved")).toBe(1);
  // agentui's toast enter + exit use --motion-slide (400ms each; old TSX used 200ms/150ms).
  await app.wait(3000);
  expect(app.count("text:Workspace saved")).toBe(0);
  await app.press("id:show-loading");
  await app.press("id:dismiss-managed");
  await app.wait(500);
  expect(app.count("text:Saving workspace")).toBe(0);
});

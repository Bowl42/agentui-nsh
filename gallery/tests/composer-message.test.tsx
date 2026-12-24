// Read-only native node views expose file activation and real link roles in the original order.
import { open, test, expect } from "nsh/test";
test("Sent keeps inline files actionable and links addressable", async () => {
  const app = await open("./fixtures/composer-message.tsx", { platform: "macos", width: 640, height: 360 });
  await app.waitFor("role:button[spec.pdf]");
  expect(app.layout("id:sent-chip:image")!.height).toBe(24);
  await app.press("role:button[spec.pdf]");
  await app.waitFor("Opened: spec");
  await app.press("role:link[Build guide]");
  await app.waitFor("Opened: https://example.com/guide");
});

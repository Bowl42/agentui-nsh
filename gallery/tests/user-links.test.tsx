// Documents native inline-box wrapping limits while guarding link semantics.
import { test, open, expect } from "nsh/test";
test("native message links preserve their name icon and app-owned destination", async () => {
  using app = await open("fixtures/user-links.tsx", { width: 784, height: 500 });
  const url = "https://example.com/guide/" + "long-address-without-breaks".repeat(4);
  expect(app.accessibility("id:link")?.role).toBe("link");
  expect(app.accessibility("id:link")?.name).toBe(url);
  expect(app.layout("id:icon")!.width).toBe(14);
  await app.press("id:link");
  expect(app.texts()).toContain(url);
  expect(app.layout("id:opened")!.height).toBeGreaterThan(0);
});

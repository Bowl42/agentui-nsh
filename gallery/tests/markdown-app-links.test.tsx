// Source AppLinks preserves allowed custom URLs for the caller and rejects an unlisted scheme.
import { open, test, expect } from "nsh/test";
test("AppLinks keeps allowed destinations in caller chips and blocks other protocols", async () => {
  using app = await open("./fixtures/markdown-app-links.tsx", { platform: "macos", width: 900, height: 600 });
  expect(app.count("id:acme://conversation/sample")).toBe(1);
  expect(app.count("id:acme://agent/sam")).toBe(1);
  expect(app.count("id:other://x")).toBe(0);
  expect(app.texts().join(" ")).toContain("[blocked]");
  expect(app.accessibility("id:acme://conversation/sample")!.name).toBe("the release thread");
});

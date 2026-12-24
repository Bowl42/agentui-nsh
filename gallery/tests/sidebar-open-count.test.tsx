// agentui's tree project row: open, it keeps its count; closed, its most
// pressing status stands in the count's place.
import { test, open, expect } from "nsh/test";
test("an open tree project shows its count and a closed one its status", async () => {
  using app = await open("./fixtures/sidebar-open-count.tsx", { platform: "macos", width: 1000, height: 600 });
  expect(app.count("id:sidebar-project-count:app")).toBe(1);
  expect(app.accessibility("id:sidebar-project-count:app")!.name).toBe("2");
  await app.press("id:sidebar-project-name:app");
  expect(app.count("id:sidebar-project-count:app")).toBe(0);
});

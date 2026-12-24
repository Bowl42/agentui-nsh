// Ports the source no-pill contract: only the end action remains in a narrow column.
import { expect, open, test } from "nsh/test";
test("NarrowNoPill hides heading navigation while keeping the end jump", async () => {
  using app = await open("./fixtures/outline-stories.tsx", { platform: "macos", width: 450, height: 700 });
  expect(app.count("role:button")).toBe(1);
  expect(app.count("role:navigation")).toBe(0);
  expect(app.count("role:button[Previous section]")).toBe(0);
  expect(app.count("role:button[Next section]")).toBe(0);
  await app.press("Jump to end · 2 screens");
  expect(app.texts()).toContain("End jumps 1");
});

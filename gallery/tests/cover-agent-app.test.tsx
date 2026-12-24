// Source InAgentApp keeps the sidebar outside a cover page's container.
import { test, open, expect } from "nsh/test";
test("InAgentApp covers the main pane and leaves the sidebar beside it", async () => {
  const app = await open("./fixtures/cover-agent-app.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("Add people");
  const pane = app.layout("id:main-pane")!,
    cover = app.layout("id:cover:content")!;
  expect(cover.x).toBe(pane.x);
  expect(cover.width).toBe(pane.width);
  expect(cover.x > 0).toBe(true);
});

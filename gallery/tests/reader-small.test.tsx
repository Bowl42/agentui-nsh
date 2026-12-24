// Source SmallWindow requires an aside at 1010pt and the caller menu before the close control.
import { open, test, expect } from "nsh/test";
test("SmallWindow keeps the outline beside the text and menu before close", async () => {
  using app = await open("./fixtures/reader-small.tsx", { platform: "macos", width: 1010, height: 800 });
  await app.waitFor("role:dialog[Acme release notes]");
  expect(app.count("role:navigation[On this answer]")).toBe(1);
  const outline = app.layout("id:reader:outline")!,
    content = app.layout("id:reader:content")!;
  expect(outline.x + outline.width).toBeLessThanOrEqual(content.x);
  const more = app.layout("role:button[More]")!,
    close = app.layout("role:button[Close]")!;
  expect(more.x + more.width).toBeLessThanOrEqual(close.x);
});

// Source icon and muted variants retain centered spacing and theme-resolved colors.
import { test, open, expect } from "nsh/test";
test("empty icon media and content remain centered with source spacing", async () => {
  const app = await open("fixtures/empty-stories.tsx", { platform: "macos" });
  const outer = app.layout("id:icon-empty")!,
    header = app.layout("id:icon-header")!,
    media = app.layout("id:icon-media")!,
    content = app.layout("id:icon-content")!;
  expect(media.width).toBe(32);
  expect(media.height).toBe(32);
  expect(media.x + media.width / 2).toBe(outer.x + outer.width / 2);
  expect(content.x + content.width / 2).toBe(outer.x + outer.width / 2);
  expect(content.y - header.y - header.height).toBe(16);
  const title = app.layout("text:Nothing to see here")!;
  expect(title.y - media.y - media.height).toBe(16);
  expect(app.layout("role:button[New run]")!.width).toBeLessThan(content.width);
});
for (const colorScheme of ["light", "dark"] as const) {
  test(`empty muted surface and text resolve theme colors in ${colorScheme}`, async () => {
    const app = await open("fixtures/empty-stories.tsx", { platform: "macos", colorScheme });
    expect(app.viewStyle("id:muted-empty")?.backgroundColor).toBe(app.viewStyle("id:muted-probe")?.backgroundColor);
    expect(app.spanStyle("text:No chats found").color).toBe(app.spanStyle("text:Normal ink").color);
    expect(app.spanStyle("text:No chats match your search.").color).toBe(app.spanStyle("text:Muted ink").color);
    expect(app.spanStyle("text:No chats found").color).not.toBe(
      app.spanStyle("text:No chats match your search.").color,
    );
  });
}

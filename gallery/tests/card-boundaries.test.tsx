// Source header/footer borders and 60-percent viewport scroll containment.
import { test, open, expect } from "nsh/test";
test("bordered card header reserves spacing before its rule and separates body and footer", async () => {
  const app = await open("fixtures/card-boundaries.tsx", { platform: "macos", width: 800, height: 600 });
  const card = app.layout("id:border-card")!,
    header = app.layout("id:header")!,
    description = app.layout("text:Both the header and footer have one.")!,
    content = app.layout("id:content")!,
    footer = app.layout("id:footer")!;
  expect(header.width).toBe(card.width - 2);
  expect(header.y + header.height - description.y - description.height).toBe(17);
  expect(content.y - header.y - header.height).toBe(16);
  expect(footer.y - content.y - content.height).toBe(16);
  expect(app.layout("role:button[Footer with Border]")!.width).toBe(footer.width - 32);
});
test("scrollable card caps at sixty percent of the window and takes keyboard focus", async () => {
  const app = await open("fixtures/card-boundaries.tsx", { platform: "macos", width: 800, height: 600 });
  expect(app.layout("id:scroll-card")!.height).toBe(360);
  expect(app.accessibility("id:scroll-card")?.name).toBe("Long request");
  const before = app.layout("text:Request 1: Read the files and report the result.")!.y;
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.scroll("id:scroll-card", 180);
  expect(app.layout("text:Request 1: Read the files and report the result.")!.y).toBeLessThan(before);
  expect(app.layout("id:scroll-card")!.height).toBe(360);
});

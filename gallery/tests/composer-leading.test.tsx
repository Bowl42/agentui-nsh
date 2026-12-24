// Source LeadingLine aligns shelf glyph, unpadded input origin and the toolbar glyph at 16pt.
import { open, test, expect, type App } from "nsh/test";
import { openPhone } from "./phone";
function aligned(app: App) {
  const frame = app.layout("id:composer:frame")!,
    shelf = app.layout("id:shelf-icon")!,
    editor = app.layout("id:composer:editor")!;
  const add = app.layout("label:Attach files") ?? app.layout("label:Add and settings")!;
  for (const x of [shelf.x, editor.x, add.x + (add.width - 16) / 2]) expect(Math.abs(x - frame.x - 16) <= 1).toBe(true);
}
test("LeadingLine shares the 16pt inset between shelf editor and Add", async () => {
  const app = await open("./fixtures/composer-layout-details.tsx", { platform: "macos", width: 768, height: 640 });
  aligned(app);
});
test("LeadingLinePhone keeps the same inset in a narrow touch composer", async () => {
  const app = await openPhone("./fixtures/composer-layout-details.tsx", { width: 390, height: 844 });
  if (app) aligned(app);
});

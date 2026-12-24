// Secret storage belongs to the caller; the composer only offers and inserts the returned reference.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-secret.tsx", { width: 900, height: 600, platform: "macos" });
test("SecretDetected balances choices and marks detected text as code", async () => {
  const app = await start();
  await app.waitFor("role:button[Save as $EXAMPLE_KEY]");
  const bar = app.layout("id:composer:secret")!,
    words = app.layout("id:composer:secret:words")!,
    choice = app.layout("id:composer:secret:choice")!,
    save = app.layout("id:composer:secret:save")!;
  expect(Math.abs(choice.x - words.x - words.width - (save.x - choice.x - choice.width))).toBeLessThanOrEqual(1);
  expect(bar.x + bar.width - save.x - save.width).toBe(4);
  expect(app.spanStyle("id:composer:editor >> text:example-secret-sentinel")?.fontFamily).toBe("ui-monospace");
  await app.press("Keep as text");
  expect(app.shows("id:composer:secret")).toBe(false);
  expect(app.value("id:composer:editor")).toBe("Use example-secret-sentinel");
});
test("SecretSaved replaces detected text with the caller reference", async () => {
  const app = await start();
  await app.press("role:button[Save as $EXAMPLE_KEY]");
  await app.waitFor("Saved: 1");
  expect(app.value("id:composer:editor")?.includes("example-secret-sentinel")).toBe(false);
  expect(app.shows("id:composer:secret")).toBe(false);
  expect(app.texts()).toContain(
    '["Use ",{"type":"mention","id":"secret:example","label":"EXAMPLE_KEY","trigger":"$"}]',
  );
});
test("FencePasteSecret offers saving for pasted text inside code", async () => {
  const app = await start();
  await app.press("Code draft");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.paste("id:composer:editor", { text: "example-secret-sentinel" });
  await app.waitFor("role:button[Save as $EXAMPLE_KEY]");
  expect(app.texts()).toContain('["```\\nexample-secret-sentinel"]');
});

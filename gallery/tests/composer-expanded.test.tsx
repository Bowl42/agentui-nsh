// Expanded writing preserves the native editor; preview and Escape never consume the draft.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-expanded.tsx", { width: 800, height: 800 });
test("Expand preserves the draft through preview writing and collapse", async () => {
  const app = await start();
  const before = app.value("id:composer:editor");
  const height = app.layout("id:composer:frame")!.height;
  await app.press("label:Expand");
  await app.waitFor("id:composer:expanded-header");
  expect(app.layout("id:composer:frame")!.height).toBeGreaterThan(height + 100);
  await app.press("role:tab[Preview]");
  await app.waitFor("text:Upgrade");
  expect(app.shows("id:composer:editor")).toBe(false);
  await app.press("role:tab[Write]");
  await app.keyboard.press("Escape");
  expect(app.shows("id:composer:expanded-header")).toBe(false);
  expect(app.value("id:composer:editor")).toBe(before);
  await app.keyboard.press("ctrl+shift+e");
  await app.waitFor("id:composer:expanded-header");
  await app.keyboard.press("mod+shift+e");
  await app.waitUntil(() => !app.shows("id:composer:expanded-header"));
});
test("ExpandedWhileRunning consumes only the first Escape", async () => {
  const app = await start();
  await app.press("label:Expand");
  await app.keyboard.press("Escape");
  expect(app.shows("Stops: 0")).toBe(true);
  await app.keyboard.press("Escape");
  await app.waitFor("Stops: 1");
});
test("ExpandPreviewProps applies the heading offset once and exposes level four", async () => {
  const app = await start();
  await app.press("Nest headings");
  await app.press("label:Expand");
  await app.press("role:tab[Preview]");
  await app.waitFor("text:Release notes");
  expect(app.accessibility("role:header[Release notes]")?.level).toBe(4);
  expect(app.accessibility("role:header[Upgrade]")?.level).toBe(5);
  expect(app.shows("text:Upgrade")).toBe(true);
});

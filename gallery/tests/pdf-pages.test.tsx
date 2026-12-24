// Caller text pages cover source page rail, fitted geometry, zoom, and cross-page match navigation.
import { test, open, expect } from "nsh/test";
import { zoomButton } from "./viewer-zoom";
test("PdfViewer pages: rail navigation zoom and explicit text find retain page identity", async () => {
  using app = await open("./fixtures/pdf-pages.tsx", { platform: "macos", width: 600, height: 700 });
  expect(app.texts()).toContain("PDF · 4 pages · 1.4 MB");
  expect(app.accessibility("id:pdf-page-status")!.name).toBe("Page 1 of 4");
  await app.press("role:button[Next page]");
  expect(app.texts()).toContain("2 / 4");
  await app.press("role:button[Page 4 of 4]");
  expect(app.accessibility("role:button[Page 4 of 4]")!.selected).toBe(true);
  expect(app.layout("id:pdf-page:0")!.width).toBeLessThan(595);
  await app.press(zoomButton(app));
  // agentui's zoom menu: its steps, 100% among them (the TSX library had "Actual size").
  await app.press("role:menuitemradio[100%]");
  expect(app.layout("id:pdf-page:0")!.width).toBe(595);
  await app.press("role:button[Zoom 100%]");
  await app.press("role:menuitemradio[Fit]");
  expect(app.layout("id:pdf-page:0")!.width).toBeLessThan(595);
  await app.press("role:button[Find]");
  // The find bar's field is agentui's ViewerFind, named by the bar (the TSX library's own
  // field was pdf-query).
  await app.type("id:pdf-find", "composer");
  expect(app.count("id:pdf-text:0")).toBe(1);
  expect(app.texts()).toContain("1 of 8");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("2 of 8");
  const find = app.layout("id:pdf-find")!,
    pages = app.layout("id:pdf-pages")!;
  expect(Math.round(pages.x + pages.width - find.x - find.width)).toBe(12);
  expect(Math.round(find.width)).toBe(Math.min(304, Math.round(pages.width - 24)));
  await app.keyboard.press("escape");
  expect(app.count("id:pdf-find")).toBe(0);
  await app.keyboard.press("ctrl+f");
  expect(app.count("id:pdf-find")).toBe(1);
});

test("Page names resolve beyond the formatter cache capacity", async () => {
  using app = await open("./fixtures/pdf-many-labels.tsx", { platform: "macos", width: 600, height: 700 });
  await app.waitFor("role:region[Sheet 137 of 137]");
  await app.waitFor("role:button[Sheet 137 of 137]");
  for (let page = 1; page <= 137; page++) {
    const label = `Sheet ${page} of 137`;
    expect(app.accessibility(`id:pdf-page:${page - 1}`)?.name).toBe(label);
    expect(app.count(`role:button[${label}]`)).toBe(1);
  }
});

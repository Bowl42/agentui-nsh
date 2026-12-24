// Verifies PDF source handling without treating a WebView load event as proof of PDF page navigation.
import { test, open, expect } from "nsh/test";
import { pdfInlineDocument } from "../../src/components/pdf-viewer";
test("PDF inline sources cannot turn remote URLs or markup into unchecked subresources", () => {
  expect(pdfInlineDocument("https://example.com/guide.pdf")).toBe(undefined);
  expect(pdfInlineDocument('data:application/pdf;base64,AA\" onload=\"alert(1)')).toBe(undefined);
  expect(pdfInlineDocument("data:application/pdf;base64,JVBERi0xLjQ=")?.includes('type="application/pdf"')).toBe(true);
});
test("PDF native surface exposes document name and no unsupported find or page actions", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:pdf-viewer");
  expect(app.count("id:pdf-document")).toBe(1);
  expect(app.texts()).toContain("PDF · 2 pages");
  expect(app.count("role:button[Find]")).toBe(0);
  // agentui keeps its page buttons with only a src: the platform viewer is told the page by its
  // address (the TSX library had none).
  expect(app.count("role:button[Next page]")).toBe(1);
});

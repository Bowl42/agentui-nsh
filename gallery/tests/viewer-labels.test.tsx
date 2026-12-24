import { test, open, expect } from "nsh/test";

const start = () => open("./fixtures/viewer-labels.tsx", { width: 1024, height: 1000, platform: "macos" });

test("LongRun formats the actual remaining character count", async () => {
  using app = await start();
  await app.press("Reveal 588");
  expect(app.shows("Reveal 588")).toBe(false);
});

test("UsageSummaryRows names the provenance control with the supplied label", async () => {
  using app = await start();
  expect(app.count("label:Explain Calls")).toBe(1);
  expect(app.count("label:Inspect Runs")).toBe(1);
});

test("FilesViewer formats the visible file count", async () => {
  using app = await start();
  expect(app.texts().join(" ")).toContain("Entries 1");
});

test("PdfViewer passes page number and count to the label", async () => {
  using app = await start();
  expect(app.texts()).toContain("Sheet 1 of 1");
});

test("TerminalViewer mounts the active session status node", async () => {
  using app = await start();
  expect(app.count("id:rich-status")).toBe(1);
});


test("LongText forwards its formatter to the long run", async () => {
  using app = await start();
  await app.waitFor("Expand 688");
});

test("Terminal status belongs to facts and Clear receives the original session", async () => {
  using app = await start();
  expect(app.count("id:viewer-facts >> id:rich-status")).toBe(1);
  await app.press("Clear");
  expect(app.texts()).toContain("Original session");
});

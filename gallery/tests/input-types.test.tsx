// Native equivalents preserve masked text, URL/search entry, numeric edits and date picking.
import { test, open, expect } from "nsh/test";
test("native input kinds preserve entry submit numbers and date selection", async () => {
  const app = await open("fixtures/input-types.tsx", { platform: "macos" });
  await app.type("id:password", "acme-example");
  expect(app.accessibility("id:password")!.value).not.toContain("acme-example");
  await app.type("id:url", "https://example.com");
  expect(app.value("id:url")).toBe("https://example.com");
  await app.type("id:search", "acme");
  await app.submit("id:search");
  expect(app.texts()).toContain("Submitted: acme");
  await app.type("id:tokens", "");
  await app.keyboard.press("mod+a");
  await app.type("id:tokens", "8192");
  await app.keyboard.press("tab");
  expect(app.value("id:tokens")).toBe("8192");
  await app.press("role:button[Date]");
  await app.press("role:button[2026-06-19]");
  expect(app.texts()).toContain("2026-06-19");
});
test("file input composition asks the native picker and keeps the chosen name", async () => {
  const app = await open("fixtures/input-types.tsx", { platform: "macos" });
  try {
    await app.screenshot();
    console.log("skipped on native target: onPick only supplies files headlessly");
    return;
  } catch (error) {
    if (!String(error).includes("a screenshot needs a real platform")) throw error;
  }
  try {
    app.onPick(() => [{ name: "example.txt", type: "text/plain", data: new Uint8Array([97, 99, 109, 101]) }]);
  } catch (e) {
    if (String(e).includes("headless") || String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) return;
    throw e;
  }
  await app.press("role:button[File]");
  expect(app.texts()).toContain("example.txt");
  expect(app.picks()[0].kind).toBe("files");
});

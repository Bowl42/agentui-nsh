// Source local addresses, files-only and own-toolbar stories use native inputs and retained pages.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/browser-integration.tsx",
  options = { width: 1000, height: 700, platform: "macos" as const };
test("Browser LocalAddresses: host forms normalize through address input without navigation to the host", async () => {
  using app = await open(fixture, options);
  for (const [typed, url] of [
    ["localhost:5173/pricing", "http://localhost:5173/pricing"],
    ["127.0.0.1:3000", "http://127.0.0.1:3000/"],
    ["linux-box:8080", "http://linux-box:8080/"],
    ["example.com:8443", "https://example.com:8443/"],
  ]) {
    await app.type("id:browser-address", "");
    await app.keyboard.press("mod+a");
    await app.type("id:browser-address", typed!);
    await app.keyboard.press("enter");
    expect(app.value("id:browser-address")).toBe(url);
  }
  await app.type("id:browser-address", "");
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  expect(app.value("id:browser-address")).toBe("");
  // Native NSTextField exposes the empty value but not its placeholder as an accessibility child.
  try {
    await app.screenshot("out/browser-address-empty.png");
  } catch (error) {
    if (!String(error).includes("a screenshot needs a real platform")) throw error;
    expect(app.count("text:Enter an address")).toBe(1);
  }
});
test("Browser FilesOnly: double opening selects the file without creating a page", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Files only]");
  await app.press("role:treeitem[package.json]");
  await app.press("role:treeitem[package.json]");
  expect(app.accessibility("role:treeitem[package.json]")?.selected).toBe(true);
  expect(app.texts()).toContain("Tabs 2");
  expect(app.count("role:region[Files]") > 0).toBe(true);
});
test("Browser OwnToolbar: custom view owns history while hidden native toolbar stays absent", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Own view]");
  expect(app.count("role:toolbar")).toBe(1);
  await app.press("role:button[Back]");
  expect(app.value("id:own-address")).toBe("https://example.com/");
  await app.press("role:tab[Browser]");
  expect(app.value("id:browser-address")).toBe("https://example.com/");
  expect(app.count("id:own-address")).toBe(0);
  await app.press("role:tab[Own view]");
  expect(app.value("id:own-address")).toBe("https://example.com/");
});

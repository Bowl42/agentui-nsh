// Browser story checks: address normalization, tab histories, pinning, and retained custom pages.
import { test, open, expect } from "nsh/test";
test("Browser navigation opens once, preserves history, and updates without a new entry", async () => {
  using app = await open("./fixtures/browser-helpers.tsx", { platform: "macos" });
  const { navigation } = JSON.parse(app.accessibility("id:result")!.name);
  expect(navigation.openedTabs).toBe(2);
  expect(navigation.navPagesAfterDedup).toBe(2);
  expect(navigation.updatedTitle).toBe("Updated");
  expect(navigation.branchIds).toEqual(["one", "four"]);
});
test("Browser Address: normalize web addresses and reject executable schemes", async () => {
  using app = await open("./fixtures/browser-helpers.tsx", { platform: "macos" });
  const { address } = JSON.parse(app.accessibility("id:result")!.name);
  expect(address.example).toBe("https://example.com/");
  expect(address.portDocs).toBe("https://example.com:8443/docs");
  expect(address.javascript).toBe(true);
  expect(address.file).toBe(true);
  expect(address.blank).toBe(true);
});
test("Browser tabs keep custom content and pinned pages while closing ordinary tabs", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser");
  expect(app.count("role:button[Close Notes]")).toBe(0);
  await app.press("role:tab[Notes]");
  await app.type("id:browser-note", "kept");
  await app.press("role:tab[example.com]");
  await app.press("role:tab[Notes]");
  expect(app.value("id:browser-note")).toBe("kept");
  await app.press("role:button[Open code]");
  expect(app.count("role:tab[app.ts]")).toBe(1);
  await app.press("role:button[Open code]");
  expect(app.count("role:tab[app.ts]")).toBe(1);
  await app.press("role:button[Close app.ts]");
  expect(app.count("role:tab[app.ts]")).toBe(0);
});
test("Browser NewTab and EmptyStart: start actions and suggested pages", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser");
  await app.press("role:button[New tab]");
  expect(app.count("role:tab[New tab]")).toBe(1);
  await app.press("role:button[Terminal]");
  expect(app.shows("text:Actions: 1")).toBe(true);
  await app.press("role:button[New tab]");
  expect(app.count("role:tab[New tab]")).toBe(2);
  await app.press("role:button[Close all]");
  expect(app.count("role:tablist[Open pages]")).toBe(0);
  await app.press("role:button[app.ts]");
  expect(app.count("role:tab[app.ts]")).toBe(1);
});

test("Browser repeated visits retain distinct history and current navigation replaces content", async () => {
  using app = await open("./fixtures/browser-helpers.tsx", { platform: "macos" });
  const { repeated } = JSON.parse(app.accessibility("id:result")!.name);
  expect(repeated.revisitedTitles).toEqual(["one", "two", "Revisited"]);
  expect(repeated.replacedIndex).toBe(1);
  expect(repeated.replacedTitles).toEqual(["one", "Replaced", "Revisited"]);
  expect(repeated.forwardTitle).toBe("Revisited");
});

test("Browser Address: typed replacement normalizes rejects unsafe schemes and deduplicates history", async () => {
  using app = await open("./fixtures/browser-stories.tsx", { width: 1000, height: 700 });
  await app.type("id:browser-address", "example.com");
  await app.submit("id:browser-address");
  expect(app.value("id:browser-address")).toBe("https://example.com/");
  expect(app.enabled("role:button[Back]")).toBe(true);
  expect(app.accessibility("role:tab[example.com]")?.selected).toBe(true);
  await app.keyboard.press("mod+a");
  await app.type("id:browser-address", "javascript:alert(1)");
  await app.submit("id:browser-address");
  expect(app.value("id:browser-address")).toBe("https://example.com/");
  await app.keyboard.press("mod+a");
  await app.type("id:browser-address", "https://example.com/");
  await app.submit("id:browser-address");
  await app.press("role:button[Back]");
  expect(app.accessibility("role:tab[Browser]")?.selected).toBe(true);
});
test("Browser Empty: no tab strip or navigation toolbar without pages or start content", async () => {
  using app = await open("./fixtures/browser-stories.tsx", { width: 1000, height: 700 });
  await app.press("role:button[Empty browser]");
  expect(app.texts()).toContain("Nothing open");
  expect(app.count("role:toolbar")).toBe(0);
  expect(app.count("role:tablist")).toBe(0);
  expect(app.count("id:browser-address")).toBe(0);
});
test("Browser EmptyWithActions: caller actions remain available without navigation", async () => {
  using app = await open("./fixtures/browser-stories.tsx", { width: 1000, height: 700 });
  await app.press("role:button[Empty with actions]");
  expect(app.texts()).toContain("Nothing open");
  expect(app.count("role:toolbar")).toBe(0);
  expect(app.count("role:tablist")).toBe(0);
  await app.press("role:button[Panel menu]");
  expect(app.texts()).toContain("Panel calls: 1");
});

// Source console and network plays verify native row bounds, filtering and retained selection.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/browser-diagnostics.tsx",
  options = { width: 1000, height: 700, platform: "macos" as const };
test("BrowserWeb Console: compact rows show complete hover text and scoped error actions", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Console, 2 errors]");
  expect(app.accessibility("role:button[Console, 2 errors]")?.pressed).toBe("true");
  expect(app.layout("role:region[Console]")!.height).toBe(256);
  expect(app.count("role:list[Console] >> role:group")).toBe(4);
  expect(app.layout("id:console:1")!.height).toBe(28);
  await app.hover("text:TypeError: A price is missing from the selected plan");
  await app.wait(200);
  expect(app.count("text:TypeError: A price is missing from the selected plan")).toBe(2);
  await app.hover("id:browser-filter");
  await app.wait(200);
  expect(app.accessibility("id:console-count:1")?.name).toBe("3");
  expect(app.count("role:button[Ask agent]")).toBe(2);
  await app.press("id:console:1 >> role:button[Ask agent]");
  expect(app.texts()).toContain("Ask browser:1");
  expect(app.layout("id:browser-filter")!.width).toBe(128);
  expect(app.layout("id:browser-filter")!.height).toBe(24);
  await app.type("id:browser-filter", "vite");
  expect(app.count("role:list[Console] >> role:group")).toBe(2);
  await app.press("role:button[Close console]");
  expect(app.count("role:region[Console]")).toBe(0);
  expect(app.accessibility("role:button[Console, 2 errors]")?.pressed).toBe("false");
});
test("BrowserWeb Network: counts status timing failed treatment, the tab kept and the filter cleared on reopening", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[Console, 2 errors]");
  expect(app.texts()).toContain("Console 2");
  expect(app.texts()).toContain("Network 5");
  await app.press("role:tab[Network]");
  expect(app.count("role:table[Network] >> role:row")).toBe(6);
  for (const heading of ["Method", "URL", "Status", "Time", "Size"])
    expect(app.count(`role:columnheader[${heading}]`)).toBe(1);
  for (const value of ["41 ms", "2.2 KB", "Failed", "2.00 s", "Pending"]) expect(app.texts()).toContain(value);
  expect(app.viewStyle("id:request:missing")?.backgroundColor).toBe(
    app.viewStyle("id:request:failed")?.backgroundColor,
  );
  expect(app.viewStyle("id:request:ok")?.backgroundColor).not.toBe(app.viewStyle("id:request:failed")?.backgroundColor);
  await app.type("id:browser-filter", "api");
  expect(app.count("role:table[Network] >> role:row")).toBe(4);
  await app.press("role:button[Close console]");
  await app.press("role:button[Console, 2 errors]");
  // agentui: the tab shown is the view's (kept); the filter is the drawer's
  // own state, gone with it (browser-web.tsx BrowserConsole useState).
  expect(app.accessibility("role:tab[Network]")?.selected).toBe(true);
  expect(app.count("role:table[Network] >> role:row")).toBe(6);
});
test("BrowserRemote DarkScheme: caller remote page receives both preference changes", async () => {
  using app = await open(fixture, options);
  expect(app.texts()).toContain("Offline page");
  await app.press("role:button[Viewport]");
  await app.press("role:switch[Dark color scheme]");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("View browser:true");
  await app.press("role:button[Viewport]");
  await app.press("role:switch[Dark color scheme]");
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("View browser:false");
});

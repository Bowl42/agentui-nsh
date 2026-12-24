// BrowserWeb stories exercise caller-owned errors, diagnostics, filtering and takeover.
import { test, open, expect } from "nsh/test";
test("BrowserWeb LoadFailed: reason and Retry call the owner", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser-web");
  await app.press("role:button[Simulate failure]");
  expect(app.shows("text:Could not load example.com")).toBe(true);
  expect(app.shows("text:The server answered 502 Bad Gateway.")).toBe(true);
  await app.press("role:button[Retry]");
  expect(app.shows("text:Reload requested")).toBe(true);
  expect(app.shows("text:The server answered 502 Bad Gateway.")).toBe(false);
});
test("BrowserWeb Console and Network: filter, ask, refresh and preserve drawer tab", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser-web");
  await app.press("role:button[Console, 1 error]");
  expect(app.shows("text:TypeError: Missing price")).toBe(true);
  await app.press("role:button[Ask agent]");
  expect(app.shows("text:Asked: 1")).toBe(true);
  await app.press("role:tab[Network]");
  expect(app.count("role:table[Network]")).toBe(1);
  expect(app.shows("text:Failed")).toBe(true);
  expect(app.shows("text:Pending")).toBe(true);
  await app.press("role:button[Refresh requests]");
  expect(app.shows("text:Requests refreshed")).toBe(true);
  await app.type("id:browser-filter", "session");
  expect(app.shows("text:Failed")).toBe(false);
  await app.press("role:button[Close console]");
  await app.press("role:button[Console, 1 error]");
  expect(app.count("role:table[Network]")).toBe(1);
  expect(app.shows("text:Pending")).toBe(true);
});
test("BrowserWeb AgentUsing and DarkScheme: callbacks retain app ownership", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800, platform: "macos" });
  await app.press("id:page:browser-web");
  await app.press("role:button[Agent takes over]");
  expect(app.shows("text:Agent is using the browser · Reading the page")).toBe(true);
  await app.press("role:button[Take over]");
  expect(app.shows("text:Reader control")).toBe(true);
  await app.press("role:button[Viewport]");
  await app.press("role:switch[Dark color scheme]");
  expect(app.shows("text:Dark: true")).toBe(true);
});

test("BrowserWeb NetworkOnly: five requests and a header without diagnostic tabs", async () => {
  using app = await open("./fixtures/browser-web-stories.tsx", { width: 1000, height: 800 });
  await app.press("role:button[Only requests]");
  await app.press("role:button[Console]");
  expect(app.count("role:region[Network] >> role:tablist")).toBe(0);
  expect(app.count("role:table[Network] >> role:row")).toBe(6);
});
test("BrowserWeb RefreshNetwork: refresh belongs only to the network panel", async () => {
  using app = await open("./fixtures/browser-web-stories.tsx", { width: 1000, height: 800 });
  await app.press("role:button[Console, 1 error]");
  expect(app.layout("role:region[Console]")!.height).toBe(256);
  expect(app.count("role:button[Refresh requests]")).toBe(0);
  await app.press("role:tab[Network]");
  await app.press("role:button[Refresh requests]");
  expect(app.texts()).toContain("Refresh calls: 1");
  expect(app.count("role:tabpanel")).toBe(1);
  expect(app.count("role:list[Console]")).toBe(0);
});
test("BrowserWeb ResolveAddress: recent search and typed address both use caller resolution", async () => {
  using app = await open("./fixtures/browser-web-stories.tsx", { width: 1000, height: 800 });
  await app.press("role:button[pricing page · A search]");
  expect(app.texts()).toContain("Resolved: pricing page");
  expect(app.value("id:browser-address")).toBe("https://example.com/search?q=pricing%20page");
  await app.type("id:browser-address", "example.com:8443");
  await app.submit("id:browser-address");
  expect(app.texts()).toContain("Resolved: example.com:8443");
  expect(app.value("id:browser-address")).toBe("https://example.com:8443/");
});

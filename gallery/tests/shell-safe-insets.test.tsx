// Phone safe-area and synthetic software-keyboard coverage for the shell's shared bounds.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size and `modules` fakes (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
// On the Rust shell: agentui's part names (`agent-app-header`, `-dock`, `-panel-bar`) and default
// label (`Expand`) where the TSX library had its own.
const safeArea = { top: 59, bottom: 34, left: 0, right: 0 };
for (const height of [0, 300])
  headlessTest(`Phone shell respects safe area with keyboard height ${height}`, async () => {
    const app = await open("fixtures/shell-safe-insets.tsx", {
      platform: "ios",
      width: 390,
      height: 844,
      safeArea,
      modules: { nsh: { keyboardFrame: { height, duration: 0 } } },
    });
    // Below 640pt the main column is full-bleed, as agentui's `sm:` inset card.
    expect(app.layout("id:agent-app-header")!.y).toBe(59);
    const dock = app.layout("id:agent-app-dock")!;
    expect(dock.y + dock.height).toBe(844 - Math.max(34, height));
    const composer = app.layout("id:composer:frame")!;
    expect(dock.y + dock.height - composer.y - composer.height).toBe(8);
    await app.press("text:Inset host");
    await app.waitUntil(() => app.layout("id:agent-app-header")!.y === 59);
    const embeddedDock = app.layout("id:agent-app-dock")!;
    expect(embeddedDock.y + embeddedDock.height).toBe(844 - Math.max(34, height));
    await app.press("id:agent-app-header >> role:button[Toggle Sidebar]");
    const row = app.layout("role:button[Example conversation]")!;
    expect(row.y).toBeGreaterThanOrEqual(59);
  });
headlessTest("Phone cover and expanded panel clear the status bar", async () => {
  const app = await open("fixtures/shell-safe-insets.tsx", { platform: "ios", width: 390, height: 844, safeArea });
  await app.press("text:Open cover");
  expect(app.layout("id:safe-cover:header")!.y).toBe(59);
  await app.press("label:Back");
  await app.press("text:Open panel");
  expect(app.layout("id:agent-app-panel-bar")!.y).toBeGreaterThanOrEqual(59);
  await app.press("role:button[Expand]");
  expect(app.layout("id:agent-app-panel-bar")!.y).toBe(59);
});

for (const device of [
  { name: "notched phone", width: 390, height: 844, top: 59, bottom: 34 },
  { name: "SE", width: 375, height: 667, top: 20, bottom: 0 },
])
  headlessTest(`Sidebar header and named area grid clear safe bounds on ${device.name}`, async () => {
    const app = await open("fixtures/shell-safe-insets.tsx", {
      platform: "ios",
      width: device.width,
      height: device.height,
      safeArea: { top: device.top, bottom: device.bottom, left: 0, right: 0 },
    });
    await app.press("id:agent-app-header >> role:button[Toggle Sidebar]");
    expect(app.layout("id:sidebar-safe-heading")!.y).toBeGreaterThanOrEqual(device.top);
    const areas = "role:navigation[Areas]";
    const first = app.layout(`${areas} >> role:button[Chat]`)!;
    for (const label of ["Chat", "Files", "Settings"]) {
      expect(app.count(`${areas} >> text:${label}`)).toBe(1);
      const row = app.layout(`${areas} >> role:button[${label}]`)!;
      expect(row.y).toBe(first.y);
      expect(row.height).toBeGreaterThanOrEqual(48);
      expect(row.y + row.height).toBeLessThanOrEqual(device.height - device.bottom);
    }
  });

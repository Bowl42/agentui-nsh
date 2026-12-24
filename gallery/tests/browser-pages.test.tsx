// Pages: seven native surfaces, compact address display, embedded toolbars, facts, and tree disclosure.
// Note: agentui's CodePage uppercases language facts (`TS · 3 lines`) and labels wrap `Wrap`,
// ViewerFrame renders `id:viewer-toolbar` inside `role:region[name]` (no `role:toolbar`), and
// MediaViewer uses `id:viewer-zoom-group` (the frozen TSX library used lowercase `ts`, `Wrap lines`,
// `role:toolbar[name]`, and `id:media-zoom`).
import { test, open, expect } from "nsh/test";
test("Browser Pages: seven page kinds expose their native viewer controls and facts", async () => {
  using app = await open("./fixtures/browser-pages.tsx", { platform: "macos", width: 1000, height: 760 });
  expect(app.count("role:tablist[Open pages] >> role:tab")).toBe(7);
  expect(app.value("id:browser-address")).toBe("https://example.com/");
  expect(app.count("id:browser-address-display")).toBe(1);
  await app.press("role:button[More]");
  expect(app.count("role:menuitem[Open in a new window]")).toBe(1);
  await app.keyboard.press("escape");
  await app.press("role:tab[images.ts]");
  expect(app.count("id:browser-address")).toBe(0);
  expect(app.count("role:navigation")).toBe(0);
  expect(app.texts()).toContain("TS · 3 lines");
  expect(app.count("role:region[images.ts] >> id:viewer-toolbar >> role:button[Find]")).toBe(1);
  await app.press("role:button[Wrap]");
  expect(app.accessibility("role:button[Wrap]")!.pressed).toBe("true");
  expect(app.count("role:button[Reload]")).toBe(0);
  await app.press("role:tab[Changes]");
  expect(app.texts()).toContain("1 file · +1 −1");
  await app.press("role:tab[pnpm build]");
  await app.press("role:button[Inspect terminal]");
  await app.waitUntil(() => app.accessibility("id:terminal-output")!.name.includes("built in 41s"));
  expect(app.accessibility("id:terminal-output")!.name.includes("[32m")).toBe(false);
  await app.press("role:tab[Sign-in page]");
  expect(app.count("id:viewer-zoom-group")).toBe(1);
  await app.press("role:tab[Voice note]");
  expect(app.count("role:button[Play]")).toBe(1);
  await app.press("role:tab[Files]");
  await app.waitFor("role:treeitem[src]");
  expect(app.accessibility("role:treeitem[src]")!.expanded).toBe(false);
  await app.press("role:treeitem[src]");
  await app.keyboard.press("right");
  expect(app.accessibility("role:treeitem[src]")!.expanded).toBe(true);
  expect(app.count("role:treeitem[deploy.ts]")).toBe(1);
});

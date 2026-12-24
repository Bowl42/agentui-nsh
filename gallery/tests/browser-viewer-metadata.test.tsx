// Viewers subset: native viewers receive their caller metadata and actions; URL downloads require a native export API.
import { test, open, expect } from "nsh/test";
test("Browser Viewers: folder paths image facts transcripts PDF pages and terminal metadata reach embedded viewers", async () => {
  using app = await open("./fixtures/browser-viewer-metadata.tsx", { platform: "macos", width: 900, height: 760 });
  expect(app.count("role:option")).toBe(3);
  expect(app.count("id:browser-address")).toBe(0);
  expect(app.texts()).toContain("acme");
  expect(app.texts()).toContain("public");
  await app.press("role:tab[hero.png]");
  await app.press("role:button[More]");
  expect(app.texts()).toContain("1600 × 1067 · PNG · 412 KB");
  await app.keyboard.press("escape");
  await app.press("role:button[Download]");
  expect(app.texts()).toContain("download:hero");
  await app.press("role:button[Add to chat]");
  expect(app.texts()).toContain("chat:hero.png");
  await app.press("role:tab[narration.mp3]");
  expect(app.texts()).toContain("Release notes, read aloud");
  expect(app.texts()).toContain("The composer now queues a message while a turn runs.");
  await app.press("role:tab[release-notes.pdf]");
  expect(app.texts()).toContain("Release v0.1.9 · 1");
  await app.press("role:button[Next page]");
  expect(app.texts()).toContain("2 / 2");
  await app.press("role:tab[plans.csv]");
  expect(app.texts()).toContain("5 rows · 4 columns · CSV");
  await app.press("role:tab[pnpm dev]");
  // Note: agentui's Browser passes terminal `status` directly ("12m") rather than prepending
  // "Running · ", and TerminalViewer's session tabs live in `role:tablist[Terminals]` with
  // accessible names including `, Running` / `, Exited` (`src/components/terminal-viewer.tsx:208-211`, af666c4).
  expect(app.count("role:tablist[Terminals] >> role:tab[pnpm dev, Running]")).toBe(1);
  expect(app.count("role:tablist[Terminals] >> role:tab[zsh, Exited]")).toBe(1);
  expect(app.texts()).toContain("12m");
});

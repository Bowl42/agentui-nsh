// v0.1.55 cover inset deducts window space outside its pane and inherits shell chrome.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part name (`agent-app-dock`) where the TSX library had `app-dock`.
test("CoverPage inherits shell bottom inset without padding a raised pane twice", async () => {
  const app = await open("fixtures/cover-bottom-inset.tsx", { platform: "macos", width: 1000, height: 800 });
  const dock = app.layout("id:agent-app-dock")!;
  const text = app.layout("text:Dock content")!;
  expect(dock.y + dock.height - text.y - text.height).toBe(Math.max(24, 40 - (800 - dock.y - dock.height)));
  await app.press("text:Open cover");
  const full = app.layout("id:bottom-cover:content")!;
  expect(full.y + full.height).toBe(760);
  await app.press("text:Toggle raised pane");
  await app.waitUntil(() => app.layout("id:bottom-cover:content")?.height === 740);
  expect(app.layout("id:bottom-cover:content")!.height).toBe(740);
});

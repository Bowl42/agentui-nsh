// Pins source supplied durations, functional labels and image-only viewer membership.
import { test, expect, open } from "nsh/test";
const start = () => open("./fixtures/media-player-stories.tsx", { platform: "macos", width: 900, height: 1000 });
test("KnownDuration formats hours before any recording is loaded", async () => {
  using app = await start();
  // agentui's bar shows where it is and its length apart.
  expect(app.shows("id:known >> text:0:00")).toBe(true);
  expect(app.shows("id:known >> text:1:02:05")).toBe(true);
  expect(app.shows("id:known >> role:button[Play]")).toBe(true);
});
test("PlayerStates keep unloaded media inert and route explicit load requests", async () => {
  using app = await start();
  expect(app.count("id:states >> role:group[Generating]")).toBe(2);
  expect(app.shows("id:states >> text:Generating · 12s")).toBe(true);
  expect(app.shows("id:states >> text:Generating · 3s")).toBe(true);
  expect(app.count("id:states >> role:button[Play]")).toBe(0);
  const wide = app.layout("id:states:frame:0")!;
  expect(Math.round((wide.width / wide.height) * 9)).toBe(16);
  expect(app.layout("id:states:frame:1")!.height).toBe(400);
  // agentui's recording keeps its controls' place: h-9.
  expect(app.layout("id:states:frame:2")!.height).toBe(36);
  expect(app.shows("id:states >> text:1:05")).toBe(true);
  // agentui's words: "Load video, 8.1 MB", "Load recording, 1.2 MB".
  await app.press("Load video, 8.1 MB");
  await app.press("Load recording, 1.2 MB");
  expect(app.texts()).toContain("Requested video audio ");
  expect(app.shows("role:image[Acme missing video]")).toBe(true);
});
test("Mixed opens only images in the viewer when recordings intervene", async () => {
  using app = await start();
  await app.press("role:button[First mixed image]");
  await app.waitFor("role:dialog[First mixed image]");
  expect(app.texts()).toContain("1 of 2");
  await app.press("Next image");
  expect(app.texts()).toContain("2 of 2");
  expect(app.shows("role:dialog[Second mixed image]")).toBe(true);
});
test("Labels retains functional position words navigation dismissal and transcript", async () => {
  using app = await start();
  await app.press("Read transcript");
  expect(app.texts()).toContain("Sample transcript");
  await app.press("role:button[First labelled image]");
  await app.waitFor("role:dialog[First labelled image]");
  expect(app.shows("role:button[Dismiss media]")).toBe(true);
  await app.press("Forward image");
  expect(app.texts()).toContain("Picture 2 from 2");
  await app.press("Back image");
  expect(app.texts()).toContain("Picture 1 from 2");
  await app.press("Dismiss media");
  expect(app.count("role:dialog")).toBe(0);
});

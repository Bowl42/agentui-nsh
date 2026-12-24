// Verifies actual native playback and callback ownership; headless also records speaker commands.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
const start = () => open("./fixtures/media-audio.tsx", { platform: "macos", width: 800, height: 1200 });
test("OneAtATime pauses the previous player and repeated play keeps the same owner", async () => {
  using app = await start();
  await app.press("role:group[First recording] >> role:button[Play]");
  await app.waitUntil(() => app.shows("role:group[First recording] >> role:button[Pause]"));
  await app.press("role:button[Start second]");
  await app.waitUntil(() => app.shows("role:group[Second recording] >> role:button[Pause]"));
  expect(app.shows("role:group[First recording] >> role:button[Play]")).toBe(true);
  await app.press("role:button[Start second]");
  expect(app.shows("role:group[Second recording] >> role:button[Pause]")).toBe(true);
});
test("OneAtATimeAcross shares playback ownership across galleries", async () => {
  using app = await start();
  await app.press("id:across-one >> role:button[Play]");
  await app.waitUntil(() => app.shows("id:across-one >> role:button[Pause]"));
  await app.press("id:across-two >> role:button[Play]");
  await app.waitUntil(() => app.shows("id:across-two >> role:button[Pause]"));
  expect(app.shows("id:across-one >> role:button[Play]")).toBe(true);
});
test("Controlled seeks through a player handle and receives the ended callback", async () => {
  const headless = await isHeadless();
  using app = await start();
  await app.press("Go to 0:02");
  await app.waitUntil(() => app.texts().includes("Position 2"));
  await app.press("role:group[First recording] >> role:button[Play]");
  if (headless) await app.endAudio();
  else await app.press("Go near end");
  await app.waitUntil(() => app.texts().includes("Ended"));
});
test("PlayerFailed reports the native missing-recording failure", async () => {
  const headless = await isHeadless();
  using app = await start();
  if (headless) {
    console.log("Headless AudioPlayer does not decode source files; native failure checked on macOS.");
    return;
  }
  // agentui's audio failure wording (`agentui/src/components/media-viewer.tsx:125`, af666c4).
  await app.waitUntil(() => app.texts().includes("This recording cannot be played"));
  expect(app.count("id:failed >> role:button[Play]")).toBe(0);
});

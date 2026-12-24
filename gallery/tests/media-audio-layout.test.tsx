// Pins the audio card's half-column width, loaded metadata, action targets and transcript disclosure.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Audio preloads metadata in a half-column card with usable transcript and caller actions", async () => {
  const headless = await isHeadless();
  using app = await open("./fixtures/media-audio-layout.tsx", { platform: "macos", width: 784, height: 700 });
  await app.waitFor(`text:Voice message · ${headless ? "1:00" : "0:10"}`);
  expect(app.layout("id:audio:card:0")!.width).toBe(368);
  expect(app.layout("id:media-seek")!.width).toBeGreaterThan(0);
  // The app's Download is its own 44-point button. agentui's Transcript is an xs button (24
  // tall); its larger place for a finger (`touchLarge`, 12pt slop -> 48pt target) is on coarse
  // pointers only.
  const download = app.layout("role:button[Download]")!;
  expect(download.width).toBeGreaterThanOrEqual(44);
  expect(download.height).toBeGreaterThanOrEqual(44);
  expect(app.layout("role:button[Transcript]")!.height).toBe(24);
  expect(app.count("text:A made-up transcript.")).toBe(0);
  await app.press("Transcript");
  expect(app.shows("text:A made-up transcript.")).toBe(true);
  await app.press("Download");
  expect(app.texts()).toContain("Downloads 1");
});

test("Audio phone: Transcript stays 24pt tall and accepts taps in its 48pt touch target", async () => {
  const headless = await isHeadless();
  let phone;
  try {
    phone = await open("./fixtures/media-audio-layout.tsx", { platform: "ios", width: 390, height: 700 });
  } catch (error) {
    if (String(error).includes("`platform` is unsupported on --target")) return;
    throw error;
  }
  using app = phone;
  await app.waitFor(`text:Voice message · ${headless ? "1:00" : "0:10"}`);
  const box = app.layout("role:button[Transcript]")!;
  expect(box.height).toBe(24);
  expect(app.count("text:A made-up transcript.")).toBe(0);
  // agentui's touchLarge (-inset-3 = 12pt slop -> 48pt tall touch target):
  // tap 10pt below the 24pt visual box to open, and 6pt above (clear of media-bar) to close.
  await app.press("role:button[Transcript]", { position: { x: box.width / 2, y: box.height + 10 } });
  expect(app.shows("text:A made-up transcript.")).toBe(true);
  await app.press("role:button[Transcript]", { position: { x: box.width / 2, y: -6 } });
  expect(app.count("text:A made-up transcript.")).toBe(0);
});

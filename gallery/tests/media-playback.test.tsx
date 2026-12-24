// Playback interactions use native controls; decoded metadata and failure events are checked by media-playback.native.js.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const fixture = "./fixtures/media-playback.tsx",
  options = { platform: "macos" as const, width: 1000, height: 700 };
test("MediaViewer Video: arrow seeking mute and duration facts", async () => {
  const headless = await isHeadless();
  using app = await open(fixture, options);
  // agentui's videoFacts (`agentui/src/components/media-viewer.tsx`, af666c4) includes decoded
  // pixel dimensions when the platform decodes the video (32 × 32 on macOS; none on headless).
  expect(app.texts()).toContain(headless ? "0:48 · MP4 · 8.1 MB" : "32 × 32 · 0:48 · MP4 · 8.1 MB");
  await app.press("id:media-playback");
  await app.keyboard.press("right");
  // agentui's bar shows where it is and its length apart ("0:05", "0:48").
  expect(app.texts()).toContain("0:05");
  await app.press("role:button[Mute]");
  expect(app.count("role:button[Unmute]")).toBe(1);
  await app.press("role:button[Play]");
  expect(app.count("role:button[Pause]")).toBe(1);
});
test("MediaViewer Audio: transcript seeks copies and retains speed and loop state", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[audio]");
  expect(app.accessibility("role:button[0:00 First line]")!.selected).toBe(true);
  // agentui's waveform says where it is in words (`aria-valuetext`).
  expect(app.accessibility("role:adjustable[Seek]")!.value).toBe("0:00 of 0:48");
  const activeColor = app.spanStyle("text:0:00 >> nth=0").color,
    inactiveColor = app.spanStyle("text:0:09 >> nth=0").color;
  expect(activeColor === inactiveColor).toBe(false);
  await app.press("role:button[0:09 A queued message]");
  expect(app.spanStyle("text:0:09 >> nth=0").color).toBe(activeColor);
  expect(app.spanStyle("text:0:00 >> nth=0").color).toBe(inactiveColor);
  expect(app.accessibility("role:adjustable[Seek]")!.value).toBe("0:09 of 0:48");
  expect(app.accessibility("role:button[0:09 A queued message]")!.selected).toBe(true);
  // agentui's keys are the waveform's, and a press on it seeks there (its middle: 0:24).
  await app.press("id:media-viewer-waveform");
  expect(app.accessibility("role:adjustable[Seek]")!.value).toBe("0:24 of 0:48");
  await app.keyboard.press("right");
  expect(app.accessibility("role:adjustable[Seek]")!.value).toBe("0:29 of 0:48");
  expect(app.count("id:media-peak-played")).toBe(58);
  await app.keyboard.press("home");
  expect(app.count("id:media-peak-played")).toBe(0);
  await app.press("role:button[Copy transcript]");
  await app.waitFor("role:button[Copied]");
  expect(app.accessibility("id:copied-text")!.name).toContain("0:09 A queued message");
  await app.press("role:button[Speed 1×]");
  expect(app.count("role:button[Speed 1.25×]")).toBe(1);
  await app.press("role:button[Loop]");
  expect(app.accessibility("role:button[Loop]")!.pressed).toBe("true");
});
// agentui's AudioView calls onCopyTranscript and then says "Copied"; a handler that throws stops it
// there, its error going on to the page, and the button still says "Copy transcript" (the TSX library
// caught it and said "Could not copy", agentui's word for a refusing clipboard alone).
test("MediaViewer AudioNoClipboard: a refused transcript write reports failure without success", async () => {
  using app = await open(fixture, options);
  await app.press("role:button[copy-failed]");
  await app.press("role:button[Copy transcript]");
  expect(app.count("role:button[Copied]")).toBe(0);
  expect(app.count("role:button[Copy transcript]")).toBe(1);
});

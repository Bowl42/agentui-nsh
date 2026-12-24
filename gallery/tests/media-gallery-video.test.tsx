// Covers the Video story's native card, named decoder, overlay controls and caller action.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
for (const colorScheme of ["light", "dark"] as const)
  test(`Video keeps controls inside its aspect frame and reports playback in ${colorScheme}`, async () => {
    const headless = await isHeadless();
    using app = await open("fixtures/media-gallery-video.tsx", {
      platform: "macos",
      width: 784,
      height: 700,
      colorScheme,
    });
    if (!headless) await app.waitFor("text:Screen recording · 0:48");
    const frame = app.layout("id:media-video-frame")!,
      bar = app.layout("id:media-video-bar")!;
    expect(app.layout("id:gallery:card:0")!.width).toBe(560);
    expect(Math.round((frame.width / frame.height) * 9)).toBe(16);
    expect(bar.y >= frame.y && bar.y + bar.height <= frame.y + frame.height).toBe(true);
    expect(app.count("label:demo.mp4")).toBeGreaterThanOrEqual(1);
    const action = app.layout("role:button[Download]")!;
    expect(action.width).toBeGreaterThanOrEqual(44);
    expect(action.height).toBeGreaterThanOrEqual(44);
    await app.press("Download");
    expect(app.texts()).toContain("Downloads: 1");
    await app.press("Mute");
    expect(app.shows("role:button[Unmute]")).toBe(true);
    await app.press("Play");
    await app.waitFor("role:button[Pause]");
    if (!headless) await app.waitUntil(() => app.texts().some((t) => /^Progress events: [1-9]/.test(t)));
    await app.press("Pause");
    expect(app.shows("role:button[Play]")).toBe(true);
    if (!headless) await app.screenshot(`out/media-gallery-video-${colorScheme}.png`);
  });

// Image copying uses the selected version, reports clipboard refusal, and resets status on version changes.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `modules` stand-ins (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("MediaViewer Copy image: selected source reaches the native clipboard and failures remain visible", async () => {
  using app = await open("./fixtures/media-images.tsx", {
    width: 1000,
    height: 700,
    platform: "macos",
    modules: {
      nsh: {
        "Image.getSize": () => ({ width: 1600, height: 1067 }),
        "Image.prefetch": () => undefined,
        "Clipboard.writeImage": (src: string) => {
          if (!decodeURIComponent(src).includes('width="1200"')) throw new Error("Clipboard refused");
        },
      },
    },
  });
  await app.press("role:radio[Original]");
  await app.press("role:button[Copy image]");
  await app.waitFor("role:button[Copied]");
  await app.press("role:radio[Version 2]");
  expect(app.count("role:button[Copy image]")).toBe(1);
  await app.press("role:button[Copy image]");
  await app.waitFor("role:button[Could not copy]");
});

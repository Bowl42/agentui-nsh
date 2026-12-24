// The source ImageFailed play induces decode failure instead of passing an explicit error prop.
// The viewer is the Rust one, as agentui's: its failure is ViewerUnsupported's title with the file's
// name, and it has no `error` or `onRetry` (the TSX library's): the fixture's onRetry is not taken,
// so no "Try again" shows. The test asserts agentui's.
import { test, open, expect } from "nsh/test";
test("MediaViewer ImageFailed: failed image decode announces the failure with the name, as agentui (no retry)", async () => {
  const options = { platform: "macos" as const, width: 800, height: 600 };
  let opened;
  try {
    opened = await open("./fixtures/media-failure.tsx", {
      ...options,
      modules: {
        nsh: {
          "Image.getSize": () => {
            throw new Error("Invalid image");
          },
        },
      },
    });
  } catch (error) {
    if (!String(error).includes("unsupported") && !String(error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    opened = await open("./fixtures/media-failure.tsx", options);
  }
  using app = opened;
  await app.waitFor("text:This image cannot be shown");
  expect(app.texts()).toContain("image.png");
  expect(app.count("role:button[Try again]")).toBe(0);
  expect(app.texts()).toContain("Retries 0");
});

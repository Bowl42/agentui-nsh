// Source Shown play checks mask alignment and automatic fade on the read-only image surface.
import { test, open, expect } from "nsh/test";
test("ImageEditor Shown: supplied highlight aligns with the image and fades away", async () => {
  const options = { platform: "macos" as const, width: 900, height: 650 };
  let app;
  try {
    app = await open("./fixtures/image-shown.tsx", {
      ...options,
      modules: { nsh: { "Image.getSize": () => ({ width: 1600, height: 900 }), "Image.prefetch": () => undefined } },
    });
  } catch (e) {
    if (!String(e).includes("unsupported") && !String(e).includes("ERR_NSH_TEST_UNSUPPORTED")) throw e;
    app = await open("./fixtures/image-shown.tsx", options);
  }
  try {
    await app.press("role:button[Show highlight]");
    await app.waitFor("id:image-editor-highlight");
    expect(app.layout("id:image-editor-highlight")!.width).toBe(app.layout("id:image-editor-image")!.width);
    expect(Math.abs(app.viewStyle("id:image-editor-highlight")!.opacity - 0.7) < 0.001).toBe(true);
    await app.waitUntil(() => app.viewStyle("id:image-editor-highlight")!.opacity === 0, { timeout: 4000 });
    expect(app.count("role:button[Mark]")).toBe(0);
  } finally {
    app[Symbol.dispose]();
  }
});

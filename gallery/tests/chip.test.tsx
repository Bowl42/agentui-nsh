// Source Variants sizing assertions using native layout instead of DOM rects.
import { test, open, expect } from "nsh/test";
test("chip variants keep 24pt default and 28pt medium heights", async () => {
  const app = await open("./fixtures/display-stories.tsx", { platform: "macos", width: 640, height: 480 });
  for (const variant of ["muted", "raised", "outline"]) expect(app.layout(`id:chip:${variant}`)!.height).toBe(24);
  expect(app.layout("id:chip:medium")!.height).toBe(28);
});

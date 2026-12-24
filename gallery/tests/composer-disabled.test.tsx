// Source Disabled dims the whole composer once and refuses attachment entry points.
import { open, test, expect } from "nsh/test";
test("Disabled dims once and keeps every attachment entry point unavailable", async () => {
  const app = await open("./fixtures/composer-disabled.tsx", { platform: "macos", width: 640, height: 400 });
  expect(Math.abs(app.viewStyle("id:composer")!.opacity! - 0.6) < 0.001).toBe(true);
  for (const label of ["Attach files", "Send"]) {
    expect(app.viewStyle("label:" + label)?.opacity).toBe(1);
    expect(app.accessibility("label:" + label)?.disabled).toBe(true);
  }
  expect(app.accessibility("id:composer:editor")?.disabled).toBe(true);
  await app.press("Pick externally");
  expect(app.shows("Picked: 0")).toBe(true);
  try {
    await app.paste("id:composer:editor", { files: ["tests/fixtures/paste-pixel.png"] });
  } catch (error) {
    expect(String(error)).toContain("not editable");
  }
  try {
    await app.dropFiles("id:composer:editor", ["file:///example.png"]);
  } catch (error) {
    expect(String(error)).toContain("onFileDrop");
  }
  expect(app.shows("Picked: 0")).toBe(true);
});

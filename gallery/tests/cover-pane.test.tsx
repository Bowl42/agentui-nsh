// Source InAPane compares the entire modal rectangle with its container, including resize.
import { open, test, expect } from "nsh/test";
test("InAPane covers only the measured pane and follows resizing", async () => {
  const app = await open("./fixtures/cover-pane.tsx", { platform: "macos", width: 1024, height: 768 });
  await app.press("Add people");
  await app.waitFor("Teammate 1");
  expect(app.layout("id:cover:content")).toEqual(app.layout("id:pane"));
  expect(app.layout("id:cover:content")!.x).toBe(256);
  await app.setViewport(900, 700);
  await app.waitUntil(() => app.layout("id:cover:content")!.width === 644);
  expect(app.layout("id:cover:content")).toEqual(app.layout("id:pane"));
  await app.press("label:Back");
  await app.waitUntil(() => !app.shows("Teammate 1"));
});

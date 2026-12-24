// Ports the source disclosure play sequences using native state and layout queries.
import { test, open, expect } from "nsh/test";
test("collapsible keyboard toggles expanded state and content", async () => {
  const app = await open("./fixtures/collapsible.tsx", { platform: "macos", width: 640, height: 1200 });
  expect(app.accessibility("id:basic")?.expanded).toBe(false);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:basic")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  await app.wait(400);
  expect(app.accessibility("id:basic")?.expanded).toBe(true);
  expect(app.shows("text:web_search")).toBe(true);
  await app.keyboard.press("space");
  await app.wait(400);
  expect(app.accessibility("id:basic")?.expanded).toBe(false);
});
test("collapsible nested tree and settings remain operable", async () => {
  const app = await open("./fixtures/collapsible.tsx", { platform: "macos", width: 640, height: 1200 });
  await app.press("role:button[agents]");
  await app.wait(400);
  expect(app.accessibility("role:button[tools]")?.expanded).toBe(false);
  await app.press("role:button[tools]");
  await app.wait(400);
  expect(app.shows("text:search.ts")).toBe(true);
  await app.press("role:button[Set each corner]");
  await app.wait(400);
  await app.type("label:Bottom start", "8");
  expect(app.value("label:Bottom start")).toBe("08");
});
test("collapsible grows after opening initially open and controlled", async () => {
  const app = await open("./fixtures/collapsible.tsx", { platform: "macos", width: 640, height: 1200 });
  await app.press("id:growing");
  await app.wait(400);
  for (const name of ["growing", "initial", "controlled"]) {
    await app.press(`id:${name}:grow`);
    await app.wait(400);
    expect(app.shows(`text:${name} session 8`)).toBe(true);
    expect(app.layout(`text:${name} session 8`)!.clipped).toBe(false);
    await app.press(`id:${name}`);
    await app.wait(400);
    expect(app.accessibility(`id:${name}`)?.expanded).toBe(false);
  }
});

test("reduced motion collapsible grows without clipping and closes", async () => {
  const app = await open("./fixtures/collapsible.tsx", {
    platform: "macos",
    width: 640,
    height: 1200,
    reducedMotion: true,
  });
  await app.press("id:growing");
  await app.wait(400);
  await app.press("id:growing:grow");
  await app.wait(400);
  expect(app.shows("text:growing session 8")).toBe(true);
  expect(app.layout("text:growing session 8")!.clipped).toBe(false);
  await app.press("id:growing");
  await app.wait(400);
  expect(app.accessibility("id:growing")?.expanded).toBe(false);
});

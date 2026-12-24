// Native popup geometry: existing sizes keep their inset; edge alone reaches the window's top.
import { test, open, expect } from "nsh/test";
for (const [size, top] of [
  ["default", 96],
  ["tall", 16],
  ["full", 16],
  ["edge", 0],
] as const)
  test(`Sheet ${size} keeps its expected top boundary`, async () => {
    const app = await open("fixtures/sheet-edge.tsx", {
      platform: "macos",
      width: 800,
      height: 640,
      reducedMotion: true,
    });
    await app.press(`role:button[${size}]`);
    expect(app.layout("role:button[Close]")!.y).toBe(top + 8);
    expect(app.layout("id:sheet-edge-body")!.y).toBe(top);
  });
test("Sheet edge expansion restores the full inset on collapse and close", async () => {
  const app = await open("fixtures/sheet-edge.tsx", {
    platform: "macos",
    width: 800,
    height: 640,
    reducedMotion: true,
  });
  await app.press("role:button[full]");
  await app.press("role:button[Toggle expansion]");
  expect(app.layout("role:button[Close]")!.y).toBe(8);
  await app.press("role:button[Toggle expansion]");
  expect(app.layout("role:button[Close]")!.y).toBe(24);
  await app.press("role:button[Close]");
  await app.press("role:button[default]");
  expect(app.layout("role:button[Close]")!.y).toBe(104);
});

test("Sheet full accepts a caller top clearance without changing edge expansion", async () => {
  const app = await open("fixtures/sheet-edge.tsx", {
    platform: "macos",
    width: 800,
    height: 640,
    reducedMotion: true,
  });
  await app.press("role:button[pane]");
  expect(app.layout("role:button[Close]")!.y).toBe(56);
  await app.press("role:button[Toggle expansion]");
  expect(app.layout("role:button[Close]")!.y).toBe(8);
  await app.press("role:button[Toggle expansion]");
  expect(app.layout("role:button[Close]")!.y).toBe(56);
});

test("Sheet side clearance leaves its top outside the titlebar", async () => {
  const app = await open("fixtures/sheet-edge.tsx", {
    platform: "macos",
    width: 800,
    height: 640,
    reducedMotion: true,
  });
  await app.press("role:button[side]");
  expect(app.layout("id:sheet-edge-body")!.y).toBe(48);
  expect(app.layout("role:button[Close]")!.y).toBe(56);
});

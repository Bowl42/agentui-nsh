import { test, open, expect, type App } from "nsh/test";

const options = { platform: "macos" as const, width: 900, height: 700 };

test("Button delivers consecutive presses and presses after a different button", async () => {
  using app = await open("./fixtures/button-repeat.tsx", options);
  for (let i = 0; i < 20; i++) {
    await app.press("role:button[Increment]");
    expect(app.texts()).toContain(`Counts ${3 * i + 1} ${i}`);
    await app.press("role:button[Increment]");
    expect(app.texts()).toContain(`Counts ${3 * i + 2} ${i}`);
    await app.press("role:button[Other]");
    expect(app.texts()).toContain(`Counts ${3 * i + 2} ${i + 1}`);
    await app.press("role:button[Increment]");
    expect(app.texts()).toContain(`Counts ${3 * i + 3} ${i + 1}`);
  }
});

async function pressInspect(app: App, revision: number) {
  await app.press("role:button[Inspect]");
  const read = () => JSON.parse(app.accessibility("id:geometry")!.name);
  try {
    await app.waitUntil(() => read().revision === revision);
  } catch (error) {
    throw new Error(`Expected report ${revision}, received ${read().revision}. ${error}`);
  }
  expect(app.texts()).toContain(`Inspections ${revision}`);
  return read();
}

test("CodeViewer Inspect delivers each report after wrapping", async () => {
  using app = await open("./fixtures/code-geometry.tsx", options);
  await app.press("role:button[Wide line]");
  await app.press("role:button[Scroll right]");
  expect((await pressInspect(app, 1)).offset.x > 0).toBe(true);
  await app.press("role:button[Wrap lines]");
  for (let i = 0; i < 20; i++) {
    expect((await pressInspect(app, i + 2)).first.length > 1).toBe(true);
  }
});

test("CodeViewer Inspect delivers each report after unfolding", async () => {
  using app = await open("./fixtures/code-geometry.tsx", options);
  await app.press("role:button[Fold first]");
  expect((await pressInspect(app, 1)).row5.length).toBe(0);
  await app.press("role:button[Unfold first]");
  for (let i = 0; i < 20; i++) {
    expect((await pressInspect(app, i + 2)).row5.length).toBe(1);
  }
});

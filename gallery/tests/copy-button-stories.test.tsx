// Pins copy feedback width, custom words, failure reset and immediate copying after value replacement.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
const start = () =>
  open("./fixtures/copy-stories.tsx", { platform: "macos", width: 700, height: 700, clock: { time: 1000 } });
test("ShowLabel reserves feedback width without a tooltip", async () => {
  using app = await start();
  const width = app.layout("id:labelled")!.width;
  await app.press("id:labelled");
  expect(app.accessibility("id:labelled")?.name).toBe("Copied");
  expect(app.layout("id:labelled")!.width).toBe(width);
  expect(app.clipboard()).toBe("Acme labelled value");
  expect(app.count("role:tooltip")).toBe(0);
  await app.clock!.runFor(2100);
  expect(app.accessibility("id:labelled")?.name).toBe("Copy");
  expect(app.layout("id:labelled")!.width).toBe(width);
});
test("ValueChanged copies the replacement immediately and resets its feedback", async () => {
  using app = await start();
  await app.press("id:streamed");
  expect(app.accessibility("id:streamed")?.name).toBe("Copied");
  await app.press("Replace value");
  expect(app.accessibility("id:streamed")?.name).toBe("Copy");
  await app.press("id:streamed");
  expect(app.clipboard()).toBe("Acme second value");
  expect(app.accessibility("id:streamed")?.name).toBe("Copied");
  await app.clock!.runFor(2100);
  expect(app.accessibility("id:streamed")?.name).toBe("Copy");
});
test("custom success and rejected CopyData labels reset without claiming a failed copy", async () => {
  using app = await start();
  await app.press("id:custom");
  expect(app.accessibility("id:custom")?.name).toBe("Answer copied");
  expect(app.clipboard()).toBe("Acme custom value");
  await app.press("id:refused");
  expect(app.accessibility("id:refused")?.name).toBe("Cannot copy answer");
  expect(app.clipboard()).toBe("Acme custom value");
  await app.clock!.runFor(2100);
  expect(app.accessibility("id:custom")?.name).toBe("Copy answer");
  expect(app.accessibility("id:refused")?.name).toBe("Try copying");
});

for (const colorScheme of ["light", "dark"] as const)
  test("Fails presents a destructive failure icon " + colorScheme, async () => {
    using app = await open("./fixtures/copy-stories.tsx", { width: 500, height: 360, colorScheme });
    await app.press("id:refused");
    await app.waitFor("role:button[Cannot copy answer]");
    expect(app.count("role:button[Unexpected success]")).toBe(0);
    if (!(await isHeadless())) await app.screenshot(`out/copy-failure-${colorScheme}.png`);
  });

test("Default keeps hovered copied feedback then resets without intercepting another control", async () => {
  using app = await start();
  await app.hover("id:streamed");
  await app.waitFor("id:streamed:hint");
  expect(app.texts()).toContain("Copy");
  await app.press("id:streamed");
  expect(app.clipboard()).toBe("Acme first value");
  expect(app.accessibility("id:streamed")?.name).toBe("Copied");
  expect(app.count("id:streamed:hint >> text:Copied")).toBe(1);
  await app.clock!.runFor(2100);
  expect(app.accessibility("id:streamed")?.name).toBe("Copy");
  await app.hover("Replace value");
  await app.waitUntil(() => app.count("id:streamed:hint") === 0);
});

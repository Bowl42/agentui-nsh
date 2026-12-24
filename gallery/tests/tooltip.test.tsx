// Native tooltip hover behavior from the source Basic story.
import { test, open, expect } from "nsh/test";
test("tooltip appears on hover and dismisses when pointer leaves", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:tooltip");
  await app.hover("id:hint");
  await app.wait(200);
  expect(app.count("text:Copy the response")).toBe(1);
  await app.hover("text:Hints");
  await app.wait(200);
  expect(app.count("text:Copy the response")).toBe(0);
});

test("tooltip sides show their hint after hover", async () => {
  const app = await open("./fixtures/tooltip-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  for (const side of ["top", "bottom", "left", "right"]) {
    await app.hover(`id:trigger:${side}`);
    await app.wait(200);
    expect(app.count(`text:Tooltip on ${side}`)).toBe(1);
    await app.hover("id:outside");
    await app.wait(200);
    expect(app.count(`text:Tooltip on ${side}`)).toBe(0);
  }
});
test("long tooltip wraps within its maximum width", async () => {
  const app = await open("./fixtures/tooltip-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.hover("id:long");
  await app.wait(200);
  const box = app.layout("id:long-hint")!;
  expect(box.width <= 320).toBe(true);
  expect(box.height > 32).toBe(true);
  expect(app.texts()).toContain(
    "Older messages are summarised once the conversation passes the model limit. Pin a message to keep it verbatim.",
  );
});
test("disabled tooltip trigger refuses input while its wrapper shows the reason", async () => {
  const app = await open("./fixtures/tooltip-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  expect(app.enabled("role:button[Deploy]")).toBe(false);
  await app.hover("id:disabled-wrapper");
  await app.wait(200);
  expect(app.count("text:Deploying is unavailable on this plan")).toBe(1);
});
test("named tooltip icon and link focus without opening native hover hints", async () => {
  const app = await open("./fixtures/tooltip-stories.tsx", { platform: "macos", width: 1000, height: 800 });
  for (const [id, name, hint] of [
    ["info", "Info", "Additional information"],
    ["link", "Learn more", "Read the documentation"],
  ]) {
    await app.keyboard.press("tab");
    await app.wait(200);
    expect(app.accessibility(`id:${id}`)?.name).toBe(name);
    expect(app.viewStyle(`id:${id}`)?.opacity).toBe(0.75);
    expect(app.count(`text:${hint}`)).toBe(0);
  }
});

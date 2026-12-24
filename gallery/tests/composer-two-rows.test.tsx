// Source TwoRows checks the real pinned controls, text growth and idle collapse.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("TwoRows keeps model context and microphone in order then yields to Send", async () => {
  const app = await openPhone("./fixtures/composer-two-rows.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 48);
  expect(app.layout("id:composer:frame")!.height).toBe(48);
  await app.type("id:composer:editor", "");
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 88);
  expect(app.layout("id:composer:frame")!.height).toBe(88);
  // agentui's trigger name keeps the group `showGroup` shows: "Model: Acme · Atlas".
  const selectors = ["label:Add and settings", "label:Model: Acme · Atlas", "label:Context", "label:Voice input"];
  const boxes = selectors.map((selector) => app.layout(selector)!);
  expect(boxes.map((box) => box.x)).toEqual(boxes.map((box) => box.x).sort((a, b) => a - b));
  expect(
    app.layout("id:composer:toolbar")!.y >=
      app.layout("id:composer:editor")!.y + app.layout("id:composer:editor")!.height,
  ).toBe(true);
  // agentui's GroupBefore is one span with its dot, "Acme · ".
  expect(app.shows("text:Acme ·")).toBe(true);
  expect(app.shows("text:38%")).toBe(true);
  expect(app.shows("label:Send")).toBe(false);
  await app.type("id:composer:editor", Array(12).fill("more").join("\n"));
  await app.waitFor("label:Send");
  await app.waitFor("label:Voice input", { state: "gone" });
  expect(app.shows("label:Send")).toBe(true);
  expect(app.shows("label:Voice input")).toBe(false);
  await app.waitUntil(() => app.layout("id:composer:editor")?.height === 208);
  expect(app.layout("id:composer:editor")!.height).toBe(208);
  await app.press("Outside");
  expect(app.layout("id:composer:frame")!.height).toBeGreaterThan(88);
  // Clearing after an outside press must be an editor interaction, not a race with idle collapse.
  await app.type("id:composer:editor", "");
  await app.clear("id:composer:editor");
  await app.waitFor("label:Voice input");
  await app.waitFor("label:Send", { state: "gone" });
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 88);
  expect(app.layout("id:composer:frame")!.height).toBe(88);
  await app.press("Outside");
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 48);
});

test("TwoRowsNarrow keeps the model whole and never clips a visible provider", async () => {
  const app = await openPhone("./fixtures/composer-two-rows.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.type("id:composer:editor", "");
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 88);
  const model = app.layout("id:model-picker:trigger-value")!.width,
    provider = app.layout("id:model-picker:trigger-group")?.width;
  await app.setViewport(360, 740);
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 88);
  expect(app.layout("id:model-picker:trigger-value")!.width).toBe(model);
  if (app.shows("id:model-picker:trigger-group")) {
    expect(app.layout("id:model-picker:trigger-group")!.width).toBe(provider);
    expect(app.shows("38%")).toBe(true);
  }
  expect(app.shows("label:Context")).toBe(true);
});
test("TwoRows320 retains the meter and only truncates the model after its number disappears", async () => {
  const app = await openPhone("./fixtures/composer-two-rows.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.type("id:composer:editor", "");
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 88);
  const model = app.layout("id:model-picker:trigger-value")!.width,
    provider = app.layout("id:model-picker:trigger-group")?.width;
  await app.setViewport(320, 640);
  await app.waitUntil(() => app.layout("id:composer:frame")?.height === 88);
  if (app.shows("38%")) expect(app.layout("id:model-picker:trigger-value")!.width).toBe(model);
  if (app.shows("id:model-picker:trigger-group")) {
    expect(app.layout("id:model-picker:trigger-group")!.width).toBe(provider);
    expect(app.shows("38%")).toBe(true);
  }
  expect(app.shows("label:Context")).toBe(true);
  const meter = app.layout("label:Context")!;
  expect(meter.x + meter.width <= 304).toBe(true);
});

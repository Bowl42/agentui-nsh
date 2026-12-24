// Native purpose pages retain the popup while choosing models and changing per-purpose settings.
import { open, test, expect } from "nsh/test";
// agentui's purposes are rows of buttons (`data-row`), named by their words and model, "Speech
// Not set"; a purpose's models are ComposerSelectItems, chosen by `aria-selected`. The TSX library
// had options and `checked`.
const start = () => open("./fixtures/model-picker-purposes.tsx", { width: 900, height: 800, platform: "macos" });
test("Purposes navigates into image models and Escape returns one page at a time", async () => {
  const app = await start();
  await app.press("label:Model: Model 0");
  const main = app.layout("role:dialog[Model]")!;
  await app.press("Images, video and speech");
  await app.waitFor("role:button[Images Image One]");
  const list = app.layout("role:dialog[Model]")!;
  expect(list.width).toBe(main.width);
  expect(app.layout("role:button[Images Image One]")!.x - list.x).toBe(8);
  expect(list.height).toBeLessThan(main.height);
  await app.keyboard.press("down");
  await app.keyboard.press("up");
  await app.keyboard.press("enter");
  await app.waitFor("role:option[Image One]");
  expect(app.shows("label:Aspect")).toBe(true);
  await app.keyboard.press("escape");
  await app.waitFor("role:button[Images Image One]");
  await app.keyboard.press("escape");
  await app.waitFor("Images, video and speech");
  expect(app.shows("id:model-picker:purposes")).toBe(false);
});
test("PurposeChoose keeps the page open after model and setting changes", async () => {
  const app = await start();
  await app.press("label:Model: Model 0");
  await app.waitFor("Images, video and speech");
  await app.press("Images, video and speech");
  await app.waitFor("role:button[Images Image One]");
  await app.press("role:button[Images Image One]");
  await app.waitFor("role:option[Image Two]");
  await app.waitUntil(() => app.accessibility("role:option[Image One]")?.selected === true);
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitUntil(
    () => app.shows("text:images: image-two") && app.accessibility("role:option[Image Two]")?.selected === true,
  );
  expect(app.accessibility("role:option[Image Two]")?.selected).toBe(true);
  await app.press("label:Aspect");
  await app.waitFor("role:option[16:9]");
  await app.press("role:option[16:9]");
  await app.waitUntil(() => !app.shows("role:option[16:9]") && app.shows("text:16:9"));
  expect(app.shows("id:model-picker:purposes")).toBe(true);
  await app.press("label:Size");
  await app.waitFor("text:Default");
  await app.keyboard.press("escape");
  expect(app.shows("id:model-picker:purposes")).toBe(true);
});
test("empty purpose retains the caller next step", async () => {
  const app = await start();
  await app.press("label:Model: Model 0");
  await app.press("Images, video and speech");
  await app.press("role:button[Speech Not set]");
  await app.waitFor("No models for this yet.");
  expect(app.shows("Add a provider with speech")).toBe(true);
});

test("Edges keeps model names while details yield and empty purposes retain the next step", async () => {
  const app = await start();
  await app.press("label:Model: Model 0");
  expect(app.layout("role:button[Manage models]")!.height).toBe(
    app.layout(
      "role:option[Model 0 · A detailed model description that explains why this model does not support tools in this configuration]",
    )!.height,
  );
  expect(app.shows("id:model-picker:pane-foot")).toBe(false);
  const name = app.layout("id:model-name:model-0")!,
    detail = app.layout("id:model-detail:model-0")!,
    row = app.layout(
      "role:option[Model 0 · A detailed model description that explains why this model does not support tools in this configuration]",
    )!;
  expect(name.width).toBeGreaterThan(40);
  expect(detail.width).toBeLessThan(500);
  expect(detail.x + detail.width <= row.x + row.width).toBe(true);
  await app.press("Images, video and speech");
  await app.press("role:button[Speech Not set]");
  await app.waitFor("No models for this yet.");
  expect(app.shows("Add a provider with speech")).toBe(true);
});

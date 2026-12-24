// Source GroupInTriggerWide and GroupInTrigger retain the model and drop the whole group.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/model-trigger-group.tsx", { platform: "macos", width: 640, height: 400 });
test("GroupInTriggerWide puts the muted group before the model on one line", async () => {
  const app = await start();
  await app.waitFor("id:model-picker:trigger-group");
  const group = app.layout("id:model-picker:trigger-group")!,
    value = app.layout("id:model-picker:trigger-value")!;
  expect(Math.abs(group.y - value.y) <= 1).toBe(true);
  expect(group.x + group.width <= value.x).toBe(true);
});
test("GroupInTrigger drops the whole group on narrowing and restores it on widening", async () => {
  const app = await start();
  const wideValueWidth = app.layout("id:model-picker:trigger-value")!.width;
  await app.press("Resize");
  await app.waitUntil(() => !app.shows("id:model-picker:trigger-group"));
  // agentui drops the group from sight only: the trigger's name keeps it (`triggerText`),
  // and the model's name stays untruncated (agentui/src/stories/model-picker.stories.tsx:2092,
  // af666c4: `name.scrollWidth === name.clientWidth`).
  expect(app.accessibility("id:picker")?.label).toBe("Model: Acme language models · Large 5.5");
  expect(Math.abs(app.layout("id:model-picker:trigger-value")!.width - wideValueWidth) <= 1).toBe(true);
  await app.press("Resize");
  await app.waitFor("id:model-picker:trigger-group");
});

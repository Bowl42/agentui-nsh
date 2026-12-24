// Line-list geometry and mixed icon labels complement the source keyboard plays.
import { test, open, expect } from "nsh/test";
test("line tabs select the next panel by keyboard without a filled pill", async () => {
  const app = await open("fixtures/tabs-variants.tsx", { platform: "macos", reducedMotion: true });
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  expect(app.accessibility("id:line-Runs")?.selected).toBe(true);
  expect(app.texts()).toContain("Line Runs panel");
  expect(app.texts()).not.toContain("Line Chat panel");
  expect(app.viewStyle("id:line-Runs")?.backgroundColor).toBe(app.viewStyle("id:line-Chat")?.backgroundColor);
});
test("line tabs on a rule fill 384 points while labels remain at the leading inset", async () => {
  const app = await open("fixtures/tabs-variants.tsx", { platform: "macos", reducedMotion: true });
  const list = app.layout("role:tablist[Rule tabs]")!,
    first = app.layout("id:rule-Chat")!,
    last = app.layout("id:rule-Tools")!;
  expect(list.width).toBe(384);
  expect(first.x - list.x).toBe(4);
  expect(last.x + last.width).toBeLessThan(list.x + list.width - 100);
  await app.press("id:rule-Tools");
  expect(app.accessibility("id:rule-Tools")?.selected).toBe(true);
  expect(app.texts()).toContain("Rule Tools panel");
});
test("tabs with icons retain text names and reserve space before their labels", async () => {
  const app = await open("fixtures/tabs-variants.tsx", { platform: "macos" });
  for (const [id, label] of [
    ["preview", "Preview"],
    ["code", "Code"],
  ]) {
    expect(app.accessibility(`id:${id}`)?.name).toBe(label);
    const tab = app.layout(`id:${id}`)!,
      text = app.layout(`text:${label}`)!;
    // The Rust tab reads a leading icon child as agentui's `data-icon="inline-start"` (its
    // `has-data-[icon=inline-start]:pl-1`): nsh shows a component no child's attributes, so its
    // label starts 4 points sooner than agentui's for an icon without the attribute. agentui's
    // tabs share the list's width (`flex-1`) and center their content: the shorter label sits
    // further in.
    expect(text.x - tab.x).toBeGreaterThanOrEqual(29);
    expect(tab.height).toBe(24);
  }
  await app.press("id:code");
  expect(app.accessibility("id:code")?.selected).toBe(true);
  expect(app.texts()).toContain("Code panel");
});

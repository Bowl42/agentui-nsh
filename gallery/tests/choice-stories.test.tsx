// Source Checkbox WithDescription/Group and RadioGroup description/fieldset/grid/disabled scenarios.
import { test, open, expect } from "nsh/test";
test("checkbox Field names its control and grouped choices remain independent", async () => {
  const app = await open("./fixtures/choice-stories.tsx", { platform: "macos" });
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:checkbox[Enable notifications]")?.description ?? null).toBe(null);
  expect(app.count("role:group[Tools this agent may use]")).toBe(1);
  await app.press("role:checkbox[Shell]");
  await app.press("role:checkbox[File system]");
  expect(app.accessibility("role:checkbox[Shell]")?.checked).toBe("true");
  expect(app.accessibility("role:checkbox[Web browser]")?.checked).toBe("false");
  expect(app.accessibility("role:checkbox[File system]")?.checked).toBe("true");
  await app.press("role:checkbox[Shell]");
  expect(app.accessibility("role:checkbox[File system]")?.checked).toBe("true");
});
test("radio description is its hit target and the legend names its group", async () => {
  const app = await open("./fixtures/choice-stories.tsx", { platform: "macos" });
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:radio[Capable]")?.description ?? null).toBe(null);
  await app.press("text:Long runs");
  expect(app.accessibility("role:radio[Capable]")?.checked).toBe("true");
  expect(app.accessibility("role:radio[Balanced]")?.checked).toBe("false");
  expect(app.count("role:group[Reasoning effort]")).toBe(1);
  await app.press("role:radio[high]");
  expect(app.accessibility("role:radio[high]")?.checked).toBe("true");
  expect(app.accessibility("role:radio[medium]")?.checked).toBe("false");
});
test("radio grid arrows follow row order and group disabling is reactive", async () => {
  const app = await open("./fixtures/choice-stories.tsx", { platform: "macos" });
  const small = app.layout("id:context:small")!,
    medium = app.layout("id:context:medium")!,
    large = app.layout("id:context:large")!;
  expect(small.y).toBe(medium.y);
  expect(large.y > small.y).toBe(true);
  for (let i = 0; i < 12 && app.viewStyle("id:context:medium")?.opacity !== 0.75; i++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:context:medium")?.opacity).toBe(0.75);
  await app.keyboard.press("right");
  expect(app.accessibility("id:context:large")?.checked).toBe("true");
  await app.keyboard.press("left");
  expect(app.accessibility("id:context:medium")?.checked).toBe("true");
  expect(app.enabled("role:radio[Option 1]")).toBe(false);
  await expect(app.press("role:radio[Option 1]")).rejects.toMatchObject({ code: "ERR_NSH_TEST_DISABLED" });
  expect(app.accessibility("role:radio[Option 2]")?.checked).toBe("true");
  expect(app.texts()).toContain("Changes: 0");
  await app.press("id:unlock");
  await app.press("role:radio[Option 1]");
  expect(app.texts()).toContain("Changes: 1");
  expect(app.enabled("role:radio[Option 3]")).toBe(false);
});

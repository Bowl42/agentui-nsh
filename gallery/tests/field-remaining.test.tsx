// Native equivalents of source input/radio fields and separator surface behavior.
import { test, open, expect } from "nsh/test";
test("input field names describes and focuses its editable control", async () => {
  const app = await open("fixtures/field-remaining.tsx");
  expect(app.accessibility("id:name")?.name).toBe("Project name");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("id:name")?.description ?? null).toBe(null);
  await app.press("text:Project name");
  await app.keyboard.press("a");
  expect(app.value("id:name")).toBe("a");
});
test("radio field names its group and preserves exclusive selection", async () => {
  const app = await open("fixtures/field-remaining.tsx");
  expect(app.accessibility("role:radiogroup[Run mode]")?.name).toBe("Run mode");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("role:radio[basic]")?.description ?? null).toBe(null);
  await app.press("role:radio[pro]");
  expect(app.accessibility("role:radio[pro]")?.checked).toBe("true");
  expect(app.accessibility("role:radio[basic]")?.checked).toBe("false");
});
for (const colorScheme of ["light", "dark"] as const)
  test(`separator words expose their card surface in ${colorScheme}`, async () => {
    // agentui's FieldSeparator: one rule across, its words centred on a patch of the surface it is on
    // (`in-data-[slot=card]:bg-card`), where the TSX library drew a rule on each side.
    const app = await open("fixtures/field-remaining.tsx", { colorScheme });
    const words = app.layout("text:Or continue with")!;
    const rule = app.layout("id:rule")!;
    expect(Math.abs(words.x + words.width / 2 - (rule.x + rule.width / 2))).toBeLessThan(1);
    expect(words.width).toBeLessThan(rule.width);
  });

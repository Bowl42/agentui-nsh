// Verifies proposal decisions remove choices and retain the original plan for review and copying.
import { test, open, expect, type AccessibilityNode } from "nsh/test";
test("plan decision turns into a disclosure without decision buttons", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:plan-card");
  await app.press("id:plan-decision >> role:button[Implement]");
  expect(app.texts().join(" ")).toContain("Implemented");
  expect(app.accessibility("id:plan-decision >> role:button[Implement]")).toBe(null);
  await app.press("id:plan-decision >> role:button[Proposed plan]");
  expect(app.accessibility("id:plan-decision >> role:button[Proposed plan]")?.expanded).toBe(true);
  await app.press("id:plan-decision >> role:button[Copy plan]");
  expect(app.clipboard()).toContain("# Update the example");
  expect(app.clipboard()).toContain("- Check example step 16.");
});
test("plan revise and custom actions remain caller owned", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:plan-card");
  await app.press("role:button[Save plan]");
  expect(app.texts()).toContain("Saved");
  await app.press("id:plan-decision >> role:button[Revise]");
  expect(app.texts().join(" ")).toContain("Revised");
});

const story = (colorScheme: "light" | "dark" = "light") =>
  open("./fixtures/plan-stories.tsx", { platform: "macos", width: 700, height: 1100, colorScheme });
test("Copy acknowledges original plan Markdown", async () => {
  using app = await story();
  await app.press("Copy plan");
  expect(app.count("role:button[Copied]")).toBe(1);
  expect(app.clipboard()).toContain("# Update the acme helpers");
  expect(app.clipboard()).toContain("Paragraph 30 preserves the public interface.");
});
test("Actions follow copy and invoke the caller once", async () => {
  using app = await story();
  const names = (node: AccessibilityNode): string[] => [
    ...(node.role === "button" ? [node.name ?? ""] : []),
    ...node.children.flatMap(names),
  ];
  const buttons = names(app.accessibility("id:plan")!);
  expect(buttons.indexOf("Copy plan")).toBeGreaterThan(-1);
  expect(buttons.indexOf("Save to file")).toBeGreaterThan(buttons.indexOf("Copy plan"));
  await app.press("Save to file");
  expect(app.texts()).toContain("Saved 1");
});
test("Labels replace proposal title choices and fold controls", async () => {
  using app = await story();
  expect(app.texts().join(" ")).toContain("lines · 184 words");
  await app.press("Custom words");
  expect(app.texts().join(" ")).toContain("rows · 184 terms");
  expect(app.count("role:region[Suggested outline]")).toBe(1);
  expect(app.count("role:button[Apply outline]")).toBe(1);
  expect(app.count("role:button[Adjust outline]")).toBe(1);
  expect(app.accessibility("role:button[Read outline]")?.expanded).toBe(false);
});
test("Dark keeps the decision footer distinct from the card", async () => {
  using app = await story("dark");
  const card = app.viewStyle("role:region[Proposed plan]")?.backgroundColor;
  const footer = app.viewStyle("id:plan:footer")?.backgroundColor;
  expect(card).toBeTruthy();
  expect(footer).toBeTruthy();
  expect(footer).not.toBe(card);
});
test("Decided rejected plan starts as one quiet disclosure", async () => {
  using app = await story();
  await app.press("Reject initially");
  expect(app.texts()).toContain("Rejected");
  expect(app.count("role:region[Proposed plan]")).toBe(0);
  expect(app.count("role:button[Implement]")).toBe(0);
  expect(app.accessibility("role:button[Proposed plan]")?.expanded).toBe(false);
});

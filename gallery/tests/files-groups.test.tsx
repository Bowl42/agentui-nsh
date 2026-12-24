// Source Groups: heading descriptions, heading-skipping arrows, and full-width row breaks.
import { test, open, expect } from "nsh/test";
test("FilesViewer Groups: group headings describe rows and restart grid rows across view changes", async () => {
  using app = await open("./fixtures/files-groups.tsx", { platform: "macos", width: 900, height: 700 });
  // agentui's headings are shown, hidden from assistive technology (aria-hidden): their files
  // say them in their description (the TSX library made them headers).
  expect(app.count("text:Today")).toBe(1);
  expect(app.count("text:Earlier")).toBe(1);
  expect(app.count("role:header[Today]")).toBe(0);
  expect(app.accessibility("role:treeitem[plan.csv]")!.description).toBe("Earlier");
  await app.press("role:treeitem[drafts]");
  await app.keyboard.press("down");
  expect(app.accessibility("role:treeitem[plan.csv]")!.selected).toBe(true);
  await app.press("role:button[Grid]");
  const heading = app.layout("text:Earlier")!,
    plan = app.layout("role:option[plan.csv]")!,
    notes = app.layout("role:option[notes.md]")!;
  expect(plan.y >= heading.y + heading.height).toBe(true);
  expect(plan.x).toBe(notes.x);
  await app.press("role:button[Columns]");
  expect(app.count("text:Today")).toBe(1);
  expect(app.count("text:Earlier")).toBe(1);
});

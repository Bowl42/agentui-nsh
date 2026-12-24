// Source FoldedWithoutRail keeps caller-owned New and Search available beside the main card.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
test("FoldedWithoutRail retains New and Search in a level utility column", async () => {
  const app = await open("fixtures/shell-utility-rail.tsx", { platform: "macos", width: 690, height: 880 });
  const rail = app.layout("id:agent-app-rail")!,
    toggle = app.layout("id:agent-app-rail >> role:button[Toggle Sidebar]")!,
    header = app.layout("id:agent-app-header")!;
  expect(rail.width).toBe(48);
  expect(toggle.y + toggle.height / 2).toBe(header.y + header.height / 2);
  await app.press("role:button[New conversation]");
  await app.press("role:button[Search]");
  expect(app.texts()).toContain("New: 1 Search: 1");
  expect(app.layout("role:group[Main]")!.width).toBe(634);
});

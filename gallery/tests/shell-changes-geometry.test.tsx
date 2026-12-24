// Source Changes geometry is caller-owned: code gutters, touch headers/actions and retained file choice.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-panel`, `-main-panel`, `-sidebar`) and
// default panel action labels ("Close", "Expand") where the TSX library had its own.
import { isHeadless } from "./target";
const headless = await isHeadless();
const touchTest = headless ? test : test.skip;
test("Changes uses 36 point numbers and 74 point code insets on 20 point lines", async () => {
  const app = await open("fixtures/shell-changes-screen.tsx", { platform: "macos", width: 1280, height: 900 });
  const line = app.layout("id:changes-line:0")!,
    number = app.layout("id:changes-number:0")!,
    code = app.layout("id:changes-code:0")!;
  expect(number.width).toBe(36);
  expect(code.x - line.x).toBe(74);
  expect(line.height).toBe(20);
  expect(app.count("id:changes-file-header")).toBe(0);
  const pane = app.layout("id:agent-app-panel")!;
  expect(pane.width).toBeLessThanOrEqual(600);
  expect(app.layout("id:agent-app-main-panel")!.width).toBeGreaterThanOrEqual(599);
  await app.press("role:button[Close]");
  expect(app.layout("id:agent-app-sidebar")!.width).toBe(240);
  await app.press("role:button[Changes]");
  expect(app.layout("id:agent-app-panel")!.width).toBe(pane.width);
});
for (const phone of [true, false])
  touchTest(
    `${phone ? "PhoneChanges" : "UnfoldedLandscape"} shows Unified headers and equal touch actions without hunk rows`,
    async () => {
      const app = await open("fixtures/shell-changes-touch.tsx", {
        platform: "ios",
        width: phone ? 390 : 880,
        height: phone ? 844 : 664,
        modules: { nsh: { platform: { os: "ios", idiom: phone ? "phone" : "pad" } } },
      });
      const line = app.layout("id:changes-line:0")!,
        code = app.layout("id:changes-code:0")!;
      expect(code.x - line.x).toBe(phone ? 32 : 36);
      expect(app.count("id:changes-hunk")).toBe(0);
      expect(app.texts()).toContain("Unified");
      const undo = app.layout("role:button[Undo file]")!,
        keep = app.layout("role:button[Keep all]")!,
        bar = app.layout("id:changes-actions")!;
      expect(undo.height).toBe(44);
      expect(keep.height).toBe(44);
      expect(Math.abs(undo.width - keep.width)).toBeLessThanOrEqual(1);
      expect(undo.width + keep.width + 32).toBe(bar.width);
      expect(app.layout("id:changes-tabs")!.height).toBe(36);
      const tabs = app.layout("id:changes-tabs")!,
        controls = app.layout("id:changes-controls")!;
      expect(controls.x - tabs.x - tabs.width).toBeGreaterThanOrEqual(0);
      if (phone) expect(controls.x - tabs.x - tabs.width).toBeLessThanOrEqual(4);
      if (phone)
        expect(
          Math.abs(app.layout("role:tab[Changes]")!.width - app.layout("role:tab[Files]")!.width),
        ).toBeLessThanOrEqual(1);
      if (!phone) {
        const sheet = app.layout("role:dialog[Changes] >> id:changes-pane")!;
        expect(sheet.x + sheet.width).toBe(872);
        expect(sheet.width).toBe(448);
        expect(sheet.y).toBe(8);
        expect(sheet.y + sheet.height).toBe(656);
      }
      expect(app.texts().includes("example/review · 2 files")).toBe(false);
      expect(app.spanStyle("role:tab[Changes] >> text:Changes").fontSize).toBe(phone ? 15 : 13);
      expect(app.spanStyle("role:button[Undo file] >> text:Undo file").fontSize).toBe(phone ? 15 : 14);
      await app.press("role:button[package.json]");
      expect(app.count("role:group[Selected file: package.json]")).toBe(1);
    },
  );
touchTest("Book Changes stays inside the second display and keeps touch review controls", async () => {
  const app = await open("fixtures/shell-changes-touch.tsx", {
    platform: "ios",
    width: 1102,
    height: 694,
    modules: { nsh: { platform: { os: "ios", idiom: "pad" } } },
    reservedRegions: [{ kind: "division", bounds: { origin: { x: 540, y: 0 }, size: { width: 22, height: 694 } } }],
  });
  const pane = app.layout("id:agent-app-panel")!,
    main = app.layout("id:agent-app-main-panel")!;
  expect(pane.x).toBe(570);
  expect(pane.y).toBe(8);
  expect(pane.width).toBe(524);
  expect(pane.height).toBe(678);
  expect(main.x + main.width).toBe(532);
  const close = app.layout("role:button[Close panel]")!,
    more = app.layout("role:button[More]")!,
    toggle = app.layout("role:button[Changes]")!;
  expect(close.x).toBe(1046);
  expect(close.y).toBe(12);
  expect(close.width).toBe(44);
  expect(close.height).toBe(44);
  expect(toggle.x).toBe(440);
  expect(toggle.y).toBe(12);
  expect(toggle.width).toBe(44);
  expect(toggle.height).toBe(44);
  expect(more.x + more.width).toBe(528);
  const first = app.layout("id:agent-app-rail >> role:button[Toggle Sidebar]")!;
  expect(first.y + first.height / 2).toBe(34);
  expect(app.count("role:button[Expand]")).toBe(0);
  expect(app.count("role:dialog")).toBe(0);
  const line = app.layout("id:changes-line:0")!,
    code = app.layout("id:changes-code:0")!;
  expect(code.x - line.x).toBe(36);
  expect(app.count("id:changes-hunk")).toBe(0);
  expect(app.texts()).toContain("Unified");
  const undo = app.layout("role:button[Undo file]")!,
    keep = app.layout("role:button[Keep all]")!;
  expect(undo.height).toBe(44);
  expect(keep.height).toBe(44);
  expect(Math.abs(undo.width - keep.width)).toBeLessThanOrEqual(1);
});

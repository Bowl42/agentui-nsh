// PhoneHeaderAndAreas uses the source centered title/project stack and 44pt native navigation targets.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("PhoneHeaderAndAreas centers the title above its project and closes after area selection", async () => {
  const app = await open("fixtures/phone-header-areas.tsx", { platform: "ios", width: 390, height: 844 });
  const title = app.layout("role:header[Chat]")!,
    project = app.layout("id:agent-app-header >> text:app")!;
  expect(Math.abs(title.x + title.width / 2 - 195)).toBeLessThanOrEqual(1);
  expect(project.y).toBeGreaterThan(title.y);
  expect(app.spanStyle("id:agent-app-header >> text:Chat").fontSize).toBe(15);
  // agentui's header buttons are at least 40pt under a finger (its PhoneHeaderAndAreas); the
  // TSX library made them 44pt.
  const toggle = app.layout("role:button[Toggle Sidebar]")!;
  expect(Math.min(toggle.width, toggle.height)).toBeGreaterThanOrEqual(40);
  await app.press("role:button[Toggle Sidebar]");
  const areas = "role:navigation[Areas]";
  expect(app.accessibility(`${areas} >> role:button[Chat]`)?.selected).toBe(true);
  for (const label of ["Chat", "Files", "Search", "Settings"])
    expect(app.layout(`${areas} >> role:button[${label}]`)!.height).toBeGreaterThanOrEqual(44);
  const box = app.layout(areas)!;
  expect(844 - box.y - box.height).toBeLessThan(16);
  await app.press(`${areas} >> role:button[Files]`);
  expect(app.count("role:dialog")).toBe(0);
  expect(app.count("role:header[Files]")).toBe(1);
});
phoneTest("Folded opens a bottom pane from a narrow phone header and Escape closes it", async () => {
  const app = await open("fixtures/phone-pane.tsx", { platform: "ios", width: 344, height: 882 });
  expect(app.count("role:navigation[Areas]")).toBe(0);
  await app.press("id:agent-app-header >> role:button[Files]");
  expect(app.count("role:dialog[Files]")).toBe(1);
  // agentui's drawer `calc(100dvh - 3rem)` tall, its bar under the 13pt handle strip (the
  // handle `aria-hidden`; the TSX library named its own grabber "Resize sheet").
  expect(app.layout("role:dialog[Files] >> id:agent-app-panel-bar")!.y).toBe(61);
  await app.keyboard.press("escape");
  expect(app.count("role:dialog")).toBe(0);
});

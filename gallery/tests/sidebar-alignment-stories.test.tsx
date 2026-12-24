// Source TrailingLine stories refer to aligned glyphs and text, not an added border.
import { test, open, expect, type App } from "nsh/test";
import { isHeadless } from "./target";
// On the Rust sidebar: its parts found by their names and text (the TSX
// library's per-row test ids are not agentui's).
const phoneTest = (await isHeadless()) ? test : test.skip;
function aligned(app: App, phone = false) {
  const count = app.layout("role:navigation >> text:12")!,
    add = app.layout("role:button[Add project]")!,
    create = app.layout("role:button[New conversation]")!;
  const end = count.x + count.width;
  // Native ui IconButton centers the sm 14pt plus and default 16pt pencil.
  expect(Math.abs(add.x + add.width / 2 + 7 - end)).toBeLessThanOrEqual(1);
  expect(Math.abs(create.x + create.width / 2 + 8 - end)).toBeLessThanOrEqual(1);
  if (!phone) {
    const keys = app.layout("text:⌘K")!;
    expect(Math.abs(keys.x + keys.width - end)).toBeLessThanOrEqual(1);
  }
  const search = app.layout("role:button[Search] >> text:Search")!,
    project = app.layout("role:button[app] >> text:app")!,
    conversation = app.layout("role:button[Review app] >> text:Review app")!;
  expect(search.x).toBe(project.x);
  expect(search.x).toBe(conversation.x);
  expect(app.layout("text:Acme workspace")!.x).toBe(app.layout("role:button[Search]")!.x + 8);
}
test("TrailingLineInset aligns workspace pencil shortcut plus and count with shared text columns", async () => {
  const app = await open("fixtures/sidebar-alignment-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  aligned(app);
});
test("TrailingLineSidebar preserves the same columns below the native titlebar", async () => {
  const app = await open("fixtures/sidebar-alignment-stories.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("role:button[Toggle plain sidebar]");
  aligned(app);
});
phoneTest("TrailingLinePhone aligns the three trailing marks after the navigation sheet opens", async () => {
  const app = await open("fixtures/sidebar-alignment-phone.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("role:button[Toggle Sidebar]");
  expect(app.count("role:dialog[Projects and conversations]")).toBe(1);
  aligned(app, true);
});

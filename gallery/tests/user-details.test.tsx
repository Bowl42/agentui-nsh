// Source grid, quiet footer, command and pasted-message geometry plus author keyboard disclosure.
import { open, expect, test } from "nsh/test";
import { isHeadless } from "./target";
const start = (story: string) =>
  open("./fixtures/user-details.tsx", { platform: "macos", width: 784, height: 700, storage: { story } });
test("OnTheGrid caps a short bubble at nine columns and aligns its end", async () => {
  using app = await start("grid");
  const bubble = app.layout("id:bubble")!,
    column = app.layout("id:message")!;
  expect(column.width).toBe(752);
  expect(bubble.width).toBe(560);
  expect(bubble.x + bubble.width).toBe(column.x + column.width);
});
test("Default reveals the quiet footer on keyboard focus with no short-message fold", async () => {
  using app = await start("default");
  expect(app.accessibility("role:header[You]")?.level).toBe(3);
  expect(app.count("role:button[Show all]")).toBe(0);
  const b = app.layout("id:bubble")!,
    t = app.layout("id:bubble:content")!;
  expect(t.x - b.x).toBe(13);
  expect(t.y - b.y).toBe(9);
  expect(app.viewStyle("id:footer")?.opacity).toBe(0);
  await app.keyboard.press("tab");
  await app.waitUntil(() => app.viewStyle("id:footer")?.opacity === 1);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: edit");
});
test("CommandInText keeps monospace ink on the page surface inside the bubble", async () => {
  using app = await start("command");
  expect(app.count("id:bubble >> text:/review")).toBe(1);
  expect(app.spanStyle("text:/review").fontFamily?.toString()).toContain("mono");
  for (const scheme of ["light", "dark"] as const) {
    await app.setColorScheme(scheme);
    expect(app.viewStyle("id:command")?.backgroundColor).toBe(app.viewStyle("id:page")?.backgroundColor);
  }
});
test("Pasted keeps its compact attachment geometry and keyboard opening action", async () => {
  using app = await start("pasted");
  expect(app.layout("id:pasted")!.height).toBe(44);
  expect(app.layout("id:media")!.width).toBe(32);
  expect(app.spanStyle("text:Pasted text").fontSize).toBe(13);
  expect(app.spanStyle("text:Pasted text").fontWeight).toBe(400);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Action: pasted");
  if (!(await isHeadless()))
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.wait(150);
      await app.screenshot(`out/user-pasted-${scheme}.png`);
    }
});
test("From toggles its first-line disclosure with Enter and Space", async () => {
  using app = await start("from");
  const button = "role:button[Helper: First report]";
  expect(app.accessibility(button)?.expanded).toBe(false);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.accessibility(button)?.expanded === true);
  expect(app.texts()).toContain("First report\nSecond report");
  await app.keyboard.press("space");
  await app.waitUntil(() => app.accessibility(button)?.expanded === false);
});

test("grid-capped user text still fits a narrow reading column", async () => {
  using app = await open("./fixtures/user-details.tsx", {
    platform: "macos",
    width: 390,
    height: 700,
    storage: { story: "grid" },
  });
  const bubble = app.layout("id:bubble")!,
    column = app.layout("id:message")!;
  expect(bubble.width).toBeLessThanOrEqual(column.width);
});

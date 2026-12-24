// Completes source review overflow, keyboard, immutable and phone checks.
import { expect, open, test } from "nsh/test";
import { openPhone } from "./phone";
const start = () => open("./fixtures/request-review-complete.tsx", { platform: "macos", width: 640, height: 800 });
test("Default review contains long paths and overflows vertically with exact row descriptions", async () => {
  using app = await start();
  const list = app.layout("id:list:scroll")!;
  expect(list.height).toBeLessThanOrEqual(320);
  for (let i = 1; i <= 12; i++) {
    const row = app.layout(`id:list:call-${i}`)!;
    expect(row.x + row.width).toBeLessThanOrEqual(list.x + list.width);
    expect(app.accessibility(`id:list:call-${i}`)?.name).toBe(`Read step ${i}`);
    expect(app.accessibility(`id:list:call-${i}`)?.description).toContain("Source: linux-box");
  }
  const last = app.layout("id:list:call-12")!;
  expect(last.y + last.height).toBeGreaterThan(list.y + list.height);
  await app.scroll("id:list:scroll", 500);
  expect(app.layout("id:list:call-12")!.y).toBeLessThan(last.y);
  const footer = app.layout("id:request:footer")!;
  expect(footer.y + footer.height).toBeLessThanOrEqual(800);
});
test("Keys enters from select-all with Tab and emits exact IDs while revealing End", async () => {
  using app = await start();
  await app.press("Empty");
  // Native pointer activation does not focus desktop buttons; Tab enters through select-all.
  for (let i = 0; i < 6; i++) await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("IDs call-2");
  await app.keyboard.press("up");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("IDs call-1,call-2");
  await app.keyboard.press("end");
  await app.waitUntil(() => {
    const row = app.layout("id:list:call-12")!,
      list = app.layout("id:list:scroll")!;
    return row.y + row.height <= list.y + list.height + 1;
  });
  await app.keyboard.press("home");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("IDs call-1,call-2");
  await app.keyboard.press("ctrl+a");
  expect(app.texts()).toContain(
    `IDs ${Array.from({ length: 12 }, (_, i) => `call-${i + 1}`)
      .filter((id) => id !== "call-3")
      .join(",")}`,
  );
  await app.keyboard.press("mod+a");
  expect(app.texts()).toContain("IDs ");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Denied");
});
test("Decided review preserves every checked state and never calls selection handlers", async () => {
  using app = await start();
  await app.press("Decide");
  expect(app.shows("id:list:all")).toBe(false);
  expect(app.shows("id:request:footer")).toBe(false);
  await app.press("id:list:call-2");
  await app.keyboard.press("space");
  await app.keyboard.press("ctrl+a");
  expect(app.texts()).toContain("Calls 0");
  for (let i = 1; i <= 12; i++)
    expect(app.accessibility(`id:list:call-${i}`)?.checked).toBe(i === 1 || i === 3 ? "true" : "false");
});
test("ToRead exposes a named list and keyboard navigation reveals its final row", async () => {
  using app = await start();
  await app.press("Plain");
  expect(app.count("role:list[Tool calls]")).toBe(1);
  expect(app.count("role:checkbox")).toBe(0);
  // Tab from Plain passes Decide and More to the single list focus stop.
  for (let i = 0; i < 5; i++) await app.keyboard.press("tab");
  await app.keyboard.press("end");
  await app.waitUntil(() => {
    const row = app.layout("id:list:call-12")!,
      list = app.layout("id:list:scroll")!;
    return row.y + row.height <= list.y + list.height + 1;
  });
});
test("Phone review bounds 32 touch rows and keeps its footer inside the viewport", async () => {
  using app = await openPhone("./fixtures/request-review-complete.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("More");
  const list = app.layout("id:list:scroll")!,
    card = app.layout("id:request")!,
    footer = app.layout("id:request:footer")!;
  expect(list.height).toBeLessThanOrEqual(320);
  expect(card.width).toBeLessThanOrEqual(358);
  expect(footer.y + footer.height).toBeLessThanOrEqual(844);
  for (let i = 1; i <= 32; i++) {
    const row = app.layout(`id:list:call-${i}`)!;
    expect(row.height).toBeGreaterThanOrEqual(44);
    expect(row.x + row.width).toBeLessThanOrEqual(list.x + list.width);
  }
});

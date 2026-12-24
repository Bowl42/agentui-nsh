// Source Long and LongClear: shelf disclosure announces its state and clearing removes the shelf.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-queue.tsx", { platform: "macos", width: 900, height: 700 });
test("Long expands and collapses the queue with its announced state", async () => {
  const app = await start();
  expect(app.shows("id:queue:one")).toBe(true);
  expect(app.shows("id:queue:two")).toBe(false);
  expect(app.accessibility("role:button[3 more]")?.expanded).toBe(false);
  await app.press("3 more");
  for (const id of ["one", "two", "three", "four"]) expect(app.shows(`id:queue:${id}`)).toBe(true);
  expect(app.accessibility("role:button[Show less]")?.expanded).toBe(true);
  await app.press("Show less");
  expect(app.shows("id:queue:two")).toBe(false);
  await app.press("Manage queue");
  await app.waitFor("label:Filter");
});
test("LongClear removes the shelf and all queued items", async () => {
  const app = await start();
  await app.press("Clear all");
  await app.waitUntil(() => !app.shows("Manage queue"));
  expect(app.shows("id:queue:one")).toBe(false);
  expect(app.shows("3 more")).toBe(false);
  expect(app.texts()).toContain("Order: ");
});

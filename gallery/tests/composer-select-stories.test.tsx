// Source Escape and SearchFrom stories use native Command and controlled callbacks.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-select-stories.tsx", { platform: "macos", width: 640, height: 480 });
test("Escape cancels a highlighted choice without committing", async () => {
  const app = await start();
  await app.press("id:choice");
  await app.waitFor("role:option");
  await app.keyboard.press("arrowdown");
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:option") === 0);
  expect(app.texts()).toContain("Changes: 0");
  expect(app.texts()).toContain("Chosen: ask");
});
test("SearchFrom hides search at the threshold and shows it above", async () => {
  const app = await start();
  await app.press("id:choice");
  await app.waitFor("role:option");
  expect(app.shows("label:Search")).toBe(false);
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:option") === 0);
  await app.press("id:searchable");
  await app.waitFor("label:Find mode");
  expect(app.shows("label:Find mode")).toBe(true);
});

// Ports source Accordion plays to native keyboard and accessibility assertions.
import { test, open, expect } from "nsh/test";
test("accordion Tab Enter and Space switch a single expanded panel", async () => {
  const app = await open("fixtures/accordion.tsx", { platform: "macos" });
  expect(app.accessibility("id:first")?.expanded).toBe(false);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:first")?.expanded).toBe(true);
  await app.wait(400);
  expect(app.shows("text:Overview content")).toBe(true);
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility("id:second")?.expanded).toBe(true);
  expect(app.accessibility("id:first")?.expanded).toBe(false);
});
test("accordion multiple keeps both panels expanded", async () => {
  const app = await open("fixtures/accordion.tsx", { platform: "macos" });
  await app.press("id:multi-one");
  await app.press("id:multi-two");
  expect(app.accessibility("id:multi-one")?.expanded).toBe(true);
  expect(app.accessibility("id:multi-two")?.expanded).toBe(true);
});
test("accordion card starts open and disabled header stays closed", async () => {
  const app = await open("fixtures/accordion.tsx", { platform: "macos" });
  expect(app.accessibility("id:plans")?.expanded).toBe(true);
  expect(app.shows("role:button[View plans]")).toBe(true);
  expect(app.enabled("id:disabled")).toBe(false);
  expect(app.accessibility("id:disabled")?.expanded).toBe(false);
});

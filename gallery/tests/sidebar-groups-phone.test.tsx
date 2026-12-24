// Ports the grouped phone-sheet play; device rendering is still unverified.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// On the Rust sidebar: a place's heading is the button that folds it.
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("Sidebar PhoneGroups switches grouping and closes after selection", async () => {
  const app = await open("fixtures/sidebar-stories.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("role:button[Toggle Sidebar]");
  await app.press("role:tab[Projects]");
  expect(app.count("role:button[linux-box]")).toBe(0);
  await app.press("role:tab[Locations]");
  expect(app.count("role:button[linux-box]")).toBe(1);
  await app.press("role:button[Unassigned example]");
  expect(app.count("role:dialog")).toBe(0);
  expect(app.texts()).toContain("Selected");
});

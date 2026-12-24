// Source page-size keyboard play and native navigation landmark behavior.
// agentui names Previous and Next "Go to previous page" and "Go to next page" (its
// PaginationPrevious and PaginationNext aria-labels), where the TSX library said "Previous" and
// "Next": agentui wins.
import { test, open, expect } from "nsh/test";
test("pagination page-size select changes by keyboard independently of compact navigation", async () => {
  const app = await open("fixtures/pagination-stories.tsx", { platform: "macos" });
  expect(app.texts()).toContain("Rows: 25");
  expect(app.count("role:combobox[Rows per page]")).toBe(1);
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.waitFor("role:listbox");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.count("role:listbox")).toBe(0);
  expect(app.texts()).toContain("Rows: 50");
  expect(app.texts()).toContain("Page: 2");
  expect(app.count("role:navigation[Compact pages] >> role:link")).toBe(2);
  await app.press("role:navigation[Compact pages] >> role:link[Go to next page]");
  expect(app.texts()).toContain("Page: 3");
  expect(app.texts()).toContain("Rows: 50");
});
test("pagination numbered navigation exposes named previous and next actions", async () => {
  const app = await open("fixtures/pagination-stories.tsx", { platform: "macos" });
  expect(app.count("role:navigation[Numbered pages]")).toBe(1);
  await app.press("role:navigation[Numbered pages] >> role:link[Go to previous page]");
  expect(app.texts()).toContain("Numbered page: 1");
  expect(app.enabled("role:navigation[Numbered pages] >> role:link[Go to previous page]")).toBe(false);
  await app.press("role:navigation[Numbered pages] >> role:link[Go to next page]");
  expect(app.texts()).toContain("Numbered page: 2");
});

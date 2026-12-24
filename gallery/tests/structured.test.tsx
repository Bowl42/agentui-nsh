// Checks native display wrappers against agentui interaction and accessibility behavior.
import { test, open, expect } from "nsh/test";

test("accordion changes expansion without opening a second single item", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 900 });
  await app.press("id:page:accordion");
  expect(app.accessibility("id:accordion-overview")?.expanded).toBe(false);
  await app.press("id:accordion-overview");
  expect(app.accessibility("id:accordion-overview")?.expanded).toBe(true);
  await app.press("id:accordion-details");
  expect(app.accessibility("id:accordion-details")?.expanded).toBe(true);
  expect(app.accessibility("id:accordion-overview")?.expanded).toBe(false);
});

test("breadcrumb navigation stays inside the app", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 900 });
  await app.press("id:page:breadcrumb");
  await app.press("role:link[Projects]");
  expect(app.texts()).toContain("Opened: Projects");
  expect(app.openedUrls()).toEqual([]);
});

test("carousel reports index and disables previous at the start", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:carousel");
  expect(app.accessibility("id:carousel-previous")?.disabled).toBe(true);
  await app.press("id:carousel-next");
  expect(app.accessibility("id:carousel-previous")?.disabled).toBe(false);
  expect(app.texts()).toContain("Slide 2 of 5");
  await app.press("id:carousel-previous");
  expect(app.accessibility("id:carousel-previous")?.disabled).toBe(true);
});

test("pagination updates controlled page and keeps boundaries disabled", async () => {
  // agentui's PaginationPrevious/PaginationNext use aria-label "Go to previous page" / "Go to next page"
  // (../agentui/src/components/ui/pagination.tsx af666c4).
  using app = await open("../App.tsx", { width: 1100, height: 900 });
  await app.press("id:page:pagination");
  expect(app.accessibility("id:pagination-main >> role:link[Go to previous page]")?.disabled).toBe(true);
  await app.press("id:pagination-main >> role:link[Go to next page]");
  expect(app.texts()).toContain("Page 2 of 12");
  expect(app.accessibility("id:pagination-main >> role:link[Go to previous page]")?.disabled).toBe(false);
  await app.press("id:pagination-main >> role:link[Go to previous page]");
  expect(app.texts()).toContain("Page 1 of 12");
});

test("calendar commits a selected date", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:calendar");
  await app.press("id:calendar-single >> role:button[2026-06-13]");
  expect(app.texts()).toContain("Selected: 2026-06-13");
});

// Source navigation plays keep no-project destinations and creation callbacks distinct.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids. The sidebar's
// rows are one virtualized list (no section wraps its rows): the no-project section is its
// "Conversations" heading and the rows after it; the skip link is a link outside the navigation.
const shell = () => open("./fixtures/shell-navigation.tsx", { platform: "macos", width: 1000, height: 800 });
test("NoProjectOnlyOnItsPage shows the count destination without preview rows", async () => {
  const app = await shell();
  expect(app.count("role:navigation >> role:header[Conversations]")).toBe(1);
  expect(app.count("role:navigation >> role:link")).toBe(1);
  expect(app.count("role:link[Show all (3)]")).toBe(1);
  expect(app.count("text:Nothing here yet")).toBe(0);
});
test("NoProjectNone omits the unassigned group when its count and rows are empty", async () => {
  const app = await shell();
  await app.press("text:None");
  expect(app.count("role:navigation >> role:header[Conversations]")).toBe(0);
  expect(app.count("role:navigation >> role:link")).toBe(0);
});
test("NewConversationAnywhere separates global and per-project creation", async () => {
  const app = await shell();
  await app.press("text:Creation");
  await app.press("role:button[New conversation]");
  expect(app.texts()).toContain("none");
  await app.hover("role:button[app]");
  await app.press("role:button[New conversation in app]");
  expect(app.texts()).toContain("app");
});
test("NoPath leaves the projectless header without breadcrumb navigation", async () => {
  const app = await shell();
  await app.press("text:No path");
  expect(app.count("id:agent-app-header")).toBe(1);
  expect(app.count("id:agent-app-header >> role:navigation")).toBe(0);
  expect(app.count("id:agent-app-header >> role:link")).toBe(0);
});

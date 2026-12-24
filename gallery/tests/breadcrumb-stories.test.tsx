// Port breadcrumb Tab order, hidden-pages menu and decorative hierarchy assertions.
import { test, open, expect } from "nsh/test";
test("breadcrumb links follow Tab order and current page cannot navigate", async () => {
  const app = await open("fixtures/breadcrumb-stories.tsx", { platform: "macos" });
  expect(app.count("role:navigation[basic breadcrumb]")).toBe(1);
  for (let n = 0; n < 10 && app.viewStyle("id:basic-home")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:basic-home")?.opacity).toBe(0.75);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:basic-agents")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Opened: Agents");
  expect(app.enabled("id:basic-current")).toBe(false);
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:custom-home")?.opacity).toBe(0.75);
  expect(app.openedUrls()).toEqual([]);
});
test("breadcrumb dropdown opens from keyboard and Escape returns focus", async () => {
  const app = await open("fixtures/breadcrumb-stories.tsx", { platform: "macos" });
  for (let n = 0; n < 15 && app.viewStyle("id:hidden-pages")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  expect(app.viewStyle("id:hidden-pages")?.opacity).toBe(0.75);
  await app.keyboard.press("enter");
  expect(app.shows("role:menuitem[Projects]")).toBe(true);
  await app.keyboard.press("escape");
  await app.wait(300);
  expect(app.count("role:menu")).toBe(0);
  expect(app.viewStyle("id:hidden-pages")?.opacity).toBe(0.75);
});
test("custom breadcrumb separators stay decorative between aligned links", async () => {
  const app = await open("fixtures/breadcrumb-stories.tsx", { platform: "macos" });
  expect(JSON.stringify(app.accessibility("id:custom"))).not.toContain('"name":"/"');
  const home = app.layout("id:custom-home")!,
    agents = app.layout("id:custom-agents")!,
    current = app.layout("id:custom-current")!;
  expect(home.y).toBe(agents.y);
  expect(agents.y).toBe(current.y);
  expect(agents.x).toBeGreaterThan(home.x + home.width);
  expect(current.x).toBeGreaterThan(agents.x + agents.width);
});
test("collapsed breadcrumb exposes only its visible hierarchy links", async () => {
  const app = await open("fixtures/breadcrumb-stories.tsx", { platform: "macos" });
  const names: string[] = [];
  const visit = (node: ReturnType<typeof app.accessibility>) => {
    if (!node) return;
    if (node.role === "link") names.push(node.name);
    for (const child of node.children) visit(child);
  };
  visit(app.accessibility("id:collapsed"));
  expect(names).toEqual(["Home", "Agents", "acme"]);
  for (let n = 0; n < 15 && app.viewStyle("id:collapsed-home")?.opacity !== 0.75; n++) await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:collapsed-agents")?.opacity).toBe(0.75);
});

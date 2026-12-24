// Ports area sidebar actions and row geometry; native links keep app-owned routing.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const headless = await isHeadless();
const shell = () => open("fixtures/area-sidebar-stories.tsx", { platform: "macos", width: 1000, height: 800 });
test("Area sidebar Default routes counted rows and invokes New and Search shortcuts", async () => {
  const app = await shell();
  await app.press("role:button[New conversation]");
  await app.press("role:button[Search]");
  await app.keyboard.press("mod+k");
  expect(app.texts()).toContain("Created: 1 · Searches: 2 · Selected: Images");
  expect(app.count("role:link[Images] >> text:128")).toBe(1);
  expect(app.count("role:link[Other] >> text:0")).toBe(0);
  await app.press("role:link[Videos]");
  expect(app.texts()).toContain("Created: 1 · Searches: 2 · Selected: Videos");
});
test("Area sidebar SameAsConversations shares row height and header baselines", async () => {
  const app = await shell();
  const row = app.layout("role:link[Images]")!;
  const search = app.layout("role:button[Search]")!;
  const title = app.layout("text:Acme workspace")!;
  await app.press("role:button[Switch area]");
  const conversation = app.layout("role:link[app]")!;
  const otherSearch = app.layout("role:button[Search]")!;
  const otherTitle = app.layout("text:Acme workspace")!;
  expect(row.height).toBe(conversation.height);
  expect(search.y).toBe(otherSearch.y);
  expect(title.y).toBe(otherTitle.y);
  expect(row.x).toBe(conversation.x);
});
test("Area sidebar SameAsConversations matches text typography and group/search offsets", async () => {
  const app = await shell();
  const measure = (row: string, heading: string) => {
    const text = app.layout(`role:link[${row}] >> text:${row}`)!,
      search = app.layout("role:button[Search] >> text:Search")!,
      label = app.layout(`role:header[${heading}]`)!;
    return {
      height: app.layout(`role:link[${row}]`)!.height,
      labelHeight: label.height,
      ...(headless
        ? {
            size: app.spanStyle(`role:link[${row}] >> text:${row}`).fontSize,
            weight: app.spanStyle(`role:link[${row}] >> text:${row}`).fontWeight,
            labelSize: app.spanStyle(`role:header[${heading}] >> text:${heading}`).fontSize,
          }
        : {}),
      rowText: text.x - search.x,
      labelText: label.x - app.layout("role:button[Search]")!.x,
    };
  };
  const files = measure("Images", "Files");
  await app.press("role:button[Switch area]");
  expect(measure("app", "Projects")).toEqual(files);
});
test("HeaderTitleButton keeps its 32pt target and words aligned with the search icon", async () => {
  const app = await shell();
  const button = app.layout("role:button[Rename Acme workspace]")!,
    words = app.layout("text:Acme workspace")!,
    search = app.layout("role:button[Search]")!;
  expect(button.height).toBe(32);
  if (headless) expect(app.spanStyle("text:Acme workspace").fontWeight).toBe(600);
  expect(words.x).toBe(search.x + 8);
  expect(words.x - button.x).toBe(8);
  await app.press("role:button[Rename Acme workspace]");
  expect(app.texts()).toContain("Created: 0 · Searches: 1 · Selected: Images");
});

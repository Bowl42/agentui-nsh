// v0.1.56 ProjectPageFactsHide checks the source's intermediate width and column alignment.
import { test, open, expect } from "nsh/test";
test("ProjectPageFactsHide removes facts by list width and keeps surviving columns aligned", async () => {
  const app = await open("fixtures/project-facts-hide.tsx", { platform: "macos", width: 1000, height: 800 });
  await app.waitFor("text:desktop");
  const width = app.layout("id:conversation-list")!.width;
  expect(width).toBeGreaterThanOrEqual(672);
  expect(width).toBeLessThan(768);
  expect(app.count("text:fix/example")).toBe(0);
  expect(app.count("text:$12.40")).toBe(1);
  expect(app.count("text:1d")).toBe(1);
  for (const index of [0, 2, 3]) {
    const first = app.layout(`id:conversation-meta:first:${index}`)!;
    const second = app.layout(`id:conversation-meta:second:${index}`)!;
    expect(first.x).toBe(second.x);
    expect(first.width).toBe(second.width);
  }
  await app.press("text:Narrow");
  await app.waitUntil(() => app.count("text:desktop") === 0);
  expect(app.count("text:$12.40")).toBe(1);
  await app.press("text:Wide");
  await app.waitFor("text:fix/example");
  expect(app.count("text:desktop")).toBe(1);
  await app.press("text:Middle");
  await app.press("text:Toggle unassigned");
  await app.waitFor("text:desktop");
  expect(app.count("text:fix/example")).toBe(0);
});

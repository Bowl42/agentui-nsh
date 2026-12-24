// Ports StepsKinds wording/order and retains edit/failed outcomes beside the corresponding native row.
import { expect, open, test } from "nsh/test";
test("StepsKinds keeps each verb, file basename, custom title and outcome in source order", async () => {
  using app = await open("./fixtures/turn-steps-kinds.tsx", { platform: "macos", width: 900, height: 700 });
  const ids = ["read", "list", "build", "web", "edit", "failed", "search", "running"];
  const words = [
    "Read app.test.tsx",
    "Listed files in src/lib",
    "Ran acme build",
    "Searched the web for vendor splitting",
    "Edited config.ts",
    "Ran acme test",
    "Searched for vendor",
    "Running acme test",
  ];
  expect(ids.map((id) => app.accessibility(`id:${id}:title`)?.name)).toEqual(words);
  for (let i = 1; i < ids.length; i++)
    expect(app.layout(`id:${ids[i]}`)!.y).toBeGreaterThan(app.layout(`id:${ids[i - 1]}`)!.y);
  expect(app.accessibility("id:edit")?.name).toContain("+4 −2");
  expect(app.accessibility("id:failed")?.name).toContain("Exit 1");
  expect(app.count("id:running >> role:progressbar")).toBe(1);
});

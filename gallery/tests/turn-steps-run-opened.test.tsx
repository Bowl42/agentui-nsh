// Ports StepsRunOpened's open run, exploration and application-defined action assertions.
import { expect, open, test } from "nsh/test";
test("StepsRunOpened shows the expanded exploration and custom web action in source order", async () => {
  using app = await open("./fixtures/turn-steps-run-opened.tsx", { platform: "macos", width: 900, height: 700 });
  expect(app.accessibility("id:read-a:run")?.name).toBe("Explored 2 files, ran a command, searched the web");
  expect(app.accessibility("id:read-a:run")?.expanded).toBe(true);
  expect(app.accessibility("id:read-a:look")?.expanded).toBe(true);
  const ids = ["read-a", "read-b", "listed", "command", "web"];
  for (let i = 0; i < ids.length; i++) {
    expect(app.shows(`id:${ids[i]}`)).toBe(true);
    if (i) expect(app.layout(`id:${ids[i]}`)!.y).toBeGreaterThan(app.layout(`id:${ids[i - 1]}`)!.y);
  }
  expect(app.texts()).toContain("Read AGENTS.md");
  expect(app.texts()).toContain("Listed files in src");
  expect(app.texts()).toContain("Searched the web for vendor splitting");
  await app.press("id:read-a:look");
  expect(app.shows("id:read-b")).toBe(false);
  expect(app.shows("id:web")).toBe(true);
  await app.press("id:read-a:look");
  expect(app.shows("id:read-b")).toBe(true);
  await app.press("id:read-a:run");
  expect(app.shows("id:web")).toBe(false);
  expect(app.shows("text:Replacing the helper reduces the sample bundle.")).toBe(true);
});

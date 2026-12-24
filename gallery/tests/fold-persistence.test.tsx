// Provider defaults and change callbacks round-trip reader choices through caller-owned storage.
import { test, open, expect } from "nsh/test";
test("FoldProvider restores project and location choices across application restarts", async () => {
  const fixture = "./fixtures/fold-persistence.tsx";
  let saved: Record<string, string>;
  {
    using app = await open(fixture, { platform: "macos", storage: { "example-folds": "{}" } });
    await app.waitFor("text:Ready");
    await app.press("role:button[project:acme: open]");
    await app.press("role:button[location:examples: open]");
    await app.waitUntil(() => app.storage()["example-folds"] === '{"project:acme":false,"location:examples":false}');
    saved = app.storage();
  }
  using restarted = await open(fixture, { platform: "macos", storage: saved });
  await restarted.waitFor("text:Ready");
  expect(restarted.accessibility("role:button[project:acme: closed]")!.expanded).toBe(false);
  expect(restarted.accessibility("role:button[location:examples: closed]")!.expanded).toBe(false);
  await restarted.press("role:button[location:examples: closed]");
  expect(restarted.count("role:button[project:acme: closed]")).toBe(1);
});

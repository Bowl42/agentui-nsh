// Cmd+K keeps opening search after a rich Composer submit.
import { test, open, expect } from "nsh/test";
test("Cmd+K reaches sidebar search before and after a rich Composer submit", async () => {
  using app = await open("./fixtures/agent-app-search-key.tsx", { platform: "macos", width: 1000, height: 700 });
  await app.keyboard.press("mod+k");
  expect(app.accessibility("id:searched")!.name).toBe("1");
  await app.type("id:probe-composer:editor", "Draft");
  await app.keyboard.press("mod+k");
  expect(app.accessibility("id:searched")!.name).toBe("2");
  await app.press("id:probe-composer:submit");
  await app.keyboard.press("mod+k");
  expect(app.accessibility("id:searched")!.name).toBe("3");
});

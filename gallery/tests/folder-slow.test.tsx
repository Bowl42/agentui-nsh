// Source SlowMachine verifies one request per intent, abort-on-navigation, retry and abort-on-close.
import { test, open, expect } from "nsh/test";
test("FolderPicker SlowMachine: newer intent aborts stale loads and opening reuses the prefetched request", async () => {
  using app = await open("./fixtures/folder-slow.tsx", { width: 1000, height: 800, platform: "macos" });
  await app.press("role:treeitem[alpha]");
  expect(app.accessibility("id:requests")!.name).toBe("alpha:active");
  await app.keyboard.press("down");
  // Native Tree may expose its loading child; the next enabled sibling is beta.
  expect(app.accessibility("id:requests")!.name).toBe("alpha:aborted,beta:active");
  await app.keyboard.press("right");
  expect(app.texts()).toContain("Loading…");
  expect(app.accessibility("id:requests")!.name).toBe("alpha:aborted,beta:active");
  await app.press("role:button[Resolve latest]");
  expect(app.count("role:treeitem[child]")).toBe(1);
  await app.press("role:button[Columns]");
  await app.hover("role:option[gamma]");
  // agentui asks for a folder the pointer rests on after its intent delay, 150 ms (its story
  // waits for the request).
  await app.waitUntil(() => app.accessibility("id:requests")!.name.includes("gamma:active"));
  expect(app.accessibility("id:requests")!.name).toContain("gamma:active");
  await app.press("role:option[gamma]");
  expect(app.accessibility("role:listbox[gamma]")!.busy).toBe(true);
  expect(app.accessibility("id:requests")!.name.split("gamma").length).toBe(2);
  await app.press("role:option[alpha]");
  expect(app.accessibility("id:requests")!.name).toContain("gamma:aborted,alpha:active");
  await app.press("role:option[gamma]");
  await app.press("role:button[Resolve latest]");
  expect(app.count("role:option[child]")).toBe(1);
  await app.press("role:option[alpha]");
  await app.press("role:button[Cancel]");
  expect(app.accessibility("id:requests")!.name.endsWith("alpha:aborted")).toBe(true);
});

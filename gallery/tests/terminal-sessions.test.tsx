// Native terminal session state and byte output retain source action semantics.
// agentui (`src/components/terminal-viewer.tsx:208-211`, af666c4): tab accessible name includes a
// comma before the status (`"dev, Running"`, `"test, Exited"`).
import { test, open, expect } from "nsh/test";
test("TerminalViewer Default: running and exited tabs switch output and route each caller action", async () => {
  using app = await open("./fixtures/terminal-sessions.tsx", { platform: "macos", width: 900, height: 700 });
  expect(app.accessibility("role:tab[dev, Running]")!.selected).toBe(true);
  await app.press("role:button[Read output]");
  await app.waitUntil(() => app.accessibility("id:terminal-dump")!.name.includes("Cannot find module"));
  expect(app.texts()).toContain("Running · 12m");
  await app.press("role:button[Stop]");
  await app.press("role:button[Send output to chat]");
  await app.press("role:button[Clear]");
  await app.press("role:tab[test, Exited]");
  await app.press("role:button[Read output]");
  await app.waitUntil(() => app.accessibility("id:terminal-dump")!.name.includes("412 passed"));
  expect(app.enabled("role:button[Stop]")).toBe(false);
  expect(app.texts()).toContain("Exited 0 · 38s");
  await app.press("role:button[New terminal]");
  await app.press("role:tab[dev, Running]");
  expect(app.accessibility("id:terminal-events")!.name).toBe("stop dev,send dev,clear dev,new");
});

// Terminal Live play checks the native scrollback follows appended output while at its end.
import { test, open, expect } from "nsh/test";
test("TerminalViewer Live: appended output follows the last line", async () => {
  using app = await open("./fixtures/terminal-live.tsx", { platform: "macos", width: 900, height: 500 });
  expect(app.texts().some((t) => t.includes("line 80"))).toBe(true);
  await app.press("role:button[Append]");
  expect(app.texts().some((t) => t.includes("line 100"))).toBe(true);
  const last = app.layout("text:line 100")!,
    frame = app.layout("id:terminal-emulator")!;
  expect(last.y >= frame.y && last.y + last.height <= frame.y + frame.height + 1).toBe(true);
  expect(app.count("role:button[Jump to end]")).toBe(0);
});

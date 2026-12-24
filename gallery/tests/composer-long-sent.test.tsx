// Source InASentMessage keeps disclosure and bounded layout inside the user-message bubble.
import { open, test, expect } from "nsh/test";
test("InASentMessage folds pasted base64 inside UserMessageText with bounded layout", async () => {
  const app = await open("./fixtures/composer-long-sent.tsx", { platform: "macos", width: 640, height: 1000 });
  await app.waitFor("role:button[Show 261,632 more characters]");
  expect(app.layout("id:sent-lane")!.width).toBe(384);
  expect(app.layout("id:sent-long")!.height).toBeLessThan(1000);
  for (let i = 0; i < 3; i++) {
    await app.press("Measure layout");
    const elapsed = Number(
      app
        .texts()
        .find((text) => text.startsWith("Layout: "))!
        .slice(8),
    );
    expect(elapsed).toBeGreaterThanOrEqual(0);
    expect(elapsed).toBeLessThan(50);
  }
  await app.press("Copy all");
  expect(app.clipboard()).toBe("YWJjZGVm".repeat(32768));
});

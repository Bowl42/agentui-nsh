// Source WaitIn: delay remains at 300ms with and without reduced motion; early unmount cancels it.
import { test, open, expect } from "nsh/test";
for (const reducedMotion of [false, true])
  test(`skeleton loading waits three hundred milliseconds with reduced motion ${reducedMotion}`, async () => {
    const app = await open("fixtures/skeleton-wait.tsx", { clock: {}, reducedMotion });
    await app.press("role:button[Toggle loading]");
    expect(app.viewStyle("id:loading")?.opacity).toBe(0);
    await app.clock!.runFor(299);
    expect(app.viewStyle("id:loading")?.opacity).toBe(0);
    await app.clock!.runFor(151);
    expect(app.viewStyle("id:loading")?.opacity).toBe(1);
    expect(app.accessibility("id:loading")?.name).toBe("Loading");
  });
test("quick loading unmount cancels the wait and remount begins a fresh delay", async () => {
  const app = await open("fixtures/skeleton-wait.tsx", { clock: {} });
  await app.press("role:button[Toggle loading]");
  await app.clock!.runFor(100);
  await app.press("role:button[Toggle loading]");
  await app.clock!.runFor(300);
  expect(app.count("id:loading")).toBe(0);
  await app.press("role:button[Toggle loading]");
  expect(app.viewStyle("id:loading")?.opacity).toBe(0);
});

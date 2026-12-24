// Source Sides and cancellation behavior, using native anchored placement.
import { test, open, expect } from "nsh/test";
test("popover opens on each requested side and Escape dismisses", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:popover");
  for (const side of ["top", "bottom", "left", "right"]) {
    await app.press(`id:open:${side}`);
    await app.wait(200);
    expect(app.count("text:Finished using three tools.")).toBe(1);
    await app.keyboard.press("escape");
    await app.wait(200);
    expect(app.count("text:Finished using three tools.")).toBe(0);
  }
});

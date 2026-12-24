// Verifies table-owned labels, caller-rendered matches and native copy failure feedback.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
test("SearchAndLabels preserves caller cells and labels through the full-screen dialog", async () => {
  using app = await open("./fixtures/table-labels.tsx", { platform: "macos", width: 900, height: 700 });
  expect(app.texts().includes("fixed")).toBe(true);
  expect(app.spanStyle("text:fixed").backgroundColor).toBeTruthy();
  expect(app.texts().includes("1 records / 3 fields")).toBe(true);
  expect(app.count("role:button[Copy records]")).toBe(1);
  await app.press("role:button[Export records]");
  expect(app.count("role:menuitem[Comma separated]")).toBe(1);
  expect(app.count("role:menuitem[Pipe table]")).toBe(1);
  await app.keyboard.press("escape");
  await app.press("role:button[Expand records]");
  await app.waitFor("role:dialog[Expand records]");
  expect(app.count("role:button[Dismiss records]")).toBe(1);
  await app.keyboard.press("escape");
  await app.waitUntil(() => app.count("role:dialog[Expand records]") === 0);
});
test("CopyFails shows the table-specific failure label when the clipboard refuses", async () => {
  if (!(await isHeadless())) {
    console.log("SKIP: native hosts cannot inject clipboard refusal through modules.");
    return;
  }
  using app = await open("./fixtures/table-labels.tsx", {
    platform: "macos",
    width: 900,
    height: 700,
    modules: {
      nsh: {
        "Clipboard.writeText": () => {
          throw new Error("Denied");
        },
      },
    },
  });
  await app.press("role:button[Copy records]");
  await app.waitFor("role:button[Records refused]");
  expect(app.count("role:button[Records copied]")).toBe(0);
});

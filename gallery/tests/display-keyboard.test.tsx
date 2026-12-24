// Source alert, empty, card and progress plays through real native tab order.
import { test, open, expect } from "nsh/test";
test("display actions and fields preserve sequential keyboard interaction", async () => {
  const app = await open("fixtures/display-keyboard.tsx", { platform: "macos" });
  for (const result of ["Undone", "Created", "Imported"]) {
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    expect(app.texts()).toContain(result);
  }
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:search")?.opacity).toBe(0.75);
  await app.type("id:search", "settings");
  expect(app.value("id:search")).toBe("settings");
  await app.keyboard.press("tab");
  expect(app.viewStyle("id:email")?.opacity).toBe(0.75);
  expect(app.accessibility("label:Email")?.name).toBe("Email");
  await app.type("id:email", "sam@example.com");
  expect(app.value("id:email")).toBe("sam@example.com");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("40%");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("60%");
  expect(app.count("role:progressbar[Context used]")).toBe(1);
});
test("table exposes headers rows and its accessible name", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:table");
  expect(app.count("role:table[Example projects]")).toBe(1);
  expect(app.count("role:columnheader")).toBe(3);
  expect(app.count("role:row")).toBe(5);
  expect(app.texts()).toContain("Total");
});

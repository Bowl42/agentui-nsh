// Pinned tab context commands omit close and preserve caller state until explicitly unpinned.
import { test, open, expect } from "nsh/test";
test("Browser PinnedTabs: pinned tabs omit close commands and ordinary tabs close from their context menu", async () => {
  using app = await open("./fixtures/browser-pinned.tsx", { platform: "macos", width: 900, height: 700 });
  expect(app.count("role:button[Close Code]")).toBe(0);
  expect(app.count("role:button[Close Changes]")).toBe(0);
  await app.rightClick("role:tab[Changes]");
  expect(app.count("role:menuitem[Move left]")).toBe(1);
  expect(app.count("role:menuitem[Close Changes]")).toBe(0);
  await app.keyboard.press("escape");
  expect(app.count("role:tab")).toBe(3);
  await app.rightClick("role:tab[Terminal]");
  await app.press("role:menuitem[Close Terminal]");
  expect(app.count("role:tab")).toBe(2);
});

test("Browser tab menu reorders a pinned page without closing it", async () => {
  using app = await open("./fixtures/browser-pinned.tsx", { platform: "macos", width: 900, height: 700 });
  await app.rightClick("role:tab[Changes]");
  await app.press("role:menuitem[Move left]");
  expect(app.accessibility("id:tab-order")!.name).toBe("Changes,Code,Terminal");
});

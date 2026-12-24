// Area rows take an icon by name or an element in its 16pt place (a brand
// mark), as agentui's ReactNode icon; Api and Apple are in the icon set.
import { test, open, expect } from "nsh/test";
test("area sidebar rows show named icons and a caller's brand mark", async () => {
  using app = await open("./fixtures/area-sidebar-icons.tsx", { platform: "macos", width: 900, height: 500 });
  expect(app.count("role:button[Compatible endpoint]")).toBe(1);
  expect(app.count("role:button[This Mac]")).toBe(1);
  const mark = app.layout("id:brand-mark")!;
  expect(mark.width).toBe(16);
  expect(mark.height).toBe(16);
  const row = app.layout("role:button[Acme]")!;
  expect(mark.x).toBeGreaterThan(row.x);
  expect(mark.x + mark.width).toBeLessThan(app.layout("text:Acme")!.x + 1);
});

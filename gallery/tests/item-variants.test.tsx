// Source passive-row plays and shared number/header layout contracts.
import { test, open, expect } from "nsh/test";
for (const [index, kind] of ["default", "outline", "muted", "sm", "xs"].entries())
  test(`item ${kind} action receives Tab and Enter without focusing the passive row`, async () => {
    const app = await open("fixtures/item-variants.tsx", { platform: "macos" });
    for (let n = 0; n <= index; n++) await app.keyboard.press("tab");
    expect(app.viewStyle(`id:action-${kind}`)?.opacity).toBe(0.75);
    await app.keyboard.press("enter");
    expect(app.texts()).toContain(`Action: ${kind}`);
    expect(app.accessibility(`id:item-${kind}`)?.role).toBe("group");
    if (kind === "muted")
      expect(app.viewStyle("id:item-muted")?.backgroundColor).toBe(app.viewStyle("id:muted-probe")?.backgroundColor);
    if (kind === "sm" || kind === "xs")
      expect(app.layout(`id:item-${kind}`)!.height).toBeLessThan(app.layout("id:item-default")!.height);
  });
test("item numbered rows align all twelve marks and title starts", async () => {
  const app = await open("fixtures/item-geometry.tsx", { platform: "macos" });
  expect(app.count("role:list[Search sources]")).toBe(1);
  const title = app.layout("id:title-0")!,
    number = app.layout("id:number-0")!;
  for (let i = 0; i < 12; i++) {
    expect(app.layout(`id:number-${i}`)!.width).toBe(20);
    expect(app.layout(`id:number-${i}`)!.x).toBe(number.x);
    expect(app.layout(`id:title-${i}`)!.x).toBe(title.x);
  }
});
test("item compact group has thirty-two point rows without inter-row gaps", async () => {
  const app = await open("fixtures/item-geometry.tsx", { platform: "macos" });
  for (let i = 0; i < 12; i++) {
    const row = app.layout(`id:row-${i}`)!;
    expect(row.height).toBe(32);
    if (i) expect(row.y - app.layout(`id:row-${i - 1}`)!.y).toBe(32);
  }
});
test("item separator spans its group without becoming an accessibility element", async () => {
  const app = await open("fixtures/item-geometry.tsx", { platform: "macos" });
  const rule = app.layout("id:separator")!,
    group = app.layout("id:separated")!;
  expect(rule.width).toBe(group.width);
  expect(rule.height).toBe(1);
  expect(app.accessibility("id:separator")?.role).toBeUndefined();
  expect(app.accessibility("id:separator")?.name).toBe("");
});
test("item header and footer span the content width above and below the body", async () => {
  const app = await open("fixtures/item-geometry.tsx", { platform: "macos" });
  const header = app.layout("id:header")!,
    body = app.layout("id:body")!,
    footer = app.layout("id:footer")!;
  expect(header.width).toBe(footer.width);
  expect(header.x).toBe(footer.x);
  expect(body.y).toBeGreaterThanOrEqual(header.y + header.height);
  expect(footer.y).toBeGreaterThanOrEqual(body.y + body.height);
});

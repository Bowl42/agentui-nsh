// Measures the card against its actual containing pane and reveals its last row.
import { expect, open, test } from "nsh/test";
test("Tall clips details to its conversation pane and scrolls to the final row", async () => {
  using app = await open("./fixtures/details-tall.tsx", { width: 1000, height: 280 });
  const area = app.layout("id:area")!,
    card = app.layout("role:region[Details]")!;
  expect(card.y + card.height).toBeLessThan(area.y + area.height + 1);
  expect(app.layout("id:row-40")!.clipped).toBe(true);
  await app.scroll("role:region[Details]", 2000);
  expect(app.shows("id:row-40")).toBe(true);
  const last = app.layout("id:row-40")!;
  expect(last.y + last.height).toBeLessThan(card.y + card.height + 1);
});

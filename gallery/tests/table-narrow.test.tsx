// Short hyphenated values stay on one line while the table scrolls beyond a narrow lane.
import { expect, open, test } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const)
  test("Narrow keeps short cells unwrapped inside a horizontally overflowing lane " + colorScheme, async () => {
    using app = await open("./fixtures/table-narrow.tsx", { width: 800, height: 500, colorScheme });
    const lane = app.layout("id:lane")!,
      row = app.layout("id:narrow-table:row-0")!,
      value = app.layout("text:eu-west")!;
    expect(lane.width).toBe(288);
    expect(row.width).toBeGreaterThan(lane.width);
    expect(value.height).toBe(20);
    expect(app.layout("id:narrow-table")!.width).toBeLessThan(289);
  });

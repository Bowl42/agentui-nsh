// Native layout bounds filenames without reserving the same width for every chip.
import { open, test, expect } from "nsh/test";
test("attachment chips hug short names cap long names and place overflow directly after", async () => {
  const app = await open("./fixtures/composer-chip-widths.tsx", { platform: "macos", width: 480, height: 400 });
  await app.waitFor("label:Show 5 more");
  const short = app.layout("id:attachment:short")!,
    long = app.layout("id:attachment:long")!,
    more = app.layout("label:Show 5 more")!;
  expect(short.width).toBeLessThan(110);
  expect(long.width).toBe(256);
  // agentui's chip: its remove button lies over its end on a hover, so a
  // capped name takes the rest of 256 points (less ps-1, pe-2, the 14-point
  // icon and gap-1); the TSX library's kept a row for the button.
  expect(app.layout("id:attachment:long:name")!.width).toBe(226);
  expect(long.x - short.x - short.width).toBe(8);
  expect(more.x - long.x - long.width).toBe(8);
  expect(more.y).toBe(short.y);
});

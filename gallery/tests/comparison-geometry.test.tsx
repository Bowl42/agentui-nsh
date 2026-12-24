// Source DifferentShapes and Narrow assert the union of decoded, contained images.
import { test, open, expect, type App } from "nsh/test";
async function comparison(width: number) {
  const options = { width, height: 600, platform: "macos" as const };
  try {
    return await open("./fixtures/image-comparison.tsx", {
      ...options,
      modules: {
        nsh: {
          "Image.getSize": (src: string) => ({
            width: decodeURIComponent(src).includes('width="600"') ? 600 : 1600,
            height: 900,
          }),
        },
      },
    });
  } catch (error) {
    if (!String(error).includes("unsupported") && !String(error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    return open("./fixtures/image-comparison.tsx", options);
  }
}
const union = (app: App, ratios: number[]) => {
  const room = app.layout("id:comparison-room")!,
    stage = app.layout("id:comparison-stage")!,
    divider = app.layout("id:comparison-divider")!;
  const width = Math.max(...ratios.map((r) => Math.min(room.width, room.height * r)));
  const height = Math.max(...ratios.map((r) => Math.min(room.height, room.width / r)));
  expect(Math.abs(stage.width - width) < 1).toBe(true);
  expect(Math.abs(stage.height - height) < 1).toBe(true);
  expect(Math.abs(stage.x - room.x - (room.width - width) / 2) < 1).toBe(true);
  expect(Math.abs(stage.y - room.y - (room.height - height) / 2) < 1).toBe(true);
  expect(Math.abs(divider.height - height) < 1).toBe(true);
  expect(Math.abs(divider.width - width) < 1).toBe(true);
  for (const label of ["before", "after"]) {
    const box = app.layout(`id:comparison-${label}-label`)!;
    expect(
      box.x >= stage.x &&
        box.x + box.width <= stage.x + stage.width + 0.5 &&
        box.y >= stage.y &&
        box.y + box.height <= stage.y + stage.height + 0.5,
    ).toBe(true);
  }
};
test("ImageComparison DifferentShapes: divider and labels follow the decoded image union", async () => {
  using app = await comparison(900);
  await app.press("role:button[Different shapes]");
  await app.wait(500);
  union(app, [1600 / 900, 600 / 900]);
});
test("ImageComparison Narrow: line height shrinks with contained images in a narrow frame", async () => {
  using app = await comparison(352);
  await app.wait(500);
  union(app, [1600 / 900, 1600 / 900]);
});

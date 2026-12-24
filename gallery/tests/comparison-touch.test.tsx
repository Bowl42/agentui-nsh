// Source Touch uses phone touch events: vertical cancellation leaves the divider, horizontal drag and taps move it.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed size and synthetic `app.touch` (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("ImageComparison Touch: vertical cancellation preserves position while horizontal gestures and taps seek", async () => {
  using app = await open("./fixtures/image-comparison.tsx", { platform: "ios", width: 390, height: 700 });
  const target = "id:comparison-touch",
    box = app.layout(target)!;
  const ratio = () => app.layout("id:comparison-clip")!.width / app.layout("id:comparison-stage")!.width;
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target, position: { x: box.width * 0.75, y: box.height * 0.7 } },
        { type: "move", position: { x: box.width * 0.75, y: box.height * 0.6 } },
        { type: "move", position: { x: box.width * 0.76, y: box.height * 0.4 } },
        { type: "cancel" },
      ],
    },
  ]);
  expect(Math.abs(ratio() - 0.5) < 0.01).toBe(true);
  await app.touch([
    {
      id: 2,
      actions: [
        { type: "down", target, position: { x: box.width * 0.5, y: box.height * 0.5 } },
        { type: "move", position: { x: box.width * 0.4, y: box.height * 0.5 } },
        { type: "move", position: { x: box.width * 0.25, y: box.height * 0.5 } },
        { type: "up" },
      ],
    },
  ]);
  expect(Math.abs(ratio() - 0.25) < 0.01).toBe(true);
  await app.touch([
    {
      id: 3,
      actions: [{ type: "down", target, position: { x: box.width * 0.75, y: box.height * 0.5 } }, { type: "up" }],
    },
  ]);
  expect(Math.abs(ratio() - 0.75) < 0.01).toBe(true);
});

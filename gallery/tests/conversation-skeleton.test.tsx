// A quick load never flashes its skeleton; its loading label remains available.
import { expect, open, test } from "nsh/test";
test("conversation skeleton waits before appearing", async () => {
  const app = await open("../App.tsx", { clock: { time: 1000 } });
  await app.press("id:page:conversation-skeleton");
  expect(app.viewStyle("id:conversation:loading")?.opacity).toBe(0);
  await app.clock!.runFor(350);
  expect(app.viewStyle("id:conversation:loading")?.opacity).toBe(1);
  expect(app.accessibility("id:conversation:loading")?.name).toBe("Loading conversation");
  for (let i = 0; i < 3; i++) expect(app.layout(`id:conversation:loading:lines:line:${i}`)!.height).toBe(28);
  expect(app.count("id:conversation:loading:lines:line:3")).toBe(0);
});

test("Lines keeps four small placeholders on twenty-point text lines", async () => {
  using app = await open("../App.tsx", { width: 1000, height: 1000 });
  await app.press("id:page:conversation-skeleton");
  for (let i = 0; i < 4; i++) expect(app.layout(`id:conversation:small:line:${i}`)!.height).toBe(20);
  expect(app.count("id:conversation:small:line:4")).toBe(0);
});

// agentui while a turn runs with follow-ups: Stop is a filled round button
// before the queue submit, and the queue header manages behind an icon.
import { test, open, expect } from "nsh/test";
test("running composer shows a filled round Stop and an icon queue manager", async () => {
  using app = await open("./fixtures/composer-follow-up-stop.tsx", { platform: "macos", width: 800, height: 300 });
  const stop = app.layout("id:running:stop")!;
  const submit = app.layout("id:running:submit")!;
  expect(stop.width).toBe(32);
  expect(stop.height).toBe(32);
  expect(stop.x + stop.width).toBeLessThan(submit.x);
  // Filled (primary), not the empty submit's secondary.
  expect(app.viewStyle("id:running:stop")?.backgroundColor).not.toBe(app.viewStyle("id:running:submit")?.backgroundColor);
  await app.press("role:button[Stop]");
  expect(app.storage().stopped).toBe("yes");
  // agentui's IconAction is 28 points (`size-7`; the TSX library's was 24).
  const manage = app.layout("role:button[Manage queue]")!;
  expect(manage.width).toBe(28);
  expect(app.count("text:Manage queue")).toBe(0);
  // The shelf tucks 16pt under the composer's top edge, 8pt in from its
  // sides, with 32pt rows.
  const shelf = app.layout("role:region[1 queued]")!;
  const composer = app.layout("id:running")!;
  expect(shelf.y + shelf.height - composer.y).toBe(16);
  expect(shelf.x - composer.x).toBe(8);
  expect(composer.x + composer.width - shelf.x - shelf.width).toBe(8);
  expect(app.layout("id:queue:one")!.height).toBe(32);
});

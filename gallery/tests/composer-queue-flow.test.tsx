// The source shelf geometry keeps a separate grip, index and text column.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-queue-flow.tsx", { platform: "macos", width: 760, height: 640 });
test("queue shelf reserves separate grip index and text columns", async () => {
  const app = await start();
  const shelf = app.layout("role:region[3 queued]")!;
  expect(app.layout("id:queue:header")!.y - shelf.y).toBe(5);
  // agentui's handle is a bare 14-point glyph (`w-3.5`, the TSX library's was 16), so the index
  // and the text sit 2 points nearer the start.
  expect(app.layout("id:queue:handle:one")!.width).toBe(14);
  expect(app.layout("id:queue:index:one")!.x - shelf.x).toBe(35);
  expect(app.layout("id:queue:text-box:one")!.x - shelf.x).toBe(59);
});

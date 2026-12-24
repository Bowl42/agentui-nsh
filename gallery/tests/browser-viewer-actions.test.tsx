// Source ViewerActions: table cell, terminal session and picked file payloads retain page identity.
import { test, open, expect } from "nsh/test";
test("Browser ViewerActions: selected cells files and terminal management reach the caller", async () => {
  using app = await open("./fixtures/browser-viewer-actions.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("role:cell[12]");
  await app.press("role:button[Add to chat]");
  expect(JSON.parse(app.accessibility("id:viewer-action")!.name)).toEqual({
    page: "plans",
    cell: { row: 1, column: 1, value: "12", name: "seats" },
  });
  await app.press("role:tab[pnpm dev]");
  await app.press("role:button[Send output to chat]");
  expect(JSON.parse(app.accessibility("id:viewer-action")!.name)).toMatchObject({
    page: "dev",
    session: { id: "dev", running: true },
  });
  for (const [button, action] of [
    ["Stop", "stop"],
    ["Clear", "clear"],
    ["New terminal", "new"],
  ]) {
    await app.press(`role:button[${button}]`);
    expect(app.accessibility("id:viewer-action")!.name).toBe(action === "new" ? "new:dev" : `${action}:dev:dev`);
  }
  await app.press("role:tab[assets]");
  await app.press("role:option[plans.csv]");
  await app.press("role:button[Add to chat]");
  expect(JSON.parse(app.accessibility("id:viewer-action")!.name)).toEqual({
    page: "assets",
    file: { id: "data/plans.csv", name: "plans.csv" },
  });
});

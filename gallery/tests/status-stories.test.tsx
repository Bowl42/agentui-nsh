// Pins source default status geometry and connection-row accessible names.
import { expect, open, test } from "nsh/test";
test("Default keeps the named connected mark in a 16pt box", async () => {
  using app = await open("./fixtures/status-stories.tsx");
  expect(app.accessibility("id:connected")?.name).toBe("Connected");
  expect(app.layout("id:connected")!.width).toBe(16);
  expect(app.layout("id:connected")!.height).toBe(16);
});
test("InAList includes each connection status in its actionable row name", async () => {
  using app = await open("./fixtures/status-stories.tsx");
  for (const name of ["acme Connected", "example Disconnected", "sam Syncing"])
    expect(app.shows(`role:button[${name}]`)).toBe(true);
  expect(app.accessibility("role:image[Syncing]")?.busy).toBe(true);
});

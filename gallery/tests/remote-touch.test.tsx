// TouchKeyboard subset: touch coordinates and modality survive input forwarding; keyboard suppression lacks a native API.
import { test, open, expect } from "nsh/test";
import { remoteCursor } from "../../src/components/browser-remote";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed size and synthetic `app.touch` (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("BrowserRemote touch forwarding preserves modality and source coordinates", async () => {
  using app = await open("./fixtures/remote-stories.tsx", { platform: "ios", width: 390, height: 700 });
  await app.press("role:button[Canvas]");
  const root = app.layout("id:browser-remote")!;
  await app.touch([
    { id: 1, actions: [{ type: "down", target: "id:browser-remote", position: { x: 100, y: 130 } }, { type: "up" }] },
  ]);
  const events = JSON.parse(app.accessibility("id:input-events")!.name).filter(
    (e: { type: string }) => e.type === "pointer",
  );
  expect(events.map((e: { action: string }) => e.action)).toEqual(["down", "up"]);
  expect(events[0].pointerType).toBe("touch");
  expect(events[1].pointerType).toBe("touch");
  expect(Math.abs(events[0].x - (100 * 800) / root.width) < 1).toBe(true);
  expect(Math.abs(events[0].y - (130 * 800) / root.width) < 1).toBe(true);
});
test("BrowserRemote cursor mapping accepts native names and rejects CSS image cursors", () => {
  expect(remoteCursor("pointer")).toBe("pointer");
  expect(remoteCursor("text")).toBe("text");
  expect(remoteCursor("url(https://example.com/cursor.png)")).toBe("default");
});

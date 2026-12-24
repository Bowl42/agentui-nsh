// Ports steer placement and shared user-message presentation assertions.
import { test, open, expect } from "nsh/test";
test("SteerOnTheGrid caps the steer at nine columns and aligns it with the turn", async () => {
  using app = await open("fixtures/turn-steering.tsx", { width: 784, height: 700 });
  const turn = app.layout("id:turn")!,
    bubble = app.layout("id:steer:bubble")!;
  expect(turn.width).toBe(752);
  expect(bubble.width).toBe(560);
  expect(bubble.x + bubble.width).toBe(turn.x + turn.width);
  expect(app.count("role:header[You]")).toBe(2);
});
test("SteerAsUserMessage shows eleven lines without a fold", async () => {
  using app = await open("fixtures/turn-steering.tsx", { width: 784, height: 800, storage: { mode: "over" } });
  expect(app.count("role:button[Show all]")).toBe(0);
  expect(app.layout("id:steer:bubble:content")!.height).toBe(11 * 28);
});
test("SteerAsUserMessage shares text metrics and expands six lines to twelve", async () => {
  using app = await open("fixtures/turn-steering.tsx", { width: 784, height: 800, storage: { mode: "long" } });
  const normal = app.layout("id:message:content")!,
    bubble = app.layout("id:message")!;
  const steer = app.layout("id:steer:bubble:content")!,
    outer = app.layout("id:steer:bubble")!;
  expect(steer.x - outer.x).toBe(normal.x - bubble.x);
  expect(steer.y - outer.y).toBe(normal.y - bubble.y);
  expect(app.spanStyle("text:Make the build faster.").fontSize).toBe(16);
  expect(app.spanStyle(`text:${app.texts().find((text) => text.startsWith("Step 1:"))!}`).fontSize).toBe(16);
  expect(steer.height).toBe(168);
  await app.press("role:button[Show all]");
  expect(app.layout("id:steer:bubble:content")!.height).toBe(12 * 28);
});

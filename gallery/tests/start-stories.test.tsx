// Ports each source starting-screen play against native layout and scrolling.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
const shell = () => open("fixtures/start-stories.tsx", { platform: "macos", width: 1000, height: 800 });
test("StartDescription centers the heading above a composer docked 24pt from the foot", async () => {
  const app = await shell();
  const title = app.layout("role:header[What should we work on?]")!;
  const description = app.layout("text:Ask a question, or drop files to start from.")!;
  expect(description.y - title.y - title.height).toBe(8);
  const room = app.layout("id:agent-app-start-room")!,
    block = app.layout("id:agent-app-start-heading")!;
  expect(Math.abs(block.y + block.height / 2 - room.y - room.height / 2)).toBeLessThanOrEqual(1);
  const frame = app.layout("id:start-frame")!,
    message = app.layout("id:start-message")!;
  expect(frame.y + frame.height - message.y - message.height).toBe(24);
});
test("StartWhereTheDockIs preserves composer and notice coordinates after Send", async () => {
  const app = await shell();
  await app.press("role:button[Send]");
  const selectors = ["id:start-message", "text:Full access is on for this conversation"];
  const before = selectors.map((s) => app.layout(s));
  await app.press("role:button[Send] >> nth=1");
  expect(app.count("role:header[What should we work on?]")).toBe(0);
  for (let i = 0; i < selectors.length; i++) expect(app.layout(selectors[i])).toEqual(before[i]);
});
test("StartShortWindow scrolls its heading while keeping the composer in sight", async () => {
  const app = await shell();
  await app.press("role:button[Short]");
  const frame = app.layout("id:agent-app-start")!,
    message = app.layout("id:start-message")!;
  expect(message.y).toBeGreaterThanOrEqual(frame.y);
  expect(message.y + message.height).toBeLessThanOrEqual(frame.y + frame.height - 24);
  const before = app.layout("id:agent-app-start-heading")!.y;
  await app.scroll("id:agent-app-start-room", 80);
  expect(app.layout("id:agent-app-start-heading")!.y).toBeLessThan(before);
  expect(app.layout("id:start-message")).toEqual(message);
});

// Guards the shared launch text column and compact source typography.
import { open, test, expect } from "nsh/test";
test("launch included and plain proposals share a text column", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 800, height: 800 });
  await app.press("id:page:agent-launch");
  const first = app.layout("text:Review the example app")!;
  const second = app.layout("text:Write an example")!;
  // agentui lays each proposal on its own grid: the include checkbox (16pt and `me-2`) comes
  // before the title, so an included proposal's text column starts 24pt after a plain one's.
  expect(first.x).toBe(second.x + 24);
  expect(app.layout("text:acme · linux-box · ~/code/app · ask")!.x).toBe(first.x);
  const message = "text:Review the app and describe a small improvement. Keep the change easy to review.";
  expect(app.layout(message)!.x).toBe(first.x);
  expect(app.spanStyle(message).fontSize).toBe(13);
  expect(app.layout(message)!.height).toBeLessThanOrEqual(40);
  expect(app.spanStyle("text:Review the example app").fontSize).toBe(14);
  expect(app.spanStyle("text:Review the example app").fontWeight).toBe(500);
  expect(app.texts()).not.toContain("Included");
});

test("launch long message clamps to two 20pt lines at narrow width", async () => {
  const app = await open("./fixtures/agent-launch-stories.tsx", { platform: "macos", width: 300, height: 640 });
  const message =
    "text:Review the example app and describe a small improvement. Keep the change easy to review and explain the result.";
  expect(app.spanStyle(message).fontSize).toBe(13);
  expect(app.layout(message)!.height).toBe(40);
  expect(app.spanStyle("text:acme · linux-box · ~/code/app · Ask first").fontSize).toBe(13);
});

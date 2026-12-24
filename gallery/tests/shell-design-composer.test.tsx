// Design review: the shell gallery docks the real composer, not a single-line input stand-in.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
test("AgentApp gallery docks a usable Composer beneath its main content", async () => {
  const app = await open("fixtures/shell-design-composer.tsx", { platform: "macos", width: 1100, height: 800 });
  const composer = app.layout("id:composer:frame")!,
    header = app.layout("id:agent-app-header")!;
  expect(composer.y).toBeGreaterThan(header.y + header.height);
  expect(composer.height).toBeGreaterThan(60);
  expect(app.count("role:button[Go to child]")).toBe(0);
  await app.type("id:composer:editor", "Review the example");
  expect(app.value("id:composer:editor")).toBe("Review the example");
});

// Design review: quiet parent and slash precede the medium current breadcrumb.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
import { isHeadless } from "./target";
const headless = await isHeadless();
test("Shell breadcrumb separates muted parent from medium current page", async () => {
  const app = await open("fixtures/shell-design-chrome.tsx", { platform: "macos", width: 1000, height: 800 });
  const parent = app.layout("text:app")!,
    slash = app.layout("text:/")!,
    current = app.layout("text:Review changes")!;
  expect(parent.x + parent.width).toBeLessThan(slash.x);
  expect(slash.x + slash.width).toBeLessThan(current.x);
  if (headless) {
    const p = app.spanStyle("text:app"),
      c = app.spanStyle("text:Review changes");
    expect(p.fontSize).toBe(13);
    expect(c.fontSize).toBe(13);
    expect(p.fontWeight).toBe(400);
    expect(c.fontWeight).toBe(500);
    expect(p.color).not.toBe(c.color);
  }
  // agentui: the titlebar on the window's frame, the sidebar starting the card on the page's colour.
  expect(app.viewStyle("id:agent-app-titlebar")!.backgroundColor).not.toBe(
    app.viewStyle("role:navigation[Projects and conversations]")!.backgroundColor,
  );
});

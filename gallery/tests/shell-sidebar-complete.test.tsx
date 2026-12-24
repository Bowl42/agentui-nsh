// General Sidebar source contract: availability, empty rows, section alignment and caller navigation.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids; rows named by title
// and status without " · " (agentui's).
test("Sidebar aligns plain conversations and inline warnings while keeping project actions isolated", async () => {
  const app = await open("fixtures/shell-sidebar-complete.tsx", { platform: "macos", width: 1100, height: 1000 });
  expect(app.count("role:navigation[Projects and conversations] >> text:Projects")).toBe(1);
  expect(app.accessibility("role:header[Fix the slow build]")?.level).toBe(1);
  expect(app.count("role:button[api web]")).toBe(1);
  expect(app.count("role:button[api cli]")).toBe(1);
  await app.hover("role:button[api cli]");
  expect(app.count("role:button[New conversation in api cli]")).toBe(1);
  const name = app.layout("id:sidebar-project-name:legacy")!;
  const warning = app.layout("id:sidebar-project-warning:legacy")!;
  expect(warning.x - name.x - name.width).toBeLessThan(10);
  expect(warning.y + warning.height / 2).toBe(name.y + name.height / 2);
  expect(app.count("role:image[Unavailable: The directory is gone]")).toBe(1);
  await app.press("role:button[notes]");
  await app.hover("role:header[Fix the slow build]");
  expect(app.accessibility("role:button[notes Needs you]")?.expanded).toBe(false);
  const status = app.layout("role:button[notes Needs you] >> role:image[Needs you]")!;
  const loose = app.layout("role:link[A quick question Unread] >> role:image[Unread]")!;
  expect(status.x + status.width).toBe(loose.x + loose.width);
  expect(app.count("role:link[Show all (12)]")).toBe(1);
  expect(app.layout("id:sidebar-title:chat-0")!.x).toBe(app.layout("id:sidebar-project-name:app")!.x);
  expect(app.layout("id:sidebar-title:loose")!.x).toBe(app.layout("text:Conversations")!.x + 8);
  expect(app.layout("role:link[Fix the slow build]")!.height).toBe(32);
  expect(app.spanStyle("role:link[Fix the slow build] >> text:Fix the slow build")!.fontSize).toBe(14);
  expect(app.layout("id:sidebar-empty:cli")!.height).toBe(32);
  // A project's rows close under it, as agentui's (its menu has no gap); 16pt between projects.
  const cliRow = app.layout("role:button[api cli]")!;
  expect(app.layout("id:sidebar-empty:cli")!.y).toBe(cliRow.y + cliRow.height);
  expect(app.spanStyle("id:sidebar-empty:cli >> text:No conversations yet")!.fontSize).toBe(14);
  expect(app.layout("role:button[sam@example.com] >> text:sam@example.com")!.x).toBe(
    app.layout("text:Conversations")!.x + 8,
  );
  await app.hover("id:sidebar-row:app");
  // agentui's row actions are always there for a screen reader, shown for the row under the pointer.
  expect(app.viewStyle("role:button[More for app]")?.effectiveOpacity).toBe(1);
  expect(app.viewStyle("role:button[More for Fix the slow build]")?.effectiveOpacity).toBe(0);
  await app.press("role:button[Search]");
  await app.keyboard.press("ctrl+k");
  expect(app.texts()).toContain("Searches: 2");
  await app.press("role:button[api web]");
  expect(app.count("role:button[api web Failed]")).toBe(1);
  const top = app.layout("id:agent-app-sidebar-bar")!,
    header = app.layout("id:agent-app-header")!,
    divider = app.layout("id:agent-app-header-divider")!;
  expect(top.y + top.height / 2).toBe(header.y + header.height / 2);
  expect(divider.y + divider.height / 2).toBe(header.y + header.height / 2);
  await app.press("role:link[A quick question Unread]");
  expect(app.count("role:link[A quick question]")).toBe(1);
  expect(app.count("id:agent-app-header >> text:app")).toBe(0);
});

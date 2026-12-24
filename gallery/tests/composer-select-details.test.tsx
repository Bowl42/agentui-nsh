// Native toolbar geometry, destructive treatment and touch-first search.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-select-details.tsx", { platform: "macos", width: 700, height: 600 });
test("DestructiveMode keeps the destructive label through hover and selection", async () => {
  const app = await start();
  const red = app.spanStyle("text:Danger color").color;
  expect(app.spanStyle("text:Full access").color).toBe(red);
  await app.press("id:permissions");
  const rows = app.accessibility("role:listbox[Permissions]")!;
  expect(rows.children.some((r) => r.name.includes("Full access"))).toBe(true);
  // agentui's options are named by their words.
  await app.hover("role:option[Full access Run without asking]");
  // agentui marks a destructive mode in the list by its icon (`[&[data-tone=destructive]>svg]`);
  // its label keeps the text's colour there.
  expect(app.spanStyle("role:option[Full access Run without asking] >> text:Full access").color).not.toBe(red);
  await app.press("role:option[Ask first Ask before running a command]");
  await app.waitFor("Chosen ask");
  expect(app.spanStyle("text:Ask first").color).not.toBe(red);
});
test("OptionButton matches select height type and foreground and acts once", async () => {
  const app = await start();
  expect(app.layout("id:mode")!.height).toBe(app.layout("id:option")!.height);
  expect(app.spanStyle("text:Agent").fontSize).toBe(app.spanStyle("text:Environment").fontSize);
  expect(app.spanStyle("text:Agent").color).toBe(app.spanStyle("text:Environment").color);
  await app.press("id:option");
  await app.waitFor("Actions 1");
});

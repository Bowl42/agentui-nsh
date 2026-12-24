// Phone settings fold into native sheets; direct action rows replace the parent sheet with a real picker.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
const start = () => openPhone("./fixtures/composer-options.tsx", { width: 390, height: 844 });
test("Phone folds permissions and context into Options while keeping the model", async () => {
  const app = await start();
  if (!app) return;
  expect(app.shows("role:button[Options]")).toBe(true);
  expect(app.shows("Permissions: Ask first")).toBe(false);
  expect(app.shows("Context: 76k of 200k")).toBe(false);
  expect(app.shows("Atlas")).toBe(true);
});
test("PhoneOptions shows named settings and a native swipe handle", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Options");
  await app.waitFor("role:dialog[Options]");
  expect(app.shows("role:button[Permissions: Ask first]")).toBe(true);
  expect(app.shows("role:button[Context: 76k of 200k]")).toBe(true);
  // agentui's swipe handle is drawn, not named (`aria-hidden`): the TSX library's was.
  expect(app.count("label:Resize sheet")).toBe(0);
});
test("PhoneOptionsPermissions replaces the options sheet with the permission list", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Options");
  await app.press("Permissions: Ask first");
  await app.waitFor("role:listbox[Permissions]");
  expect(app.shows("role:dialog[Options]")).toBe(false);
});
test("Sheet orders file actions and settings and keeps the chosen permission", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Compact line");
  await app.press("Add and settings");
  await app.waitFor("role:dialog[Add and settings]");
  const names = [
    "Upload files",
    "Add photos",
    "Take a screenshot",
    "From the workspace",
    "Mention",
    "Insert a snippet",
    "Use a secret",
    "Run a command",
    "Model: Atlas",
    "Permissions: Ask first",
    "Thinking: High",
    "Context: 76k of 200k",
  ];
  let last = -1;
  for (const name of names) {
    const row = app.layout(`role:button[${name}]`)!;
    expect(!!row).toBe(true);
    expect(row.y > last).toBe(true);
    last = row.y;
  }
  await app.press("Permissions: Ask first");
  await app.waitFor("role:listbox[Permissions]");
  expect(app.shows("role:dialog[Add and settings]")).toBe(false);
  await app.press("role:option[Full access]");
  await app.press("Add and settings");
  await app.waitFor("Permissions: Full access");
});
test("SheetPickers opens the model directly and keeps permissions before thinking", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Direct picker rows");
  await app.press("Add and settings");
  await app.waitFor("Permissions: Ask first");
  expect(app.layout("role:button[Permissions: Ask first]")!.y < app.layout("role:button[Thinking: High]")!.y).toBe(
    true,
  );
  expect(app.shows("Context: 76k of 200k")).toBe(false);
  await app.press("Model: Atlas");
  await app.waitFor("role:dialog[Model]");
});
test("Sheet setting rows put the name at the start and the value with a chevron at the end", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Compact line");
  await app.press("Add and settings");
  await app.waitFor("role:dialog[Add and settings]");
  const row = app.layout("role:button[Permissions: Ask first]")!,
    name = app.layout("role:button[Permissions: Ask first] >> text:Permissions")!,
    value = app.layout("role:button[Permissions: Ask first] >> text:Ask first")!,
    upload = app.layout("role:button[Upload files] >> text:Upload files")!;
  // Names line up with the action rows' words, past the same icon column.
  expect(name.x).toBe(upload.x);
  // The value sits after the name, near the row's end, before a 16pt chevron and the row's 12pt inset.
  expect(value.x).toBeGreaterThan(name.x + name.width);
  expect(row.x + row.width - (value.x + value.width)).toBeLessThan(40);
  // agentui's sheet: its title above 52pt rows.
  const title = app.layout("role:dialog[Add and settings] >> role:header[Add and settings]")!;
  expect(title.y).toBeLessThan(app.layout("role:button[Upload files]")!.y);
  expect(row.height).toBe(52);
});

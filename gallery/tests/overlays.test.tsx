// Interaction checks for overlay cancellation, selection and reopening.
import { test, open, expect } from "nsh/test";

test("dialog cancellation leaves the result unchanged; confirmation commits", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:dialog");
  await app.press("id:open");
  await app.wait(400);
  expect(app.count("role:dialog[Edit details]")).toBe(1);
  await app.press("id:cancel");
  expect(app.count("text:No changes")).toBe(1);
  await app.press("id:open");
  await app.wait(400);
  await app.press("id:confirm");
  expect(app.count("text:Confirmed")).toBe(1);
});

test("dropdown chooses an action and closes", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:dropdown-menu");
  await app.press("id:menu-trigger");
  expect(app.enabled("text:Unavailable")).toBe(false);
  await app.press("id:menu-copy");
  expect(app.count("text:Copied")).toBe(1);
  expect(app.count("id:menu-copy")).toBe(0);
});

test("popover Escape dismisses", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:popover");
  await app.press("id:open:bottom");
  expect(app.count("text:Finished using three tools.")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("text:Finished using three tools.")).toBe(0);
});

test("alert cancel does not confirm; destructive confirmation commits", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:alert-dialog");
  await app.press("id:open");
  await app.wait(400);
  expect(app.count("role:alertdialog[Remove item?]")).toBe(1);
  await app.press("id:cancel");
  expect(app.count("text:No changes")).toBe(1);
  await app.press("id:open");
  await app.wait(400);
  await app.press("id:confirm");
  expect(app.count("text:Confirmed")).toBe(1);
});

for (const name of ["sheet", "drawer", "phone-sheet"]) {
  test(`${name} closes and reopens`, async () => {
    const app = await open("../App.tsx");
    await app.press(`id:page:${name}`);
    await app.press("id:open:bottom");
    expect(app.count("role:dialog[Details]")).toBe(1);
    await app.press("id:close");
    await app.wait(500);
    expect(app.count("id:close")).toBe(0);
    await app.press("id:open:bottom");
    await app.keyboard.press("escape");
    await app.wait(500);
    expect(app.count("id:close")).toBe(0);
  });
}

test("command selection reports its stable id", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800 });
  await app.press("id:page:command");
  await app.press("text:Rename");
  expect(app.count("text:rename")).toBe(1);
});

test("dialog close label, sizes and tall content keep the footer reachable", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:dialog");
  for (const size of ["wide", "full"]) {
    await app.press(`id:open:${size}`);
    await app.wait(400);
    await app.press("id:confirm");
    await app.wait(400);
    expect(app.count("role:dialog[Edit details]")).toBe(0);
  }
  await app.press("id:open");
  await app.wait(400);
  await app.press("role:button[Close details]");
  await app.wait(400);
  expect(app.count("role:dialog[Edit details]")).toBe(0);
});

test("popover initial focus activates the selected item", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:popover");
  await app.press("id:open:focus");
  await app.wait(200);
  await app.keyboard.press("enter");
  expect(app.count("text:Selected item activated")).toBe(1);
});

test("sheet exposes its shared close button", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:sheet");
  await app.press("id:open:bottom");
  await app.wait(500);
  await app.press("role:button[Close]");
  await app.wait(500);
  expect(app.count("role:dialog[Details]")).toBe(0);
});

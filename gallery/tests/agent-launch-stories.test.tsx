// Source launch proposals: native editing, fixed metadata and selected submission.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/agent-launch-stories.tsx", { platform: "macos", width: 640, height: 640 });
test("One edits title and permissions before starting", async () => {
  const app = await start();
  expect(app.count("role:checkbox")).toBe(0);
  const title = app.layout("text:Review the example app")!;
  const message = app.layout(
    "text:Review the example app and describe a small improvement. Keep the change easy to review and explain the result.",
  )!;
  expect(title.x).toBe(message.x);
  expect(message.height <= 40).toBe(true);
  expect(app.accessibility("label:Edit")?.description).toBe("Review the example app");
  await app.press("label:Edit");
  expect(app.texts().some((t) => t.includes("linux-box"))).toBe(false);
  await app.clear("label:Title");
  await app.type("label:Title", "Review the app");
  await app.press("label:Permissions: Ask first");
  await app.press("role:option[Edit freely]");
  await app.press("Done");
  await app.waitFor("Review the app");
  expect(app.texts()).toContain("acme · linux-box · ~/code/app · Edit freely");
  await app.press("Start");
  await app.waitFor("Started: Review the app · Edit freely");
});
test("Several excludes unchecked proposals from the submitted count", async () => {
  const app = await start();
  await app.press("Several");
  expect(app.count("role:checkbox")).toBe(3);
  expect(app.shows("role:list")).toBe(true);
  await app.press("label:Start Write an example");
  await app.waitFor("Start 2");
  expect(app.accessibility("label:Start Write an example")?.checked === "true").toBe(false);
  await app.press("Start 2");
  await app.waitFor("Started: 2");
});
test("Copied keeps fixed metadata while message and permissions remain editable", async () => {
  const app = await start();
  await app.press("Copied");
  await app.waitFor("Copy of Example app");
  await app.press("label:Edit");
  expect(app.texts()).toContain("acme · linux-box · ~/code/app");
  expect(app.shows("label:First message")).toBe(true);
  expect(app.shows("label:Permissions: Ask first")).toBe(true);
  expect(app.count("role:combobox")).toBe(0);
});

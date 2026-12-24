// Source failed-send and tool-picker contracts; labels remain owned by the caller.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-source-states.tsx", { platform: "macos", width: 800, height: 640 });
test("CouldNotSend describes the retained draft with the failure", async () => {
  const app = await start();
  expect(app.value("id:composer:editor")).toBe("Run the checks");
  expect(app.accessibility("id:composer:editor")?.description).toBe(
    "Could not reach the server. Your message is back in the box.",
  );
});
test("CouldNotSendRetry calls the application without discarding its draft", async () => {
  const app = await start();
  await app.press("Retry");
  expect(app.shows("Retries: 1")).toBe(true);
  expect(app.value("id:composer:editor")).toBe("Run the checks");
});
test("ModelEffort opens the real model picker from the composer", async () => {
  const app = await start();
  await app.press("label:Model: Large · High");
  await app.waitFor("role:listbox");
  expect(app.shows("text:Large")).toBe(true);
});
test("Permissions opens with Ask first selected", async () => {
  const app = await start();
  await app.press("label:Permissions: Ask first");
  await app.waitFor("role:listbox");
  // agentui's options are chosen by aria-selected.
  expect(app.accessibility("role:option[Ask first]")?.selected).toBe(true);
  await app.keyboard.press("enter");
  await app.waitFor("label:Permissions: Ask first");
});
test("PermissionsChoose closes the picker and updates the trigger", async () => {
  const app = await start();
  await app.press("label:Permissions: Ask first");
  await app.press("text:Full access");
  await app.waitFor("label:Permissions: Full access");
  expect(app.shows("role:listbox")).toBe(false);
});
test("NoPlaceholder leaves the empty editor without a visible hint", async () => {
  const app = await open("./fixtures/composer-no-placeholder.tsx", { platform: "macos", width: 640, height: 480 });
  expect(app.value("id:composer:editor")).toBe("");
  // nsh-base's RichEditor draws an empty line as a zero-width space (no hint).
  const shown = app.texts().join("").replace(/\u200b/g, "");
  expect(shown.trim()).toBe("");
});

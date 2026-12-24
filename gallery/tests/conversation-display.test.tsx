// Checks native display wrappers against agentui interaction and accessibility behavior.
import { expect, open, test } from "nsh/test";

test("marker and attachment actions remain operable", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:marker");
  await app.press("id:marker-action");
  expect(await app.texts()).toContain("Opened 1 times");
  await app.press("id:page:attachment");
  await app.press("id:attachment-open");
  expect(await app.texts()).toContain("Opened example");
});

test("trace detail opens and closes", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:trace");
  await app.press("id:trace:command");
  expect(await app.texts()).toContain("v24.0.0");
  await app.press("id:trace:command");
  expect(await app.texts()).not.toContain("v24.0.0");
});

test("questionnaire validates and retains earlier answers", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:questionnaire");
  await app.press("Next");
  // agentui's: its questionnaire's required error says "Choose an answer to continue.".
  expect(await app.texts()).toContain("Choose an answer to continue.");
  await app.press("id:choice-simple");
  await app.wait(200);
  await app.press("Previous");
  await app.press("Next");
  expect(await app.texts()).toContain("Which features matter?");
  await app.press("Skip");
  await app.type("label:Note", "Example note");
  await app.press("Submit");
  expect(await app.texts()).toContain('{"direction":["simple"],"notes":["Example note"]}');
});

test("bubble hover changes its surface without fading content", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.press("id:page:bubble");
  for (const variant of ["secondary", "muted", "tinted"]) {
    const label = `Open ${variant} bubble`;
    const before = app.viewStyle(label)?.backgroundColor;
    await app.hover(label);
    expect(app.viewStyle(label)?.backgroundColor).not.toBe(before);
    expect(app.viewStyle(label)?.effectiveOpacity).toBe(1);
  }
});

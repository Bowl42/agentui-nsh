// Source held-take eligibility follows keyboard visibility, not editor focus alone.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("HoldToTalkTyping leaves editor touches alone and restores typing after a toolbar take", async () => {
  const app = await openPhone("./fixtures/composer-hold.tsx", {
    width: 390,
    height: 844,
    modules: { nsh: { keyboardFrame: { height: 300, duration: 0 } } },
  });
  if (!app) return;
  await app.type("id:composer:editor", "");
  expect(app.shows("id:composer:hold-editor")).toBe(false);
  await app.touch([
    {
      id: 1,
      actions: [{ type: "down", target: "id:composer:editor" }, { type: "pause", duration: 700 }, { type: "up" }],
    },
  ]);
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target: "id:composer:padding" },
        { type: "pause", duration: 700 },
      ],
    },
  ]);
  await app.waitFor("Release to send");
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
  await app.waitFor("Sent: Spoken words; talk=true");
  expect(app.value("id:composer:editor")).toBe("Draft");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("Draftx");
});
test("HoldToTalkFocusedNoKeyboard owns editor release even after keyboard focus", async () => {
  const app = await openPhone("./fixtures/composer-hold.tsx", {
    width: 390,
    height: 844,
    modules: { nsh: { keyboardFrame: { height: 0, duration: 0 } } },
  });
  if (!app) return;
  await app.type("id:composer:editor", "");
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target: "id:composer:hold-editor" },
        { type: "pause", duration: 700 },
      ],
    },
  ]);
  await app.waitFor("Release to send");
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
  await app.waitFor("Sent: Spoken words; talk=true");
  expect(app.shows("Release to send")).toBe(false);
  expect(app.value("id:composer:editor")).toBe("Draft");
  expect(app.shows("Starts: 1; Cancels: 0")).toBe(true);
});

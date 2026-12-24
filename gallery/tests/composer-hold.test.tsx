// Touch driver distinguishes final release from system cancellation on the native responder.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
const start = () => openPhone("./fixtures/composer-hold.tsx", { width: 390, height: 844 });
const target = "id:composer:hold-editor";
test("held release sends only the take and preserves the draft", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 650 },
      ],
    },
  ]);
  await app.waitFor("Release to send");
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
  await app.waitFor("Sent: Spoken words; talk=true");
  expect(app.value("id:composer:editor")).toBe("Draft");
});
test("system cancellation drops a held take without submission", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([
    { id: 1, actions: [{ type: "down", target }, { type: "pause", duration: 650 }, { type: "cancel" }] },
  ]);
  await app.waitFor("Starts: 1; Cancels: 1");
  expect(app.shows("Sent: Spoken words; talk=true")).toBe(false);
});
test("HoldToTalkStarting announces busy before release cancels and ignores late completion", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Slow start");
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 650 },
      ],
    },
  ]);
  await app.waitFor("Starting the microphone");
  expect(app.accessibility("id:composer:microphone")?.busy).toBe(true);
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
  await app.waitFor("Starts: 1; Cancels: 1");
  await app.wait(1300);
  expect(app.shows("Release to send")).toBe(false);
  expect(app.value("id:composer:editor")).toBe("Draft");
});
test("movement before threshold never starts a take", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "move", position: { x: 30, y: -30 } },
        { type: "pause", duration: 650 },
        { type: "up" },
      ],
    },
  ]);
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
});
test("slide to Cancel drops the take and slide to Edit inserts without sending", async () => {
  const app = await start();
  if (!app) return;
  for (const destination of ["cancel", "edit"]) {
    await app.touch([
      {
        id: 1,
        actions: [
          { type: "down", target },
          { type: "pause", duration: 650 },
        ],
      },
    ]);
    await app.waitFor(`id:hold:${destination}`);
    const origin = app.layout(target)!,
      box = app.layout(`id:hold:${destination}`)!;
    await app.touch([
      {
        id: 1,
        actions: [
          { type: "move", position: { x: box.x + box.width / 2 - origin.x, y: box.y + box.height / 2 - origin.y } },
        ],
      },
    ]);
    await app.waitFor(destination === "cancel" ? "Release to cancel" : "Release to edit");
    await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
    if (destination === "cancel") expect(app.value("id:composer:editor")).toBe("Draft");
    else expect(app.value("id:composer:editor")?.includes("Spoken words")).toBe(true);
    expect(app.shows("Sent: Spoken words; talk=true")).toBe(false);
  }
});
test("a second finger cancels and later release cannot submit", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 650 },
      ],
    },
  ]);
  await app.touch([{ id: 2, actions: [{ type: "down", target }] }]);
  await app.waitFor("Starts: 1; Cancels: 1");
  await app.touch([
    { id: 1, actions: [{ type: "up" }] },
    { id: 2, actions: [{ type: "up" }] },
  ]);
  expect(app.shows("Sent: Spoken words; talk=true")).toBe(false);
});
test("backgrounding inserts the take for editing instead of sending", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 650 },
      ],
    },
  ]);
  await app.setLifecycle("background");
  await app.waitUntil(() => !!app.value("id:composer:editor")?.includes("Spoken words"));
  expect(app.shows("Sent: Spoken words; talk=true")).toBe(false);
  await app.touch([{ id: 1, actions: [{ type: "cancel" }] }]);
});
test("HoldToTalkDelay waits for the configured threshold", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Longer delay");
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 600 },
      ],
    },
  ]);
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
  await app.touch([{ id: 1, actions: [{ type: "pause", duration: 350 }] }]);
  await app.waitFor("Release to send");
  await app.touch([{ id: 1, actions: [{ type: "cancel" }] }]);
});
test("HoldToTalkOff leaves long touches to the editor", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Toggle holding");
  await app.touch([
    {
      id: 1,
      actions: [{ type: "down", target: "id:composer:editor" }, { type: "pause", duration: 700 }, { type: "up" }],
    },
  ]);
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
  expect(app.shows("Release to send")).toBe(false);
});
test("short touch does not start recording", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([{ id: 1, actions: [{ type: "down", target }, { type: "pause", duration: 100 }, { type: "up" }] }]);
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
});
test("HoldToTalkLimit counts down over the conversation and sends at the limit", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Short recording limit");
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 650 },
      ],
    },
  ]);
  await app.waitFor("id:hold:arc >> text:2s left");
  await app.waitFor("Sent: Spoken words; talk=true");
  expect(app.shows("id:hold:arc")).toBe(false);
  expect(app.value("id:composer:editor")).toBe("Draft");
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
});
test("HoldToTalkStartingCancel allows cancellation before recorder startup and keeps Edit disabled", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Slow start");
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "pause", duration: 650 },
      ],
    },
  ]);
  await app.waitFor("id:hold:arc >> text:Starting the microphone");
  expect(app.accessibility("id:hold:edit")?.disabled).toBe(true);
  const origin = app.layout(target)!;
  for (const name of ["cancel", "edit", "cancel"]) {
    const box = app.layout(`id:hold:${name}`)!;
    await app.touch([
      {
        id: 1,
        actions: [
          { type: "move", position: { x: box.x + box.width / 2 - origin.x, y: box.y + box.height / 2 - origin.y } },
        ],
      },
    ]);
    expect(app.accessibility("id:hold:cancel")?.selected).toBe(name === "cancel");
    expect(app.accessibility("id:hold:edit")?.selected).toBe(false);
  }
  await app.waitFor("Release to cancel");
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
  await app.waitFor("Starts: 1; Cancels: 1");
  expect(app.shows("id:hold:arc")).toBe(false);
  expect(app.shows("Sent: Spoken words; talk=true")).toBe(false);
});
test("HoldToTalkNotAPress ignores taps scrolling and presses on a toolbar control", async () => {
  const app = await start();
  if (!app) return;
  await app.touch([{ id: 1, actions: [{ type: "down", target }, { type: "pause", duration: 100 }, { type: "up" }] }]);
  await app.touch([
    {
      id: 1,
      actions: [
        { type: "down", target },
        { type: "move", position: { x: 10, y: -30 } },
        { type: "pause", duration: 650 },
        { type: "up" },
      ],
    },
  ]);
  await app.touch([
    {
      id: 1,
      actions: [{ type: "down", target: "label:Add and settings" }, { type: "pause", duration: 650 }, { type: "up" }],
    },
  ]);
  expect(app.shows("Starts: 0; Cancels: 0")).toBe(true);
  expect(app.shows("id:hold:arc")).toBe(false);
});
test("HoldToTalkWhileFinishing starts the queued hold after the previous take completes", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Slow finish");
  const down = () =>
    app.touch([
      {
        id: 1,
        actions: [
          { type: "down", target },
          { type: "pause", duration: 650 },
        ],
      },
    ]);
  const up = () => app.touch([{ id: 1, actions: [{ type: "up" }] }]);
  await down();
  await app.waitFor("Release to send");
  await up();
  await app.waitFor("id:hold:overlay", { state: "gone" });
  await down();
  await app.waitFor("Starting the microphone");
  await app.waitFor("Sent count: 1");
  await app.waitFor("Starts: 2; Cancels: 0");
  await app.waitUntil(() => app.accessibility("id:hold:edit")?.disabled !== true);
  await up();
  await app.waitFor("Sent count: 2");
  expect(app.value("id:composer:editor")).toBe("Draft");
});
test("releasing a queued hold early does not cancel the finishing take", async () => {
  const app = await start();
  if (!app) return;
  await app.press("Slow finish");
  for (let i = 0; i < 2; i++)
    await app.touch([{ id: 1, actions: [{ type: "down", target }, { type: "pause", duration: 650 }, { type: "up" }] }]);
  await app.waitFor("Sent count: 1");
  expect(app.shows("Starts: 1; Cancels: 0")).toBe(true);
});

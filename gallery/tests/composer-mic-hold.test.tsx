// The responder distinguishes release from cancellation; no microphone is captured.
import { test, open, expect } from "nsh/test";
const start = () => open("./fixtures/composer-mic-hold.tsx", { platform: "macos", width: 700, height: 500 });
async function down(app: Awaited<ReturnType<typeof start>>, duration = 400) {
  try {
    await app.touch([
      {
        id: 1,
        actions: [
          { type: "down", target: "id:composer:microphone" },
          { type: "pause", duration },
        ],
      },
    ]);
    return true;
  } catch (error) {
    if (String(error).includes("unsupported here")) {
      console.log("Held pointer inspection unavailable on this target");
      return false;
    }
    throw error;
  }
}
async function up(app: Awaited<ReturnType<typeof start>>) {
  await app.touch([{ id: 1, actions: [{ type: "up" }] }]);
}
test("Held sends a completed take and returns typing to an empty editor", async () => {
  const app = await start();
  await app.press("Send held takes");
  if (!(await down(app))) return;
  expect(app.shows("Done")).toBe(false);
  await up(app);
  await app.waitFor("Sent 1");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
});
test("HeldSlidBack cancels on release and restores typing", async () => {
  const app = await start();
  if (!(await down(app))) return;
  await app.touch([{ id: 1, actions: [{ type: "move", position: { x: -120, y: 0 } }] }]);
  await app.waitFor("Release to cancel");
  await up(app);
  await app.waitFor("Cancelled 1");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
});
test("HeldBriefly leaves tapped recording active with Done focused", async () => {
  const app = await start();
  if (!(await down(app, 0))) return;
  await up(app);
  await app.waitFor("Done");
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === "Spoken words");
});
test("StartingLetGo lets slow startup complete as tapped recording", async () => {
  const app = await start();
  await app.press("Slow startup");
  if (!(await down(app, 100))) return;
  await up(app);
  await app.waitFor("Done");
  await app.waitUntil(() => !app.accessibility("role:button[Done]")?.disabled);
  await app.wait(32);
  await app.keyboard.press("enter");
  await app.waitUntil(() => app.value("id:composer:editor") === "Spoken words");
});
test("FocusAfterHeldEscape cancels once and ignores the later release", async () => {
  const app = await start();
  if (!(await down(app))) return;
  await app.keyboard.press("escape");
  await app.waitFor("Cancelled 1");
  await up(app);
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("x");
  expect(app.shows("Sent 0")).toBe(true);
});
test("FocusBesideATool finishes into the editor without opening its adjacent tooltip", async () => {
  const app = await start();
  if (!(await down(app))) return;
  await up(app);
  await app.waitUntil(() => app.value("id:composer:editor") === "Spoken words");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("Spoken wordsx");
  await app.wait(800);
  expect(app.shows("role:tooltip")).toBe(false);
});

test("HeldInADraft previews and inserts at the saved middle caret", async () => {
  const app = await start();
  await app.type("id:composer:editor", "hello world");
  for (let i = 0; i < 5; i++) await app.keyboard.press("left");
  if (!(await down(app))) return;
  expect(app.texts().join(" ").includes("hello Spoken words world")).toBe(true);
  await up(app);
  await app.waitUntil(() => app.value("id:composer:editor") === "hello Spoken words world");
  await app.keyboard.press("x");
  expect(app.value("id:composer:editor")).toBe("hello Spoken wordsx world");
});

// Source RunningQueue keeps separate Stop/Send actions and a concise shelf region name.
import { open, test, expect } from "nsh/test";
test("RunningQueue shows timing after its count without changing the region name", async () => {
  const app = await open("./fixtures/composer-running-queue.tsx", { platform: "macos", width: 720, height: 480 });
  expect(app.shows("label:Stop")).toBe(true);
  expect(app.shows("label:Send")).toBe(true);
  expect(app.shows("role:region[2 queued]")).toBe(true);
  expect(app.shows("2 queued · sent when this turn ends")).toBe(true);
});

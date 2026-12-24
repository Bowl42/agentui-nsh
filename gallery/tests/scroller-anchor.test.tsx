// Verifies that a newly sent message reaches the top while its reply consumes reserved space.
import { expect, open, test } from "nsh/test";
import { place } from "./scroller/probe";
test("new sent anchors reserve space and remain stable as replies grow", async () => {
  const app = await open("./scroller/AnchorApp.tsx", { width: 800, height: 700 });
  await app.press("Send");
  await app.wait(200);
  expect(Math.abs(place(app, "sent-1")!.top)).toBeLessThan(2);
  await app.press("Grow");
  await app.wait(200);
  expect(Math.abs(place(app, "sent-1")!.top)).toBeLessThan(2);
  await app.press("Rebuild");
  expect(Math.abs(place(app, "sent-1")!.top)).toBeLessThan(2);
  await app.scroll("id:viewport", -100);
  const reading = place(app, "sent-1")!.top;
  expect(reading).toBeGreaterThan(20);
  await app.press("Rebuild");
  expect(Math.abs(place(app, "sent-1")!.top - reading)).toBeLessThan(2);
  await app.press("Send");
  await app.wait(200);
  expect(Math.abs(place(app, "sent-2")!.top)).toBeLessThan(2);
  await app.press("End");
  await app.wait(200);
  expect(Math.abs(place(app, "reply-2")!.bottom)).toBeLessThan(2);
});

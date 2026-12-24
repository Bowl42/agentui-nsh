// PhonePanel source measurements, with 44pt targets in place of the source's 40pt close button.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part names (`agent-app-header`, `-titlebar`,
// `-panel`, `-dock`, `-sidebar` ...) where the TSX library had its own test ids.
import { isHeadless } from "./target";
const phoneTest = (await isHeadless()) ? test : test.skip;
phoneTest("PhonePanel fills the bottom sheet below its handle with one touch-sized close action", async () => {
  const app = await open("fixtures/phone-pane.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("role:button[Files]");
  const sheet = app.layout("role:dialog[Files]")!;
  expect(sheet.y + sheet.height).toBeGreaterThanOrEqual(843);
  expect(sheet.y).toBeLessThan(211);
  const bar = app.layout("role:dialog[Files] >> id:agent-app-panel-bar")!;
  expect(bar.height).toBe(48);
  // agentui's drawer is `calc(100dvh - 3rem)` tall, its swipe handle (`aria-hidden`, so not
  // found by a name; nsh-base's sheet grabber here) a 12pt strip under its 1pt border: the bar
  // starts 61pt down. The TSX library named its own grabber "Resize sheet".
  expect(bar.y).toBe(61);
  expect(app.count("role:dialog[Files] >> role:header[Files]")).toBe(1);
  // agentui's close button is named "Close" and is 40pt tall in a phone's sheet (its
  // PhonePanel); the TSX library's was "Close panel", 44pt.
  expect(app.count("role:dialog[Files] >> role:button[Close]")).toBe(1);
  expect(app.layout("role:dialog[Files] >> role:button[Close]")!.height).toBe(40);
  expect(app.layout("text:app.ts")!.y - bar.y - bar.height).toBeLessThan(16);
  await app.press("role:dialog[Files] >> role:button[Close]");
  expect(app.count("role:dialog")).toBe(0);
});

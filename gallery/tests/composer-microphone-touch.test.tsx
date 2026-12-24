// Native Menu adapts the device chooser to a sheet on touch-first screens.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("InputsOnAPhone places a tall chevron after the mic and chooses from a titled sheet", async () => {
  const app = await open("./fixtures/composer-microphone.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("List microphones");
  const mic = app.layout("id:composer:microphone")!,
    chooser = app.layout("id:composer:inputs")!;
  expect(chooser.height).toBe(40);
  expect(chooser.width).toBe(24);
  expect(chooser.x - mic.x - mic.width).toBe(0);
  await app.press("Choose microphone");
  await app.waitFor("role:menuitemradio[System default]");
  expect(app.shows("text:Choose microphone")).toBe(true);
  await app.press("role:menuitemradio[USB headset]");
  await app.waitFor("Input: usb");
});

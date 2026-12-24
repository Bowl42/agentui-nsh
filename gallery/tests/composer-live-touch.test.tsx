// Live transcript layout on the headless touch platform; native iOS remains unverified.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("LiveOnAPhone aligns the recording dot and caps a long transcript at eight lines", async () => {
  const app = await open("./fixtures/composer-live.tsx", { platform: "ios", width: 390, height: 844 });
  await app.press("Long transcript");
  await app.press("Voice input");
  await app.waitFor("id:composer:live");
  const live = app.layout("id:composer:live")!,
    dot = app.layout("id:composer:recording:dot")!;
  expect(dot.x - live.x).toBe(12);
  expect(live.height <= 208).toBe(true);
  expect(app.spanStyle("text:Rename the helper >> nth=0")?.fontSize).toBe(16);
  await app.press("Done");
  await app.waitUntil(() => app.value("id:composer:editor") === "Rename the helper to sendFile");
});

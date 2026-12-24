// The software keyboard and taps, which only a device or simulator has:
//   nsh test tests/keyboard-taps.test.tsx --target ios --device <udid>
import { expect, open, test } from "nsh/test";

/** `modules` stand-ins work headless only, and a desktop target has no iOS. */
async function onDevice(): Promise<boolean> {
  try {
    using _ = await open("../KeyboardTaps.tsx", { platform: "ios", modules: { nsh: {} } });
    return false;
  } catch (error) {
    if (!String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
  }
  try {
    using _ = await open("../KeyboardTaps.tsx", { platform: "ios" });
    return true;
  } catch (error) {
    if (!String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    return false;
  }
}

const deviceTest = (await onDevice()) ? test : test.skip;

deviceTest(
  "with the keyboard up a button acts on the first tap, and a tap on empty space puts it away",
  async () => {
    using app = await open("../KeyboardTaps.tsx", { platform: "ios" });
    const raise = async () => {
      await app.type("id:field", "a");
      await app.waitFor("text:keyboard up");
    };
    await raise();
    // Under the page, in it, in an area nested in it, and in an area nested in
    // a scroll view that keeps nsh's default: on iOS the innermost decides.
    // (Android asks the outermost, here the page, so `never` would act there
    // too: keyboard-matrix.test.tsx has both platforms.)
    for (const name of ["footer", "body", "area", "deep"]) {
      await app.press(`id:${name}`);
      await app.waitFor(`text:pressed: ${name}`);
      await app.wait(500);
      expect(app.shows("text:keyboard up")).toBe(true);
    }
    // The innermost's own choice holds: this tap only puts the keyboard away.
    await app.press("id:never");
    await app.waitFor("text:keyboard down");
    expect(app.shows("text:pressed: deep")).toBe(true);
    await raise();
    // A real touch on empty space (`press` needs a pressable view).
    await app.drag("id:blank", { x: 0, y: 0 });
    await app.waitFor("text:keyboard down");
    expect(app.shows("text:pressed: deep")).toBe(true);
  },
  120000,
);

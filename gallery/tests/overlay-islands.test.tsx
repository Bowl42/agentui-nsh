// The source overlay keeps marking separate from zoom and actions, centered between image and composer.
// The overlay and viewer are the Rust ones (agentui's): the rest of the tools are the dock's
// `viewer-dock-tools` island, marking's edits `viewer-edits-group` (agentui's two
// `viewer-tool-group`s in its `viewer-dock`).
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
for (const phone of [false, true])
  (phone ? headlessTest : test)(`ViewerOverlay ${phone ? "PhoneMark" : "TitleRowAndDock"}: marking and remaining tools form two whole islands`, async () => {
    const options = { platform: phone ? ("ios" as const) : ("macos" as const), width: phone ? 390 : 900, height: 700 };
    const launch = async () => {
      try {
        return await open("./fixtures/overlay-islands.tsx", {
          ...options,
          modules: {
            nsh: { "Image.prefetch": () => undefined, "Image.getSize": () => ({ width: 1600, height: 900 }) },
          },
        });
      } catch (error) {
        if (!String(error).includes("unsupported") && !String(error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
        return open("./fixtures/overlay-islands.tsx", options);
      }
    };
    using app = await launch();
    await app.press("role:button[Open]");
    const rest = () => app.layout("id:viewer-dock-tools")!;
    expect(rest().height).toBe(36);
    const mark = app.layout("role:button[Mark]")!;
    expect(mark.x < rest().x || mark.y + mark.height < rest().y).toBe(true);
    expect(app.layout("role:button[Copy image]")!.x < app.layout("role:button[Show in library]")!.x).toBe(true);
    expect(app.layout("role:button[Show in library]")!.x < app.layout("role:button[Download]")!.x).toBe(true);
    expect(app.layout("role:button[Download]")!.x < app.layout("role:button[More]")!.x).toBe(true);
    expect(rest().y >= app.layout("id:viewer-content")!.y + app.layout("id:viewer-content")!.height).toBe(true);
    expect(rest().y + rest().height < app.layout("id:message")!.y).toBe(true);
    if (phone) {
      await app.press("role:button[Mark]");
      const lasso = app.layout("role:button[Lasso]")!;
      const edits = app.layout("id:viewer-edits-group")!;
      expect(edits.x >= 0 && edits.x + edits.width <= 390).toBe(true);
      expect(lasso.y + lasso.height < rest().y).toBe(true);
      expect(rest().x >= 0 && rest().x + rest().width <= 390).toBe(true);
    } else {
      await app.press("role:button[More]");
      expect(app.count("role:menuitem[Open in Preview]")).toBe(1);
      await app.keyboard.press("escape");
    }
  });

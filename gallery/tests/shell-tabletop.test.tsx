// Source tabletop stories keep the conversation above a reserved fold and composer twelve points below it.
import { test, open, expect } from "nsh/test";
// On the Rust shell: agentui's part name (`agent-app-dock`) where the TSX library had `app-dock`.
import { isHeadless } from "./target";
const foldTest = (await isHeadless()) ? test : test.skip;
for (const phone of [false, true]) {
  foldTest(
    `Screens ${phone ? "TabletopPhone" : "Tabletop"} separates reading and composing around the fold`,
    async () => {
      const width = phone ? 390 : 880;
      const height = phone ? 844 : 690;
      const top = phone ? 411 : 334;
      const app = await open("fixtures/shell-thread-unfolded.tsx", {
        platform: "ios",
        width,
        height,
        modules: { nsh: { platform: { os: "ios", idiom: phone ? "phone" : "pad" } } },
        reservedRegions: [{ kind: "division", bounds: { origin: { x: 0, y: top }, size: { width, height: 22 } } }],
      });
      await app.waitUntil(() => Math.abs(app.layout("id:agent-app-dock")!.y - top) < 1);
      const conversation = app.layout("id:screen-conversation")!;
      expect(conversation.y + conversation.height).toBeLessThanOrEqual(top);
      const composer = app.layout("id:composer")!;
      expect(composer.y).toBe(top + 22 + 12);
      await app.type("id:composer:editor", "Review the example");
      expect(app.value("id:composer:editor")).toBe("Review the example");
      expect(app.layout("id:agent-app-dock")!.y).toBe(top);
    },
  );
}

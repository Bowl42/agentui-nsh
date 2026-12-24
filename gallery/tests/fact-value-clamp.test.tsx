// agentui's Fact value is `truncate`: a long value stays on one line.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
for (const platform of ["macos", "ios"] as const) {
  (platform === "ios" ? headlessTest : test)(`Fact values clamp to one line on ${platform}`, async () => {
    const app = await open("fixtures/fact-value-clamp.tsx", { platform, width: 800, height: 400 });
    await app.waitFor("text:$1.20");
    const line = app.layout("text:$1.20")!.height;
    const plain = app.layout("text:~/code/app/a/long/synthetic/project/directory/for/testing/clamp")!;
    expect(plain.height).toBe(line);
    expect(plain.width).toBeLessThanOrEqual(256);
    const nested = app.layout("text:~/code/app/another/long/synthetic/project/directory/path")!;
    expect(nested.height).toBe(line);
  });
}

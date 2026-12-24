// Ports agentui's source-offset assertions for accents, overlapping terms and empty queries.
import { expect, open, test } from "nsh/test";
test("Places keeps combining accents whole merges matches and ignores empty terms", async () => {
  using app = await open("./fixtures/search-highlight-helpers.tsx", { platform: "macos" });
  const result = JSON.parse(app.accessibility("id:result")!.name);
  expect(result.accents).toEqual([
    { start: 0, end: 5 },
    { start: 6, end: 10 },
  ]);
  expect(result.overlap).toEqual([{ start: 0, end: 3 }]);
  expect(result.empty).toEqual([]);
});

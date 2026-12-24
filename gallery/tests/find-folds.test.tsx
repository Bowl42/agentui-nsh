// Verifies folded result disclosure and post-expansion scroll geometry.
import { expect, open, test } from "nsh/test";
test("FoldedRun reveals work step details and run before scrolling to its result", async () => {
  using app = await open("./fixtures/find-folds.tsx", { width: 900, height: 700 });
  await app.type("id:conversation-find-input", "quartzneedle");
  await app.waitUntil(() => app.accessibility("role:button[Run]")?.expanded === true);
  for (const label of ["Work", "Step details", "Run"])
    expect(app.accessibility(`role:button[${label}]`)?.expanded).toBe(true);
  expect(app.layout("id:row:work >> text:quartzneedle")!.clipped).toBe(false);
});
test("ClampedMessage expands the matched message and reveals its exact result", async () => {
  using app = await open("./fixtures/find-folds.tsx", { width: 900, height: 700 });
  await app.type("id:conversation-find-input", "amberneedle");
  await app.waitUntil(() => app.accessibility("id:folded-message >> role:button[Show less]")?.expanded === true);
  await app.waitUntil(() => app.layout("id:amber-match")?.clipped === false);
  expect(app.layout("id:folded-message:content")!.height).toBeGreaterThan(120);
});

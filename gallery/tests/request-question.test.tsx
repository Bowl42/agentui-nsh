// Replays Ask, Asking, AskingSeveral and the radio-persistence half of Collapse.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/request-question.tsx", { platform: "macos", width: 700, height: 900 });
test("Asking names and describes the card and numbers its two radio choices", async () => {
  using app = await start();
  expect(app.accessibility("id:question")?.name).toBe("Where should the release go?");
  expect(app.accessibility("id:question")?.description).toBe("main is protected; a PR needs one review.");
  expect(app.count("id:question >> role:radio")).toBe(2);
  expect(app.texts()).toContain("1");
  expect(app.texts()).toContain("2");
});
test("Ask submits a choice and reopens immutable selected options", async () => {
  using app = await start();
  await app.press("id:pr");
  await app.press("Answer");
  await app.press("id:question:decision");
  expect(app.count("id:question >> role:radio")).toBe(0);
  expect(app.shows("Answer")).toBe(false);
  expect(app.count("id:question >> role:list")).toBe(1);
  expect(app.texts()).toContain("Open a PR against main");
  expect(app.texts()).toContain("Push directly");
});
test("AskingSeveral toggles four independent checkboxes", async () => {
  using app = await start();
  expect(app.count("id:several >> role:checkbox")).toBe(4);
  await app.press("id:Lint");
  await app.press("id:Story tests");
  for (const label of ["Lint", "Story tests"]) expect(app.accessibility(`id:${label}`)?.checked).toBe("true");
  expect(app.viewStyle("id:Lint:indicator")?.backgroundColor).toBe(
    app.viewStyle("role:button[Run checks]")?.backgroundColor,
  );
  expect(app.viewStyle("id:Type-check:indicator")?.backgroundColor).not.toBe(
    app.viewStyle("role:button[Run checks]")?.backgroundColor,
  );
  for (const label of ["Type-check", "Build"]) expect(app.accessibility(`id:${label}`)?.checked).toBe("false");
});
test("Collapse preserves a radio choice and restores the original card height", async () => {
  using app = await start();
  await app.press("id:pr");
  const before = app.layout("id:question")!.height;
  await app.press("id:question:collapse");
  await app.waitUntil(() => app.layout("id:question")!.height === 48);
  expect(app.shows("Answer")).toBe(false);
  await app.press("Where should the release go?");
  await app.waitUntil(() => app.layout("id:question")!.height === before);
  expect(app.accessibility("id:pr")?.checked).toBe("true");
});

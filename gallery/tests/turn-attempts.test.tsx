// Pins source steer segment timing and deferred/retry behavior of superseded work.
import { expect, open, test } from "nsh/test";
import { agentTurnFolds, thoughtLine } from "../../src/components/agent-turn";
const start = () => open("./fixtures/turn-attempts.tsx", { width: 900, height: 1000, clock: { time: 100000 } });
test("Steered separates before and after work durations", async () => {
  using app = await start();
  expect(app.accessibility("id:steered:work")?.name).toBe("Worked for 1m 30s");
  expect(app.accessibility("id:steer:continued")?.name).toBe("Worked for 40s");
  for (const id of ["steered:work", "steer:continued"]) {
    expect(app.accessibility(`id:${id}`)?.expanded).toBe(false);
    await app.press(`id:${id}`);
    expect(app.accessibility(`id:${id}`)?.expanded).toBe(true);
  }
  expect(app.shows("id:before")).toBe(true);
  expect(app.shows("id:after")).toBe(true);
  const bubble = app.layout("id:steer:bubble")!,
    turn = app.layout("id:steered")!;
  expect(bubble.x + bubble.width).toBe(turn.x + turn.width);
  expect(app.accessibility("id:steered >> role:header[You]")?.level).toBe(3);
  for (const id of ["steered:work", "steer:continued"]) {
    await app.press(`id:${id}`);
    expect(app.accessibility(`id:${id}`)?.expanded).toBe(false);
  }
  expect(app.shows("id:steer:bubble")).toBe(true);
});
test("SteeredTwice has no empty work segment between consecutive steers", async () => {
  using app = await start();
  expect(app.count("id:twice >> role:button")).toBe(2);
  expect(app.shows("id:first-steer:continued")).toBe(false);
  expect(app.accessibility("id:last-steer:continued")?.name).toBe("Worked for 12s");
  expect(app.texts()).toContain("Use the helper");
  expect(app.texts()).toContain("Keep the API unchanged");
});
test("SteeredRunning counts elapsed time from the latest steer", async () => {
  using app = await start();
  expect(app.accessibility("id:live:work")?.name).toBe("Worked for 1m 30s");
  expect(app.accessibility("id:live-steer:continued")?.name).toBe("Working · 42s");
  expect(app.shows("id:live:work:active")).toBe(false);
  expect(app.accessibility("id:live-steer:continued:active")?.busy).toBe(true);
  expect(app.shows("id:live-command")).toBe(true);
  await app.clock!.runFor(2000);
  expect(app.accessibility("id:live-steer:continued")?.name).toBe("Working · 44s");
});
test("SupersededDeferred requests once on first expansion and shows loading", async () => {
  using app = await start();
  expect(app.accessibility("id:lazy")?.expanded).toBe(false);
  expect(app.texts()).toContain("Loads 0");
  await app.press("id:lazy");
  expect(app.texts()).toContain("Loads 1");
  expect(app.shows("role:group[Loading steps]")).toBe(true);
  await app.press("id:lazy");
  await app.press("id:lazy");
  expect(app.texts()).toContain("Loads 1");
});
test("SupersededFailed retries the missing attempt and clears its alert", async () => {
  using app = await start();
  expect(app.shows("role:alert")).toBe(true);
  await app.press("Retry");
  expect(app.texts()).toContain("Loaded attempt");
  expect(app.shows("role:alert")).toBe(false);
});

test("ThinkingLine cleans streamed Markdown without discarding meaningful punctuation", async () => {
  using app = await start();
  expect(app.accessibility("id:thought")?.name.trim()).toBe("Planning the split");
  const cases = [
    ["**Old**\n\n__New `heading`__", "New heading"],
    ["Old thought.\n\nNewest thought! More detail.", "Newest thought!"],
    ["Read [the docs](https://example.com) and ![diagram](image.png). Then test.", "Read the docs and diagram."],
    ["Read `vite.config.ts` first. Then test.", "Read vite.config.ts first."],
    ["> - **Bold** item", "Bold item"],
    ["**Two** bold **words**", "Two bold words"],
    ["> > 1) [x] ~~Done~~ item", "Done item"],
    ["## Step two", "Step two"],
    ["Keep snake_case_name and a * b", "Keep snake_case_name and a * b"],
    ["*Emphasis* and _more_", "Emphasis and more"],
    ["**Plann", "Plann"],
    ["Previous thought.\n\n- ", "Previous thought."],
    ["Previous thought.\n\n**", "Previous thought."],
    ["…so the test fails. Then", "…so the test fails."],
    ['She said "Done!" Then left.', 'She said "Done!"'],
    ["Normal sentence? Another one.", "Normal sentence?"],
    ["See <https://example.com/docs>", "See https://example.com/docs"],
    ["", ""],
    [" \n\t", ""],
  ];
  for (const [input, output] of cases) expect(thoughtLine(input!)).toBe(output);
});

test("Superseded supports pointer, Enter and Space while mounting only expanded detail", async () => {
  using app = await open("./fixtures/turn-superseded-keyboard.tsx", { platform: "macos", width: 700, height: 700 });
  expect(app.texts()).toContain("Cut off by a steer");
  expect(app.shows("id:old-read")).toBe(false);
  expect(app.accessibility("id:old-attempt")?.expanded).toBe(false);
  expect(app.shows("id:old-answer")).toBe(false);
  await app.press("id:old-attempt");
  await app.waitUntil(() => app.accessibility("id:old-attempt")?.expanded === true);
  expect(app.shows("id:old-read")).toBe(true);
  expect(app.shows("id:old-answer")).toBe(true);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  for (const [key, expanded] of [
    ["enter", false],
    ["space", true],
    ["space", false],
  ] as const) {
    await app.keyboard.press(key);
    await app.waitUntil(() => app.accessibility("id:old-attempt")?.expanded === expanded);
    expect(app.shows("id:old-read")).toBe(expanded);
    expect(app.shows("id:old-answer")).toBe(expanded);
  }
  expect(
    agentTurnFolds(
      {
        id: "replaced",
        parts: [
          {
            type: "superseded",
            id: "attempt",
            parts: [
              { type: "tool", id: "old:read", kind: "read", status: "done", path: "src/app.ts" },
              { type: "tool", id: "old:test", kind: "command", status: "done", command: "acme test" },
            ],
          },
          { type: "steer", id: "steer", content: "Use the helper" },
        ],
      },
      "old:test",
    ),
  ).toEqual(["replaced:work", "attempt", "attempt:work", "old:read:run"]);
});

test("SubagentsDone retains both answers below the closed custom-kind run", async () => {
  using app = await start();
  expect(app.accessibility("id:agent-1:run")?.name).toBe("Explored with 3 agents");
  expect(app.accessibility("id:agent-1:run")?.expanded).toBe(false);
  expect(app.texts()).toContain("Two of them point to the cache.");
  expect(app.texts()).toContain("Most of the time is spent loading.");
});
test("RunSummaryOtherActions overrides only omitted-action wording", async () => {
  using app = await start();
  expect(app.texts()).toContain("Explored 2 files, edited 2, ran 3 commands and 3 more");
});

// Wraps Markdown with source-story samples to measure block, list and table layout.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const stream = [
  "Compare them.\n\n| Tier | Pick |\n| --",
  "Compare them.\n\n| Tier | Pick |\n| -- | -- |\n| Basic | Start |\n| Dedicated",
  "Compare them.\n\n| Tier | Pick |\n| -- | -- |\n| Basic | Start |\n| Dedicated | Later |\n",
];
const samples = {
  compact:
    "- First compact item\n- A wrapped compact item with several ordinary words to reach a second line in the reading column\n  - Nested compact item\n- Last compact item",
  stream: "",
  type: "## デプロイが遅くなった理由\n\nキャッシュは deploy id ごとに計算されます。`contentHash` に変えてから速くなりました。",
  spacing:
    "# Title\n\nA paragraph first.\n\n## Section\n\n### Sub section\n\nText under it.\n\n- one\n- two\n\n> A quote\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n---\n\n#### Small heading\nRight after it.",
  list: "98. alpha\n99. bravo\n100. charlie\n101. delta\n\nText between lists.\n\n1. short alpha\n2. short bravo",
  bullets:
    "- First item\n- Another item with several ordinary words to wrap onto a second line in this narrow reading column\n  - Nested item\n- Last item",
  wide:
    "| Sentence | Path | Word | Notes |\n| -- | -- | -- | -- |\n| " +
    "A sentence with several ordinary words to wrap. ".repeat(12) +
    " | " +
    "acme/packages/".repeat(12) +
    " | Documentation | " +
    "0123456789abcdef".repeat(4) +
    " |",
};
const rootClass = "flex-1 bg-background p-4 gap-4";
const actionsClass = "flex-row gap-2";
const laneClass = "w-96";
mount(() => {
  const step = signal(0);
  const selected = signal<keyof typeof samples>("spacing");
  return (
    <Window id="main" title="Markdown prose layout">
      <View class={rootClass}>
        <View class={actionsClass}>
          <Each of={Object.keys(samples) as (keyof typeof samples)[]}>
            {(name) => <Button onPress={() => selected.set(name())}>{name()}</Button>}
          </Each>
        </View>
        <If when={selected() === "stream"}>
          <Button onPress={() => step.set(Math.min(2, step() + 1))}>Next chunk</Button>
        </If>
        <View testID="lane" class={laneClass}>
          <Markdown
            proseSize={selected() === "compact" ? "2sm" : "base"}
            testID="prose"
            mode={selected() === "stream" ? "streaming" : "static"}
          >
            {selected() === "stream" ? stream[step()] : samples[selected()]}
          </Markdown>
        </View>
      </View>
    </Window>
  );
});

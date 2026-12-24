// Wraps Markdown in a narrow answer; keeps the source sixty-row full-screen scenario.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const source = [
  "| Chunk | Before | After |",
  "| :-- | --: | --: |",
  ...Array.from({ length: 60 }, (_, at) => `| chunk-${at + 1}.js | ${at * 7 + 12} KB | ${at * 3 + 4} KB |`),
].join("\n");
mount(() => (
  <Window id="table" title="Table">
    <Scroll class={rootClass}>
      <Markdown>{source}</Markdown>
    </Scroll>
  </Window>
));

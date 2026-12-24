// Source TableAndCode combines numeric table columns and a seven-line numbered fence in one answer.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const source =
  "| Chunk | Before | After |\n| :-- | --: | --: |\n| index.js | 111 KB | 888 KB |\n| vendor.js | 888 KB | 111 KB |\n| pricing.css | 38 KB | 6 KB |\n\n```ts\nexport default defineConfig({\n  build: {\n    // one cached vendor chunk\n    cache: true,\n    cssCodeSplit: true,\n  },\n})\n```";
mount(() => (
  <Window id="main" title="Table and code">
    <Scroll class={rootClass}>
      <Markdown testID="answer">{source}</Markdown>
    </Scroll>
  </Window>
));

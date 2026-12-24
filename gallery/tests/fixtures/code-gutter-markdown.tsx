// The default Markdown long fence uses the same full-count gutter before and after expansion.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const source =
  "```typescript\n" + Array.from({ length: 5000 }, (_, i) => `const line${i} = "sample";`).join("\n") + "\n```";
mount(() => (
  <Window id="markdown-gutter" title="Markdown gutter">
    <Scroll class={rootClass}>
      <Markdown>{source}</Markdown>
    </Scroll>
  </Window>
));

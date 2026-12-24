// Exercises the source LongFence through Markdown, using the default bounded CodeBlock renderer.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const generated = Array.from({ length: 5000 }, (_, i) => `export const value${i + 1} = ${i + 1} // generated`).join(
  "\n",
);
mount(() => (
  <Window id="main" title="Long Markdown fence">
    <Scroll class={rootClass}>
      <Markdown>{"Generated:\n\n```ts\n" + generated + "\n```"}</Markdown>
    </Scroll>
  </Window>
));

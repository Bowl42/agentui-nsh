// Renders source-length ordinary prose through Markdown without long-run controls.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="words" title="Words">
    <Scroll class={rootClass}>
      <Markdown>{"A sentence of ordinary words that goes on. ".repeat(200)}</Markdown>
    </Scroll>
  </Window>
));

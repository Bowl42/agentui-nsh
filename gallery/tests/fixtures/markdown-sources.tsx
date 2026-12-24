// Wraps Markdown with source-style citation marks and two synthetic documentation sources.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const source =
  "## What changed\n\nThe cache now follows content.[^1] The build skips unchanged files.[^2]\n\n- One shared cache\n- Fewer writes\n\n> Measure before changing it.\n\n[^1]: [Configuration options](https://example.com/configuration)\n[^2]: [Build guide](https://docs.example.com/build)";
mount(() => (
  <Window id="sources" title="Markdown sources">
    <Scroll class={rootClass}>
      <Markdown testID="sources">{source}</Markdown>
    </Scroll>
  </Window>
));

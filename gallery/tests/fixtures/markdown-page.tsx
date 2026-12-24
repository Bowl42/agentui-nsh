// Mounts the real gallery page to check that source copying has its own labelled section.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/markdown";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => (
  <Window id="main" title="Markdown examples">
    <Scroll class={rootClass}>{page.render()}</Scroll>
  </Window>
));

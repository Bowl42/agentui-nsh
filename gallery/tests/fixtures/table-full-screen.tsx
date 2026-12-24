// Wraps TablePreview with the source eighty-row full-screen scenario.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { TablePreview } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="full-table" title="Table preview">
    <Scroll class={rootClass}>
      <TablePreview
        title="Deploys by region"
        columns={["Region", "Deploys", "Note"]}
        rows={Array.from({ length: 80 }, (_, i) => [`region-${i}`, String(i), "fine"])}
        onDownload={() => {}}
      />
    </Scroll>
  </Window>
));

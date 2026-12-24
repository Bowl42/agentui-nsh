// Wraps TablePreview with caller-rendered cells and translated action labels.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { SearchHighlight, TablePreview } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="table-labels" title="Table labels">
    <View class={rootClass}>
      <TablePreview
        columns={["Region", "Count", "Note"]}
        rows={[["acme", "42", "fixed"]]}
        renderCell={(value) => <SearchHighlight terms={["fixed"]}>{value}</SearchHighlight>}
        onDownload={() => {}}
        labels={{
          size: (r, c) => `${r} records / ${c} fields`,
          copy: "Copy records",
          copied: "Records copied",
          copyFailed: "Records refused",
          download: "Export records",
          csv: "Comma separated",
          markdown: "Pipe table",
          fullScreen: "Expand records",
          close: "Dismiss records",
        }}
      />
    </View>
  </Window>
));

// Uses native TablePreview to verify the source frame, title, size, wrapping and export contract.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { TablePreview } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const tableClass = "w-188";
const columns = ["Region", "Deploys", "Note"];
const rows = [
  ["acme-west", "42", 'Slow, then "fixed"'],
  ["acme-east", "17", "Two lines:\nfirst, then second"],
  [
    "acme-south",
    "8",
    "A long note that goes on and on about the deploy, its images, its cache and the time each took, so it wraps.",
  ],
];
mount(() => {
  const downloaded = signal("");
  return (
    <Window id="table-default" title="Table preview">
      <View class={rootClass}>
        <TablePreview
          testID="table"
          class={tableClass}
          columns={columns}
          rows={rows}
          title="Deploys by region"
          onDownload={(file, format) => downloaded.set(JSON.stringify({ file, format }))}
        />
        <Text>{downloaded()}</Text>
      </View>
    </Window>
  );
});

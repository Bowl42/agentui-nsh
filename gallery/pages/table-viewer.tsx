// Gallery shows the native table viewer and its supported interaction states.
import { View, signal } from "nsh";
import { TableViewer } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
export const page: Page = {
  id: "table-viewer",
  title: "Table viewer",
  group: "components",
  render: () => {
    const message = signal("No cell sent");
    return (
      <View class={frame}>
        <TableViewer
          name="usage.csv"
          columns={["Name", "Count"]}
          rows={[
            ["acme", "12"],
            ["example", "2"],
            ["sam", "30"],
          ]}
          onAddToChat={(cell) => message.set(cell ? `Sent ${cell.value}` : "Sent table")}
        />
        <Text>{message()}</Text>
      </View>
    );
  },
};

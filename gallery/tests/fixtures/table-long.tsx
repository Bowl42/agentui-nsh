// Native DataTable receives a long caller-owned dataset and retains virtual cell navigation.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { TableViewer } from "agentui-nsh";
const rows = Array.from({ length: 5000 }, (_, i) => [`row ${i + 1}`, String(i + 1)]);
const classes = { root: "flex-1 p-4" };
mount(() => (
  <Window id="main" title="Long table">
    <View class={classes.root}>
      <TableViewer name="events.csv" columns={["name", "count"]} rows={rows} details={["CSV"]} />
    </View>
  </Window>
));

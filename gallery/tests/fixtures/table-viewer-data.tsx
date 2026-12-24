// Table stories use synthetic plan data and a virtualized 5000-row grid.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { TableViewer, parseCsv } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const csv = `plan,region,price,seats
Starter,eu,9,"1,204"
Starter,us,9,"3,881"
Team,eu,29,612
Team,us,29,"1,940"
Scale,eu,99,88
Scale,us,99,241
Starter,apac,9,702
Team,apac,29,133
Scale,apac,99,12
Enterprise,us,,9`;
const [columns, ...rows] = parseCsv(csv);
const many = Array.from({ length: 5000 }, (_, i) => [`row ${i + 1}`, String((i * 37) % 1000)]);
mount(() => {
  const long = signal(false),
    sent = signal("");
  return (
    <Window id="main" title="Table viewer">
      <View class="flex-1">
        <Button onPress={() => long.set(!long())}>Long data</Button>
        <TableViewer
          name="plans.csv"
          columns={long() ? ["name", "count"] : columns!}
          rows={long() ? many : rows}
          totalRows={long() ? undefined : 1284}
          details={["CSV"]}
          onAddToChat={(value) => sent.set(JSON.stringify(value))}
        />
        <Text testID="table-sent">{sent()}</Text>
      </View>
    </Window>
  );
});

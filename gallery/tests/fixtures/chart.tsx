// Composes native chart wrappers to verify keyboard readouts, reactive labels and data replacement.
import { mount, signal, View, type ViewRef } from "nsh";
import { Button, ChartContainer, ChartPlot, ChartLine, ChartLegendContent } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4 w-96", controls: "flex-row flex-wrap gap-2" };
const rows = [
  { month: "January", runs: 12 },
  { month: "February", runs: 24 },
  { month: "March", runs: 36 },
];
mount(() => {
  let plot: ViewRef | undefined;
  const data = signal(rows);
  const localized = signal(false);
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Button onPress={() => plot?.focus()}>Focus chart</Button>
        <Button onPress={() => data.set([rows[0]])}>Short range</Button>
        <Button onPress={() => data.set([])}>Clear data</Button>
        <Button onPress={() => localized.set(true)}>Change labels</Button>
      </View>
      <ChartContainer
        label="Sample usage"
        config={{ runs: { label: localized() ? "Executions" : "Runs", color: "chart-2" } }}
      >
        <ChartPlot
          data={data()}
          testID="plot"
          accessibilityLabel="Monthly runs"
          labelKey="month"
          ref={(ref) => {
            plot = ref;
          }}
          valueFormatter={(value) => `${value} units`}
        >
          <ChartLine dataKey="runs" />
        </ChartPlot>
        <ChartLegendContent />
      </ChartContainer>
    </View>
  );
});

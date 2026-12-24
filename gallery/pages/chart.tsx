// Exercises native Plot wrappers with agentui series colors, axes, legends and hover readouts.
import { UsageChart } from "../examples/usage-chart";
import { View } from "nsh";
import { ChartContainer, ChartPlot, ChartLine, ChartArea, ChartBar, ChartPie, ChartGrid, ChartAxis, ChartLegendContent, type ChartConfig, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = {
  row: "flex-row flex-wrap gap-8",
  container: "w-80 max-w-full",
  plot: "mx-4 mb-4",
  empty: "h-32 items-center justify-center",
};
const data = [
  { month: "Jan", runs: 186, failures: 80 },
  { month: "Feb", runs: 305, failures: 200 },
  { month: "Mar", runs: 237, failures: 120 },
  { month: "Apr", runs: 73, failures: 190 },
  { month: "May", runs: 209, failures: 130 },
  { month: "Jun", runs: 214, failures: 140 },
];
const config: ChartConfig = {
  runs: { label: "Runs", color: "chart-2" },
  failures: { label: "Failures", color: "chart-4" },
};
const shares = [
  { category: "runs", value: 72 },
  { category: "failures", value: 28 },
];
function Cartesian(props: { kind: "line" | "area" | "bar" }) {
  return (
    <ChartContainer
      config={config}
      label={`${props.kind} chart: runs and failures per month`}
      class={classes.container}
    >
      <ChartPlot
        data={data}
        labelKey="month"
        testID={`chart-${props.kind}`}
        accessibilityLabel={`${props.kind} chart`}
        xScale={{ type: props.kind === "bar" ? "band" : "point", paddingInner: 0.2 }}
        yScale={{ type: "linear", domain: [0, 400] }}
        class={classes.plot}
      >
        <ChartGrid y={[0, 100, 200, 300, 400]} />
        <If
          when={props.kind === "bar"}
          else={
            <>
              <If when={props.kind === "area"}>
                <ChartArea dataKey="runs" />
                <ChartArea dataKey="failures" />
              </If>
              <ChartLine dataKey="runs" />
              <ChartLine dataKey="failures" />
            </>
          }
        >
          <ChartBar dataKey="runs" />
          <ChartBar dataKey="failures" />
        </If>
        <ChartAxis
          placement="bottom"
          tickValues={[0, 1, 2, 3, 4, 5]}
          format={(value) => data[Math.round(value)]?.month ?? ""}
        />
      </ChartPlot>
      <ChartLegendContent />
    </ChartContainer>
  );
}
export const page: Page = {
  id: "chart",
  title: "Chart",
  group: "ui",
  render: () => (
    <>
      <View class={classes.row}>
        <Section title="Lines">
          <Cartesian kind="line" />
        </Section>
        <Section title="Areas">
          <Cartesian kind="area" />
        </Section>
        <Section title="Bars">
          <Cartesian kind="bar" />
        </Section>
        <Section title="Pie">
          <ChartContainer config={config} label="Runs and failures share" class={classes.container}>
            <ChartPlot
              data={shares}
              categoryKey="category"
              valueKey="value"
              accessibilityLabel="Share by result"
              testID="chart-pie"
            >
              <ChartPie value="value" color="category" />
            </ChartPlot>
            <ChartLegendContent />
          </ChartContainer>
        </Section>
      </View>
      <Section title="Usage over time">
        <UsageChart />
      </Section>
      <Section title="No data">
        <ChartContainer config={config} label="Empty chart">
          <View class={classes.empty}>
            <Text tone="muted">No data available</Text>
          </View>
        </ChartContainer>
      </Section>
    </>
  ),
};

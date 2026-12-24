// agentui's chart composition on nsh-base's plot: ChartContainer holding the plot and its marks
// (as agentui's holds recharts'), the series' colours from its config, ChartTooltipContent as the
// plot's tooltip for the hovered row, ChartLegendContent under it. Samples are fictional.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Plot, Line, Grid, PlotAxis } from "nsh/base/plot";
import { Button, ChartContainer, ChartTooltipContent, ChartLegendContent } from "agentui-nsh/ui";
const rows = [
  { month: "January", desktop: 1860, mobile: 80 },
  { month: "February", desktop: 3050, mobile: 200 },
  { month: "March", desktop: 2370, mobile: 120 },
];
const config = [
  { key: "desktop", label: "Desktop", color: "var(--chart-1)" },
  { key: "mobile", label: "Mobile", color: "chart-2" },
];
mount(() => {
  let plot: ViewRef | undefined;
  const hovered = signal<number | null>(null);
  const row = () => (hovered() === null ? undefined : rows[hovered()!]);
  return (
    <Window id="main" title="Chart" defaultSize={{ width: 640, height: 520 }}>
      <View class="p-6 gap-4 w-128">
        <Button onPress={() => plot?.focus()}>Focus chart</Button>
        <ChartContainer testID="chart" config={config} class="h-64">
          <Plot
            ref={(r) => {
              plot = r;
            }}
            testID="plot"
            data={rows}
            x="month"
            xScale={{ type: "band" }}
            class="flex-1"
            crossLineClass="w-px h-full bg-border"
            dotClass="size-2 rounded-full border-0"
            onHoverChange={(e) => hovered.set(e.index)}
            tooltipContent={
              <ChartTooltipContent
                label={row()?.month}
                payload={
                  row()
                    ? [
                        { key: "desktop", value: row()!.desktop },
                        { key: "mobile", value: row()!.mobile },
                      ]
                    : []
                }
              />
            }
          >
            <Grid class="stroke-border/50" />
            <Line y="desktop" class="stroke-chart-1 stroke-2" />
            <Line y="mobile" class="stroke-chart-2 stroke-2" />
            <PlotAxis placement="bottom" labelClass="text-muted-foreground pt-2" />
          </Plot>
        </ChartContainer>
        <ChartContainer config={config} class="aspect-auto">
          <ChartLegendContent />
        </ChartContainer>
      </View>
    </Window>
  );
});

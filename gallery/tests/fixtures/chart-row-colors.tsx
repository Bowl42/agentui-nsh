// A day chart as agentui's usage page draws it: today's bar in the primary
// token, earlier days muted, and one CSS color series beside it.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ChartBar, ChartContainer, ChartPlot } from "agentui-nsh/ui";
const days = [
  { day: "Mon", cost: 2, when: "earlier" },
  { day: "Tue", cost: 5, when: "earlier" },
  { day: "Wed", cost: 3, when: "today" },
];
mount(() => (
  <Window id="chart-row-colors" title="Chart row colors">
    <View class="flex-1 bg-background p-6">
      <ChartContainer
        label="Cost by day"
        config={{
          cost: { label: "Cost", color: "primary" },
          today: { label: "Today", color: "primary" },
          earlier: { label: "Earlier", color: "muted-foreground" },
          budget: { label: "Budget", color: "#ff0000" },
        }}
      >
        <ChartPlot
          testID="days"
          data={days}
          labelKey="day"
          series={["cost"]}
          xScale={{ type: "band", paddingInner: 0.3 }}
          yScale={{ type: "linear", domain: [0, 6] }}
        >
          <ChartBar dataKey="cost" color="when" />
        </ChartPlot>
      </ChartContainer>
    </View>
  </Window>
));

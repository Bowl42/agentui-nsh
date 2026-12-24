// Usage story composition: range controls, native stacked bars and an accessible parallel table.
// Its chart uses the crate's port-only ChartPlot, ChartBar, ChartAxis and ChartGrid (Rust, reading
// ChartContainer's config); agentui's own composition on nsh-base's plot is in
// tests/fixtures/chart-agentui.tsx.
import { signal, View } from "nsh";
import { ChartContainer, ChartPlot, ChartBar, ChartAxis, ChartGrid, Card, CardHeader, CardTitle, CardDescription, CardContent, ToggleGroup, ToggleGroupItem, Table, TableHeader, TableBody, TableRow, TableHead, TableCell, Text } from "agentui-nsh/ui";
export type UsageRange = "24h" | "7d" | "30d";
const hour = 3600000,
  now = Date.UTC(2026, 10, 7, 12);
export function usageRows(range: UsageRange) {
  const count = range === "24h" ? 24 : range === "7d" ? 7 : 30,
    width = range === "24h" ? hour : 24 * hour;
  return Array.from({ length: count }, (_, i) => {
    const calls = i % 5 === 3 ? 0 : 2 + ((i * 7) % 11);
    return {
      startedAt: now - (count - i) * width,
      calls,
      input: calls * (900 + ((i * 131) % 700)),
      output: calls * (300 + ((i * 97) % 400)),
    };
  });
}
const classes = {
  card: "w-full",
  controls: "self-start",
  tip: "gap-1 p-3 rounded-(--radius-lg) border border-border bg-popover",
  table: "min-w-0",
  cell: "flex-1 min-w-0",
  plot: "h-48 mb-6 ml-14",
  empty: "py-8 gap-2",
};
export type UsageLabels = {
  title: string;
  description: string;
  range: string;
  ranges: Record<UsageRange, string>;
  input: string;
  output: string;
  total: string;
  calls: (count: number) => string;
  empty: string;
  emptyHint: string;
  time: string;
  callCount: string;
};
const defaultLabels: UsageLabels = {
  title: "Usage",
  description: "Tokens in and out",
  range: "Range",
  ranges: { "24h": "24h", "7d": "7d", "30d": "30d" },
  input: "Input",
  output: "Output",
  total: "Total",
  calls: (count) => `${count} calls`,
  empty: "No usage yet",
  emptyHint: "Calls in this range show here.",
  time: "Time",
  callCount: "Calls",
};
export function UsageChart(props: { empty?: boolean; locale?: string; scale?: number; labels?: UsageLabels }) {
  const labels = () => props.labels ?? defaultLabels;
  const range = signal<UsageRange>("24h"),
    hovered = signal<number | null>(null);
  const rows = () =>
    props.empty
      ? []
      : usageRows(range()).map((r) => ({
          ...r,
          input: r.input * (props.scale ?? 1),
          output: r.output * (props.scale ?? 1),
        }));
  const number = (n: number) => new Intl.NumberFormat(props.locale ?? "en").format(n);
  const date = (t: number) =>
    new Intl.DateTimeFormat(
      props.locale ?? "en",
      range() === "24h" ? { hour: "numeric", timeZone: "UTC" } : { month: "short", day: "numeric", timeZone: "UTC" },
    ).format(t);
  const row = () => (hovered() === null ? undefined : rows()[hovered()!]);
  const readout = () => {
    const r = row();
    return r
      ? `${date(r.startedAt)}, ${labels().calls(r.calls)}, ${labels().input}: ${number(r.input)}, ${labels().output}: ${number(r.output)}, ${labels().total}: ${number(r.input + r.output)}`
      : "";
  };
  return (
    <Card testID="usage" class={classes.card}>
      <CardHeader>
        <CardTitle>{labels().title}</CardTitle>
        <CardDescription>{labels().description}</CardDescription>
      </CardHeader>
      <CardContent>
        <ToggleGroup
          accessibilityLabel={labels().range}
          class={classes.controls}
          value={[range()]}
          onValueChange={(e) => {
            if (!e.value.length) return;
            range.set(e.value[0] as UsageRange);
            hovered.set(null);
          }}
        >
          {(["24h", "7d", "30d"] as const).map((value) => (
            <ToggleGroupItem value={value}>{labels().ranges[value]}</ToggleGroupItem>
          ))}
        </ToggleGroup>
        <If
          when={rows().length > 0}
          else={
            <View class={classes.empty}>
              <Text>{labels().empty}</Text>
              <Text tone="muted">{labels().emptyHint}</Text>
            </View>
          }
        >
          <ChartContainer
            label={labels().title}
            config={{
              input: { label: labels().input, color: "chart-1" },
              output: { label: labels().output, color: "chart-2" },
            }}
          >
            <ChartPlot
              testID="usage-plot"
              class={classes.plot}
              data={rows()}
              xScale={{ type: "band" }}
              accessibilityLabel={labels().title}
              accessibilityValue={{ text: readout() }}
              focusStyle={{ opacity: 0.75 }}
              onHoverChange={(e) => hovered.set(e.index)}
              tooltipContent={
                <If when={!!row()}>
                  <View testID="usage-tooltip" class={classes.tip}>
                    <Text size="xs">{readout()}</Text>
                  </View>
                </If>
              }
            >
              <ChartGrid />
              <ChartBar dataKey="input" stack="tokens" />
              <ChartBar dataKey="output" stack="tokens" />
              <ChartAxis
                testID="usage-axis"
                placement="bottom"
                tickValues={[
                  0,
                  Math.floor((rows().length - 1) / 3),
                  Math.floor(((rows().length - 1) * 2) / 3),
                  rows().length - 1,
                ]}
                format={(v) => date(rows()[Math.round(v)]!.startedAt)}
              />
              <ChartAxis
                testID="usage-y-axis"
                placement="left"
                format={(v) => new Intl.NumberFormat(props.locale ?? "en", { notation: "compact" }).format(v)}
              />
            </ChartPlot>
          </ChartContainer>
          <Table accessibilityLabel={`${labels().title} ${range()}`} class={classes.table}>
            <TableHeader>
              <TableRow>
                {[labels().time, labels().callCount, labels().input, labels().output, labels().total].map((t) => (
                  <TableHead class={classes.cell}>
                    <Text size="xs">{t}</Text>
                  </TableHead>
                ))}
              </TableRow>
            </TableHeader>
            <TableBody>
              <Each of={rows()}>
                {(r) => (
                  <TableRow>
                    <TableCell class={classes.cell}>
                      <Text size="xs">{date(r().startedAt)}</Text>
                    </TableCell>
                    <TableCell class={classes.cell}>
                      <Text size="xs">{number(r().calls)}</Text>
                    </TableCell>
                    <TableCell class={classes.cell}>
                      <Text size="xs">{number(r().input)}</Text>
                    </TableCell>
                    <TableCell class={classes.cell}>
                      <Text size="xs">{number(r().output)}</Text>
                    </TableCell>
                    <TableCell class={classes.cell}>
                      <Text size="xs">{number(r().input + r().output)}</Text>
                    </TableCell>
                  </TableRow>
                )}
              </Each>
            </TableBody>
          </Table>
        </If>
      </CardContent>
    </Card>
  );
}

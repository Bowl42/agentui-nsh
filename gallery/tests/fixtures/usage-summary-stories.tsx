// Source summary states with separate units and caller-owned provenance.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { UsageSummary, UsageSummaryRows, AgentTurnFooter, AgentTurnInfo } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const rows = [
  {
    label: "Input tokens",
    value: "$0.84",
    unit: "USD",
    completeness: "estimated" as const,
    source: "Example price list",
    reason: "Cached input not reported yet.",
  },
  { label: "Image generation", value: "320 credits", unit: "credits", completeness: "unreconciled" as const },
  { label: "Code execution", value: null, unit: "USD", completeness: "unknown" as const },
  { label: "Web search", value: "14 searches", unit: "searches", completeness: "unpriced" as const },
];
mount(() => {
  const mode = signal("Default");
  return (
    <Window id="main" title="Usage summary stories">
      <View class="p-4 gap-4">
        <View class="flex-row gap-2">
          <Each of={["Default", "Running", "Unknown", "Empty", "InATurnsDetails"]}>
            {(name) => <Button onPress={() => mode.set(name())}>{name()}</Button>}
          </Each>
        </View>
        <If when={mode() === "Default"}>
          <UsageSummary
            totals={[
              { value: "$1.16", unit: "USD", completeness: "estimated" },
              { value: "320 credits", unit: "credits", completeness: "unreconciled" },
            ]}
            missing={["Web search"]}
          >
            <UsageSummaryRows rows={rows} />
          </UsageSummary>
        </If>
        <If when={mode() === "Running"}>
          <UsageSummary running totals={[{ value: "$0.42", unit: "USD", completeness: "partial" }]}>
            <UsageSummaryRows rows={rows} />
          </UsageSummary>
        </If>
        <If when={mode() === "Unknown"}>
          <UsageSummary totals={[{ value: null, unit: "USD", completeness: "unknown" }]} />
        </If>
        <If when={mode() === "Empty"}>
          <UsageSummary totals={[]} />
        </If>
        <If when={mode() === "InATurnsDetails"}>
          <AgentTurnFooter
            info={
              <AgentTurnInfo testID="turn-info" facts={["acme", "48s"]} details={<UsageSummaryRows rows={rows} />} />
            }
          />
        </If>
      </View>
    </Window>
  );
});

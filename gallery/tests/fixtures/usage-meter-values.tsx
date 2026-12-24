// Native ranges, lists and breakdown presentation from the source usage stories.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { UsageMeter, UsageMeterGraphic, UsageMeterList, UsageMeterBreakdown } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const labels = {
  context: "Context",
  requests: "Requests today",
  storage: "Storage",
  weekly: "Weekly",
  hours: "5 hours",
  ignored: "Ignored",
  resets: "Resets in 24m",
  plan: "Plan",
  title: "Usage values",
};
const rings = [
  { label: labels.weekly, value: 41, valueText: "41% used" },
  { label: labels.hours, detail: "Resets in 1h 12m", value: 78, valueText: "78% used", tone: "warning" as const },
  { label: labels.ignored, value: 99, valueText: "99%" },
];
mount(() => (
  <Window id="main" title={labels.title}>
    <View class="p-4 gap-3">
      <UsageMeter label={labels.context} value={31} valueText="31% used" testID="single">
        <Text>31%</Text>
      </UsageMeter>
      <UsageMeter label={labels.requests} variant="bar" value={82} valueText="82 of 100" testID="bar" />
      <UsageMeter label="Plan usage" rings={rings} testID="rings" />
      <View class="w-72" testID="list">
        <UsageMeterList
          meters={[
            { label: "Requests this hour", value: 82, valueText: "82 of 100", detail: labels.resets },
            { label: "Tokens today", value: 31, valueText: "31%" },
            { label: labels.storage, value: 2, max: 10, valueText: "2 of 10 GB" },
          ]}
        />
      </View>
      <UsageMeterBreakdown
        testID="plain"
        label="Plain quota"
        value={82}
        variant="bar"
        valueText="82 of 100"
        rows={[
          { label: "Resets", value: "in 4 h" },
          { label: labels.plan, value: "100 a day" },
        ]}
      />
      <UsageMeterBreakdown
        testID="rings-breakdown"
        label="Plan limits"
        rings={rings.slice(0, 2)}
        rows={[{ label: labels.plan, value: "Standard" }]}
      />
      <View class="flex-row gap-4">
        <UsageMeterGraphic testID="quiet" value={40} tone="quiet" />
        <UsageMeterGraphic testID="warning" value={80} tone="warning" />
        <UsageMeterGraphic testID="destructive" value={100} tone="destructive" />
      </View>
    </View>
  </Window>
));

// Token-colored rings and bars with fictional quota breakdown and actions.
import { signal } from "nsh";
import { UsageMeter, UsageMeterBreakdown, UsageMeterList } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section, Row } from "../page";
function Demo() {
  const compact = signal(false);
  const automatic = signal(true);
  return (
    <Section title="Rings, bars and limits">
      <Row>
        <UsageMeter value={31} label="Context" valueText="31% used">
          <Text>31%</Text>
        </UsageMeter>
        <UsageMeter value={82} tone="warning" label="Near limit" />
        <UsageMeter value={100} tone="destructive" variant="bar" label="Limit reached" />
        <UsageMeter
          rings={[
            { label: "Weekly", value: 41, valueText: "41% used" },
            { label: "Hourly", value: 78, valueText: "78% used" },
          ]}
          label="Plan limits"
        />
      </Row>
      <UsageMeterBreakdown
        testID="usage-breakdown"
        label="Context"
        value={31}
        valueText="31% used"
        rows={[
          { label: "Messages", value: "20k", amount: 20 },
          { label: "Tools", value: "11k", amount: 11 },
        ]}
        actions={[
          { label: "Compact older messages", onClick: () => compact.set(true) },
          { label: "Compact automatically", checked: automatic(), onCheckedChange: automatic.set },
        ]}
      >
        <Text>31%</Text>
      </UsageMeterBreakdown>
      <Text>{compact() ? "Compacted" : "Ready"}</Text>
      <UsageMeterList
        meters={[
          { label: "Requests", value: 82, valueText: "82 of 100", detail: "Resets in 24m", tone: "warning" },
          { label: "Storage", value: 20, valueText: "20% used" },
        ]}
      />
    </Section>
  );
}
export const page: Page = { id: "usage-meter", title: "Usage Meter", group: "components", render: Demo };

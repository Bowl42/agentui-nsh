// Usage fixtures keep units separate and unknown amounts explicit.
import { UsageSummary, UsageSummaryRows } from "agentui-nsh";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "usage-summary",
  title: "Usage Summary",
  group: "components",
  render: () => (
    <Section title="Totals and confidence">
      <UsageSummary
        totals={[
          { value: "$1.20", unit: "USD", completeness: "estimated" },
          { value: "200 credits", unit: "credits", completeness: "unreconciled" },
        ]}
        missing={["Search"]}
      >
        <UsageSummaryRows
          rows={[
            {
              label: "Input",
              value: "$1.20",
              unit: "USD",
              completeness: "estimated",
              source: "Example price list",
              reason: "Cache usage is not known.",
            },
            { label: "Execution", value: null, unit: "USD" },
          ]}
        />
      </UsageSummary>
      <UsageSummary totals={[{ value: "$0.20", unit: "USD", completeness: "partial" }]} running />
      <UsageSummary totals={[{ value: null, unit: "USD" }]} />
      <UsageSummary totals={[]} />
    </Section>
  ),
};

// Numeric adaptation of Input for quantities, including native stepping and bounds.
import { NumberInput, Field, FieldLabel } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "number-input",
  title: "Number input",
  group: "ui",
  render: () => (
    <>
      <Section title="Quantity">
        <Field>
          <FieldLabel>Max calls</FieldLabel>
          <NumberInput min={0} defaultValue={5} />
        </Field>
      </Section>
      <Section title="Compact">
        <NumberInput size="sm" accessibilityLabel="Attempts" min={0} max={10} defaultValue={2} />
      </Section>
      <Section title="Disabled">
        <NumberInput disabled accessibilityLabel="Disabled quantity" defaultValue={3} />
      </Section>
    </>
  ),
};

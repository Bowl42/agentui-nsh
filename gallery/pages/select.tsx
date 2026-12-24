// Gallery states for the select port; samples are fictional.
import { Select } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const items = [
  { value: "acme", title: "acme" },
  { value: "example", title: "example.com" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "select",
  title: "Select",
  group: "ui",
  render: () => (
    <Section title="Sizes and states">
      <Select testID="select" items={items} accessibilityLabel="Project" placeholder="Choose a project" />
      <Select items={items} size="sm" defaultValue="acme" accessibilityLabel="Small project" />
      <Select items={items} disabled accessibilityLabel="Disabled project" />
      <Select items={items} invalid accessibilityLabel="Required project" />
    </Section>
  ),
};

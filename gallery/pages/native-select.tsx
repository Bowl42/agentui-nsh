// Gallery states for the native-select port; samples are fictional.
import { signal } from "nsh";
import { NativeSelect } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "native-select",
  title: "Native Select",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Native selector">
          <NativeSelect items={items} accessibilityLabel="Project" placeholder="Choose a project" />
          <NativeSelect items={items} size="sm" defaultValue="acme" accessibilityLabel="Small project" />
          <NativeSelect items={items} disabled accessibilityLabel="Disabled project" />
          <NativeSelect items={items} invalid accessibilityLabel="Required project" />
        </Section>
      </>
    );
  },
};

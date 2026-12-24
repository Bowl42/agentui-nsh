// Gallery states for the combobox port; samples are fictional.
// The popup and inline presentations are the TSX library's (port-only: agentui composes them from
// its parts, a trigger Button with a search row in the popup, a list in the page); they keep the
// TSX Combobox.
import { signal } from "nsh";
import { Combobox, Text, Button } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "combobox",
  title: "Combobox",
  group: "ui",
  render: () => {
    const value = signal("");
    const composed = signal(false);

    return (
      <>
        <Section title="Search and choose">
          <Combobox
            testID="combo"
            inputTestID="combo-input"
            items={items}
            accessibilityLabel="Project"
            placeholder="Search projects"
            empty="No results found"
            cleanable
            onChange={(e) => value.set(e.value.join(", "))}
          />
          <Text>{`Selected: ${value()}`}</Text>
        </Section>
        <Button onPress={() => composed.set(!composed())}>Composed variants</Button>
        <If when={composed()}>
          <Section title="Separate search and selected chips">
            <Combobox
              presentation="popup"
              items={items}
              defaultValue={["acme"]}
              accessibilityLabel="Choose project"
              searchLabel="Search choices"
            />
            <Combobox
              multiple
              items={items}
              defaultValue={["acme"]}
              accessibilityLabel="Projects"
              placeholder="Add project"
            />
            <Combobox
              presentation="inline"
              multiple
              indicator="checkbox"
              items={items}
              defaultValue={["acme"]}
              accessibilityLabel="Inline projects"
            />
          </Section>
        </If>
        <Section title="States">
          <Combobox items={items} disabled accessibilityLabel="Disabled project" placeholder="Unavailable" />
          <Combobox items={items} invalid accessibilityLabel="Invalid project" />
          <Combobox items={[]} accessibilityLabel="Empty project list" placeholder="No projects" />
        </Section>
      </>
    );
  },
};

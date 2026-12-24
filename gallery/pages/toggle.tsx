// Gallery states for the toggle port; samples are fictional.
import { signal } from "nsh";
import { Toggle, Text, Icon } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "toggle",
  title: "Toggle",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Variants and sizes">
          <Row>
            <Toggle testID="toggle" pressed={checked()} onPressedChange={(e) => checked.set(e.pressed)}>
              Bold
            </Toggle>
            <Toggle variant="outline">Italic</Toggle>
            <Toggle size="sm">Small</Toggle>
            <Toggle size="lg">Large</Toggle>
            <Toggle disabled>Disabled</Toggle>
            <Toggle pressed>Pressed</Toggle>
          </Row>
          <Row>
            <Toggle accessibilityLabel="Bookmark" defaultPressed>
              <Icon name="Bookmark02" />
            </Toggle>
            <Toggle variant="outline">
              <Icon name="Bookmark02" />
              Bookmark
            </Toggle>
          </Row>
          <Text>{`Pressed: ${checked()}`}</Text>
        </Section>
      </>
    );
  },
};

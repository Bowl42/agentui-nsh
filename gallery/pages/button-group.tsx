// Gallery states for the button-group port; samples are fictional.
import { signal } from "nsh";
import { ButtonGroup, ButtonGroupText, ButtonGroupSeparator, Button, Input } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "button-group",
  title: "Button Group",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Actions">
          <ButtonGroup accessibilityLabel="History">
            <Button variant="outline">Previous</Button>
            <Button variant="outline">Next</Button>
          </ButtonGroup>
        </Section>
        <Section title="With text">
          <ButtonGroup>
            <ButtonGroupText>https://</ButtonGroupText>
            <Input accessibilityLabel="Domain" placeholder="example.com" />
            <Button>Open</Button>
          </ButtonGroup>
        </Section>
        <Section title="Vertical">
          <ButtonGroup orientation="vertical">
            <Button variant="outline">First</Button>
            <ButtonGroupSeparator orientation="horizontal" />
            <Button variant="outline">Last</Button>
          </ButtonGroup>
        </Section>
      </>
    );
  },
};

// Gallery states for the input-group port; samples are fictional.
// agentui's idiom: the group's look follows its control (`disabled`, `invalid` on the input) and
// its add-ons (block add-ons stack it); borders, `font-mono` and `type=\"password\"` are classes and
// attributes (the TSX library's `multiline`, `bordered`, `mono`, `masked` are not agentui's).
import { signal } from "nsh";
import {
  InputGroup,
  InputGroupInput,
  InputGroupTextarea,
  InputGroupAddon,
  InputGroupText,
  InputGroupButton,
  Icon,
  Kbd,
} from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "input-group",
  title: "Input Group",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Inline addons">
          <InputGroup>
            <InputGroupAddon>
              <Icon name="Search01" tone="muted" />
            </InputGroupAddon>
            <InputGroupInput accessibilityLabel="Search" placeholder="Search" />
            <InputGroupAddon align="inline-end">
              <Kbd>Command K</Kbd>
            </InputGroupAddon>
          </InputGroup>
        </Section>
        <Section title="States">
          <InputGroup>
            <InputGroupInput invalid accessibilityLabel="Invalid domain" defaultValue="acme" />
          </InputGroup>
          <InputGroup>
            <InputGroupInput disabled accessibilityLabel="Disabled domain" placeholder="Unavailable" />
          </InputGroup>
          <InputGroup size="lg">
            <InputGroupInput accessibilityLabel="Large domain" placeholder="example.com" />
          </InputGroup>
        </Section>
        <Section title="Text addons">
          <InputGroup>
            <InputGroupAddon>
              <InputGroupText>https://</InputGroupText>
            </InputGroupAddon>
            <InputGroupInput accessibilityLabel="Website" placeholder="example.com" />
            <InputGroupAddon align="inline-end">
              <InputGroupText>.com</InputGroupText>
            </InputGroupAddon>
          </InputGroup>
          <InputGroup>
            <InputGroupInput accessibilityLabel="API key" type="password" />
            <InputGroupAddon align="inline-end">
              <Icon name="Search01" />
            </InputGroupAddon>
          </InputGroup>
        </Section>
        <Section title="Code editor">
          <InputGroup>
            <InputGroupAddon align="block-start">
              <InputGroupText>input.json</InputGroupText>
              <InputGroupButton>Copy</InputGroupButton>
            </InputGroupAddon>
            <InputGroupTextarea accessibilityLabel="Tool input" defaultValue={'{ "query": "open items" }'} />
            <InputGroupAddon align="block-end">
              <InputGroupText>Line 1, Column 1 · JSON</InputGroupText>
            </InputGroupAddon>
          </InputGroup>
        </Section>
        <Section title="Composer">
          <InputGroup>
            <InputGroupTextarea accessibilityLabel="Message" placeholder="Write a message" />
            <InputGroupAddon align="block-end">
              <InputGroupText>Plain text</InputGroupText>
              <InputGroupButton>Send</InputGroupButton>
            </InputGroupAddon>
          </InputGroup>
        </Section>
      </>
    );
  },
};

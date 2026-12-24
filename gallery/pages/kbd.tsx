// Keycap variants, grouped shortcuts, icon hints, and input adornments.
import { Kbd, KbdGroup, InputGroup, InputGroupInput, InputGroupAddon, Icon, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "kbd",
  title: "Kbd",
  group: "ui",
  render: () => (
    <>
      <Section title="Basic">
        <Row>
          <Kbd>Ctrl</Kbd>
          <Kbd>⌘K</Kbd>
          <Kbd>Ctrl + B</Kbd>
        </Row>
      </Section>
      <Section title="Shortcut">
        <KbdGroup>
          <Kbd>Ctrl</Kbd>
          <Kbd>Shift</Kbd>
          <Kbd>P</Kbd>
        </KbdGroup>
      </Section>
      <Section title="Arrows and icons">
        <Row>
          <Kbd>↑</Kbd>
          <Kbd>↓</Kbd>
          <Kbd>←</Kbd>
          <Kbd>→</Kbd>
          <Kbd>
            <Icon name="ArrowLeft01" size="xs" tone="muted" />
            Left
          </Kbd>
          <Kbd>
            Right
            <Icon name="ArrowRight01" size="xs" tone="muted" />
          </Kbd>
        </Row>
      </Section>
      <Section title="Sample">
        <Kbd>
          <Text size="xs" tone="muted" weight="medium" mono>
            File
          </Text>
        </Kbd>
      </Section>
      <Section title="Input hint">
        <InputGroup>
          <InputGroupInput accessibilityLabel="Message" />
          <InputGroupAddon align="inline-end">
            <Kbd>⏎</Kbd>
          </InputGroupAddon>
        </InputGroup>
      </Section>
    </>
  ),
};

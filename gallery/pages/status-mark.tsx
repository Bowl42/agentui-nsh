// Shows agentui status shapes in color and grey, including a busy mark and row naming.
import { StatusMark, type StatusTone } from "agentui-nsh";
import { Item, ItemContent, ItemTitle } from "agentui-nsh/ui";
import { Row, Section, type Page } from "../page";
const tones: StatusTone[] = ["neutral", "info", "success", "warning", "destructive"];
export const page: Page = {
  id: "status-mark",
  title: "Status mark",
  group: "components",
  render: () => (
    <>
      <Section title="Shapes and colors">
        <Row>
          {tones.map((tone) => (
            <StatusMark tone={tone} label={tone} />
          ))}
        </Row>
      </Section>
      <Section title="Grey">
        <Row>
          {tones.map((tone) => (
            <StatusMark tone={tone} label={`Grey ${tone}`} grey />
          ))}
        </Row>
      </Section>
      <Section title="Busy">
        <StatusMark testID="status-mark:busy" busy label="Running" />
      </Section>
      <Section title="In a row">
        <Item onPress={() => {}} label="acme Connected">
          <ItemContent>
            <ItemTitle>acme</ItemTitle>
          </ItemContent>
          <StatusMark tone="success" label="Connected" />
        </Item>
      </Section>
    </>
  ),
};

// Gallery states for the separator port; samples are fictional.
import { signal } from "nsh";
import { Separator, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "separator",
  title: "Separator",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="Horizontal">
          <Text>Before</Text>
          <Separator />
          <Text>After</Text>
        </Section>
        <Section title="Vertical">
          <Row>
            <Text>Left</Text>
            <Separator orientation="vertical" />
            <Text>Right</Text>
          </Row>
        </Section>
      </>
    );
  },
};

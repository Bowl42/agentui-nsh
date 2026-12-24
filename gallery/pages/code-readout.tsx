// Exercises the code-readout wrapper with agentui-inspired variants and sample states.
import { CodeReadout } from "agentui-nsh";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "code-readout",
  title: "Code readout",
  group: "components",
  render: () => (
    <>
      <Section title="Default grouping">
        <CodeReadout value="ABCD1234" label="Example code" />
      </Section>
      <Section title="Custom groups">
        <CodeReadout value="123456789" group={3} />
        <CodeReadout value="ABC123" group={0} />
      </Section>
      <Section title="Existing separators">
        <CodeReadout value="ABCD-1234" />
      </Section>
    </>
  ),
};

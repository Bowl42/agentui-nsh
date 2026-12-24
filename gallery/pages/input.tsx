// Gallery states for the input port; samples are fictional.
import { signal } from "nsh";
import { Input } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "input",
  title: "Input",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="Sizes and states">
          <Input accessibilityLabel="Project" placeholder="Project name" />
          <Input size="sm" accessibilityLabel="Search" placeholder="Search" />
          <Input invalid accessibilityLabel="Invalid email" defaultValue="acme" />
          <Input disabled accessibilityLabel="Disabled" placeholder="Unavailable" />
          <Input readOnly accessibilityLabel="Read only" value="example.com" />
        </Section>
      </>
    );
  },
};

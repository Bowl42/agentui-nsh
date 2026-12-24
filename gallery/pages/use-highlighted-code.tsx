// Gallery states for use-highlighted-code, using made-up sample content.
import { CodeBlock } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
export const page: Page = {
  id: "use-highlighted-code",
  title: "Highlighted code",
  group: "ui",
  render: () => (
    <>
      <Section title="Native highlighting">
        <CodeBlock language="rust" value={'fn main() {\n    let name = "acme";\n    println!("{}", name);\n}'} />
      </Section>
      <Section title="Unknown language stays readable">
        <CodeBlock language="unknown-example" value="sample input -> sample output" />
      </Section>
    </>
  ),
};

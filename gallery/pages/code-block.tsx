// Gallery states for code-block, using made-up sample content.
import { CodeBlock, Toggle } from "agentui-nsh/ui";
import { signal, View } from "nsh";
import { Section, type Page } from "../page";
const narrowClass = "w-80 max-w-full";
const code = Array.from({ length: 20 }, (_, i) => `console.log("sample ${i + 1}");`).join("\n");
export const page: Page = {
  id: "code-block",
  title: "Code block",
  group: "ui",
  render: () => {
    const wrap = signal(false);
    return (
      <>
        <Section title="Folded">
          <CodeBlock value={code} language="typescript" lines={4} />
        </Section>
        <Section title="Open, wrapped">
          <CodeBlock value={code} language="typescript" wrap defaultOpen />
        </Section>
        <Section title="Wrapped gutters and visual-line folding">
          <View class={narrowClass}>
            <CodeBlock
              renderer="lines"
              labels={{ more: "Expand code rows", less: "Collapse code rows" }}
              value={code.replaceAll("console.log(", "console.log(/* sample output */ ")}
              wrap
              lineNumbers
              title="Selectable code rows"
            />
          </View>
        </Section>
        <Section title="Failed output">
          <CodeBlock value="The sample command failed. Try again." variant="destructive" title="Command output" />
        </Section>
        <Section title="Compact output and header actions">
          <CodeBlock
            size="sm"
            title="Build output"
            value="Build completed."
            copyLabels={{ copy: "Copy output", copied: "Output copied" }}
          />
          <CodeBlock
            title="example.ts"
            value={code.split("\n").slice(0, 3).join("\n")}
            wrap={wrap()}
            actions={
              <Toggle size="sm" pressed={wrap()} onPressedChange={(e) => wrap.set(e.pressed)}>
                Wrap
              </Toggle>
            }
          />
        </Section>
      </>
    );
  },
};

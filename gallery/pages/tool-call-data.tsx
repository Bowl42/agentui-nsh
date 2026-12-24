// Shows tool objects, original JSON, nested JSON strings and long terminal/text values.
import { View, signal } from "nsh";
import { ToolCallData } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { column: "w-full max-w-160 gap-6" };
const input =
  '{"message":"Inspect the example.\\nKeep both lines.","timeout":120,"wait":true,"context":{"path":"src/app.tsx"},"empty":"","error":null,"usage":"{\\"input\\":12}"}';
function Examples() {
  const raw = signal(false);
  return (
    <View class={classes.column}>
      <Section title="Object fields and controlled raw JSON">
        <ToolCallData
          testID="tool-input"
          title="Input"
          value={input}
          raw={raw()}
          onRawChange={raw.set}
          note="Example data"
        />
        <Text>{`Raw mode: ${raw()}`}</Text>
      </Section>
      <Section title="Long field">
        <ToolCallData
          title="Long value"
          value={{ prompt: Array.from({ length: 30 }, (_, i) => `Example line ${i + 1}`).join("\n") }}
          labels={{
            raw: "View original JSON",
            copy: "Copy long value",
            clamp: { more: "Read full value", less: "Fold value" },
          }}
        />
      </Section>
      <Section title="Array">
        <ToolCallData title="Array output" value={[{ id: 1 }, { id: 2 }]} labels={{ copy: "Copy array" }} />
      </Section>
      <Section title="Terminal text">
        <ToolCallData
          title="Terminal output"
          language="ansi"
          value={Array.from({ length: 20 }, (_, i) => `\u001b[32mTest ${i + 1} passed\u001b[0m`).join("\n")}
          labels={{ copy: "Copy terminal" }}
        />
      </Section>
      <Section title="Empty object and primitive">
        <ToolCallData value={{}} title="Empty object" labels={{ copy: "Copy empty object" }} />
        <ToolCallData value={false} title="Boolean" labels={{ copy: "Copy boolean" }} />
      </Section>
    </View>
  );
}
export const page: Page = { id: "tool-call-data", title: "Tool call data", group: "components", render: Examples };

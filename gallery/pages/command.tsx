// Gallery states for the command pattern; sample data only.
import { signal, View } from "nsh";
import { Button, Text, Command } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
function Demo() {
  const selected = signal("Nothing selected");
  return (
    <View class="gap-6">
      <Section title="Search and choose">
        <Command
          testID="command"
          class="w-96"
          onSelect={(e) => selected.set(e.id)}
          items={[
            { id: "copy", label: "Copy", group: "Actions", shortcut: "mod+c" },
            { id: "rename", label: "Rename", group: "Actions" },
            { id: "delete", label: "Delete", disabled: true, group: "Actions" },
          ]}
        />
        <Text testID="result">{selected()}</Text>
      </Section>
      <Section title="Loading">
        <Command loading items={[]} />
      </Section>
      <Section title="Empty">
        <Command items={[]} />
      </Section>
    </View>
  );
}
export const page: Page = { id: "command", title: "Command", group: "ui", render: () => <Demo /> };

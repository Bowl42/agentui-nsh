// Composer choices over native Command; fictional modes cover descriptions and disabled choices.
import { signal, View, type ViewRef } from "nsh";
import { ComposerSelect, ComposerModePicker, ComposerOptionButton } from "agentui-nsh";
import { Text, Input } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const modes = [
  { value: "ask", label: "Ask", description: "Answers questions." },
  { value: "plan", label: "Plan", description: "Plans the work." },
  { value: "full", label: "Full access", tone: "destructive" as const },
  { value: "disabled", label: "Unavailable", disabled: true },
];
function Demo() {
  const value = signal("ask");
  let boundary: ViewRef | undefined;
  return (
    <Section title="Controlled choice, search and modes">
      <ComposerSelect testID="picker" title="Mode" items={modes} value={value()} onValueChange={value.set} />
      <Text testID="chosen">{value()}</Text>
      <ComposerSelect title="Search modes" items={modes} value={value()} searchFrom={0} onValueChange={value.set} />
      <ComposerModePicker
        modes={modes}
        value="full"
        footer={
          <Text size="xs" tone="muted">
            Applies to this conversation only.
          </Text>
        }
      />
      <ComposerOptionButton chevron>Environment</ComposerOptionButton>
      <ComposerSelect title="Disabled mode" items={modes} disabled />
      <View
        ref={(ref) => {
          boundary = ref;
        }}
        class="p-3 gap-3 bg-muted rounded-(--radius-lg)"
      >
        <Input accessibilityLabel="Example composer message" placeholder="Message" />
        <View class="flex-row">
          <ComposerSelect
            boundary={() => boundary}
            title="Clear of composer"
            items={modes}
            value={value()}
            onValueChange={value.set}
          />
        </View>
      </View>
    </Section>
  );
}
export const page: Page = { id: "composer-select", title: "Composer Select", group: "components", render: Demo };

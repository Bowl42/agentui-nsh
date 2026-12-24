// Native picker rows placed above a toolbar to measure trigger anchoring.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerSelect, ComposerModePicker } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
mount(() => {
  const value = signal("ask");
  const learned = signal(0);
  return (
    <Window id="main" title="Picker layout">
      <View class="flex-1 justify-end p-4 gap-4">
        <Text>{`Learned: ${learned()}`}</Text>
        <ComposerModePicker
          testID="footer-choice"
          title="Permissions"
          value="ask"
          modes={[
            { value: "ask", label: "Ask first" },
            { value: "plan", label: "Plan" },
          ]}
          footer={
            <View testID="footer">
              <Text size="xs" tone="muted">
                Applies to this conversation only
              </Text>
              <Button variant="link" size="xs" onPress={() => learned.set(learned() + 1)}>
                Learn more
              </Button>
            </View>
          }
        />
        <ComposerSelect
          testID="long-choice"
          title="Long modes"
          value="mode-0"
          onValueChange={value.set}
          items={Array.from({ length: 31 }, (_, i) => ({ value: `mode-${i}`, label: `Mode ${i}` }))}
        />
        <Text>{`Chosen: ${value()}`}</Text>
        <ComposerSelect
          testID="layout-choice"
          title="Mode"
          value={value()}
          onValueChange={value.set}
          items={[
            { value: "ask", label: "Ask", description: "Answers questions." },
            { value: "plan", label: "Plan", description: "Plans the work." },
          ]}
        />
      </View>
    </Window>
  );
});

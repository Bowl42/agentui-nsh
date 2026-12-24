// Toolbar choices and actions share compact metrics; risky modes retain their tone.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerSelect, ComposerModePicker, ComposerOptionButton } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal("full"),
    mode = signal("agent"),
    count = signal(0);
  return (
    <Window id="main" title="Select details">
      <View class="p-4 gap-4">
        <ComposerModePicker
          testID="permissions"
          value={value()}
          onValueChange={value.set}
          modes={[
            { value: "ask", label: "Ask first", description: "Ask before running a command", icon: "Settings01" },
            {
              value: "full",
              label: "Full access",
              description: "Run without asking",
              icon: "Settings01",
              tone: "destructive",
            },
          ]}
        />
        <View class="flex-row gap-2">
          <ComposerSelect
            testID="mode"
            value={mode()}
            onValueChange={mode.set}
            title="Mode"
            items={[
              { value: "agent", label: "Agent" },
              ...Array.from({ length: 12 }, (_, i) => ({ value: "mode-" + i, label: "Mode " + i })),
            ]}
          />
          <ComposerOptionButton testID="option" chevron onPress={() => count.set(count() + 1)}>
            Environment
          </ComposerOptionButton>
        </View>
        <Text testID="destructive-probe" tone="destructive">
          Danger color
        </Text>
        <Text>{`Chosen ${value()}`}</Text>
        <Text>{`Actions ${count()}`}</Text>
      </View>
    </Window>
  );
});

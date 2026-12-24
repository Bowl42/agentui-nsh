// Mode items stay data-driven on a wide touch-first screen.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerModePicker } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const mode = signal("ask");
  return (
    <Window id="main" title="Tablet modes">
      <View class="p-4">
        <ComposerModePicker
          testID="mode"
          modes={[
            { value: "ask", label: "Ask first" },
            { value: "autonomous", label: "Autonomous" },
          ]}
          value={mode()}
          onValueChange={mode.set}
        />
        <Text>{"Chosen " + mode()}</Text>
      </View>
    </Window>
  );
});

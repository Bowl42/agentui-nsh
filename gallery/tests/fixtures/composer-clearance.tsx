// A native picker remains inside a composer while its selected value changes.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerSelect, type ComposerValue } from "agentui-nsh";
mount(() => {
  const value = signal<ComposerValue>(["A retained draft"]),
    mode = signal("agent");
  return (
    <Window id="main" title="Composer clearance">
      <View class="flex-1 justify-end p-4">
        <Composer
          onSubmit={() => {}}
          value={value()}
          onValueChange={value.set}
          oneLine={false}
          tools={
            <ComposerSelect
              testID="mode"
              title="Mode"
              value={mode()}
              onValueChange={mode.set}
              items={[
                { value: "agent", label: "Agent" },
                { value: "plan", label: "Plan" },
              ]}
            />
          }
        />
      </View>
    </Window>
  );
});

// agentui's composition: the picker in a composer's toolbar, its popup clear of the composer's frame.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerSelect, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal("agent");
  const draft = signal<ComposerValue>([]);
  return (
    <Window id="main" title="Composer clearance">
      <View class="flex-1 justify-end p-8 gap-4">
        <Text>{`Chosen: ${value()}`}</Text>
        <Composer
          onSubmit={() => {}}
          value={draft()}
          onValueChange={draft.set}
          oneLine={false}
          placeholder="Message"
          tools={
            <ComposerSelect
              title="Mode"
              testID="boundary-choice"
              value={value()}
              onValueChange={value.set}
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

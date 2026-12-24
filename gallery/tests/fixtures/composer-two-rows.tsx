// Real model and context controls remain in the second row while the idle microphone yields to Send.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ModelPicker, UsageMeter, type ComposerValue } from "agentui-nsh";
import { Button, IconButton, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]);
  return (
    <Window id="main" title="Two rows">
      <View class="p-4 gap-4">
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => value.set([])}
          voice={<IconButton icon="Mic01" label="Voice input" onPress={() => {}} />}
          pinned={
            <>
              <ModelPicker
                showGroup
                groups={[{ id: "acme", label: "Acme", models: [{ id: "atlas", label: "Atlas" }] }]}
                value="atlas"
                onValueChange={() => {}}
              />
              <UsageMeter label="Context" value={38} valueText="38%">
                <Text size="xs" tone="muted">
                  38%
                </Text>
              </UsageMeter>
            </>
          }
        />
        <Button>Outside</Button>
      </View>
    </Window>
  );
});

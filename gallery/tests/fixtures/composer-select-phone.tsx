// Shared touch picker scenarios; callbacks stay in the application.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerSelect, ComposerModePicker } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
mount(() => {
  const value = signal("ask");
  const more = signal(0);
  const hiddenOpen = signal(false);
  const modes = [
    { value: "ask", label: "Ask first" },
    { value: "plan", label: "Plan" },
  ];
  return (
    <Window id="main" title="Touch picker">
      <View class="flex-1 bg-background p-4 gap-4">
        <ComposerSelect testID="phone-picker" title="Mode" items={modes} value={value()} onValueChange={value.set} />
        <ComposerModePicker
          testID="labels-picker"
          modes={modes}
          value={value()}
          onValueChange={value.set}
          title="Access choices"
          label={(name) => `Access: ${name}`}
          doneLabel="Finish"
          footer={
            <View testID="picker-footer">
              <Text size="xs" tone="muted">
                Applies to this conversation only
              </Text>
              <Button variant="link" onPress={() => more.set(more() + 1)}>
                Learn more
              </Button>
            </View>
          }
        />
        <ComposerSelect
          testID="hidden-picker"
          title="Hidden mode"
          class="hidden"
          items={modes}
          value={value()}
          onValueChange={value.set}
          open={hiddenOpen()}
          onOpenChange={(open) => hiddenOpen.set(open)}
        />
        <Button testID="open-hidden" onPress={() => hiddenOpen.set(true)}>
          Open hidden picker
        </Button>
        <Text>{`Chosen: ${value()}`}</Text>
        <Text>{`Learned: ${more()}`}</Text>
      </View>
    </Window>
  );
});

// Controlled breakdown and row actions with caller-owned compact state.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { UsageMeterBreakdown } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const opened = signal(false),
    compacted = signal(false),
    automatic = signal(true),
    actions = signal(0);
  return (
    <Window id="main" title="Usage actions">
      <View class="p-4 gap-4">
        <UsageMeterBreakdown
          testID="controlled"
          label="Tokens"
          value={compacted() ? 6 : 31}
          valueText={compacted() ? "12k of 200k" : "62k of 200k"}
          open={opened()}
          onOpenChange={opened.set}
          rows={[{ label: "Messages", value: "62k" }]}
          footer={
            <Button
              onPress={() => {
                compacted.set(true);
                opened.set(false);
              }}
            >
              Compact
            </Button>
          }
        />
        <UsageMeterBreakdown
          testID="actions"
          label="Context"
          value={31}
          valueText="31%"
          rows={[{ label: "Messages", value: "20k" }]}
          actions={[
            { label: "Compact automatically", checked: automatic(), onCheckedChange: automatic.set },
            { label: "Compact older messages", shortcut: "/compact", onClick: () => actions.set(actions() + 1) },
            { label: "Retry", disabled: true },
          ]}
        />
        <Text>{`Actions: ${actions()}`}</Text>
      </View>
    </Window>
  );
});

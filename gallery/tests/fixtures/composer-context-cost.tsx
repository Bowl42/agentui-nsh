// A caller-owned context meter sits before the flexible Send column.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, UsageMeterBreakdown, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>(["Check the release"]);
  const compacted = signal(false);
  return (
    <Window id="main" title="Composer context cost">
      <View class="flex-1 p-8 justify-end gap-4">
        <Text>{compacted() ? "Compacted" : "Context ready"}</Text>
        <Button testID="outside-context">Outside</Button>
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          tools={
            <UsageMeterBreakdown
              testID="context"
              label="Context"
              value={40}
              valueText="40%"
              actions={[{ label: "Compact now", onClick: () => compacted.set(true) }]}
            />
          }
        />
      </View>
    </Window>
  );
});

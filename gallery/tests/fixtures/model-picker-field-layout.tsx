// Adjacent form controls share the exported Select field treatment.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker } from "agentui-nsh";
import { Select, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<string | null>(null),
    unset = signal(0);
  return (
    <Window id="main" title="Model field">
      <View class="p-4 gap-4">
        <Select
          testID="language"
          value="en"
          accessibilityLabel="Reply language"
          items={[{ value: "en", title: "English" }]}
        />
        <ModelPicker
          testID="field"
          field
          value={value()}
          onValueChange={value.set}
          searchFrom={0}
          groups={[
            {
              id: "acme",
              label: "Acme",
              models: [
                { id: "large", label: "Large" },
                { id: "small", label: "Small" },
              ],
            },
            { id: "local", label: "Local", models: [{ id: "fast", label: "Fast" }] },
          ]}
          unset={{
            label: "Auto",
            detail: "Large",
            onSelect: () => {
              value.set(null);
              unset.set(unset() + 1);
            },
          }}
        />
        <Text>{`Value: ${value() ?? "auto"}`}</Text>
        <Text>{`Unset: ${unset()}`}</Text>
      </View>
    </Window>
  );
});

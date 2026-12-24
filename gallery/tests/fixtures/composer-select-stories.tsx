// Isolates controlled native picker state and the search threshold.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerSelect } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const items = [
  { value: "ask", label: "Ask" },
  { value: "plan", label: "Plan" },
];
mount(() => {
  const value = signal("ask");
  const changes = signal(0);
  return (
    <Window id="main" title="Picker stories">
      <View class="gap-4 p-4">
        <ComposerSelect
          testID="choice"
          title="Mode"
          items={items}
          value={value()}
          searchFrom={2}
          onValueChange={(next) => {
            value.set(next);
            changes.set(changes() + 1);
          }}
        />
        <ComposerSelect
          testID="searchable"
          title="Search mode"
          items={[...items, { value: "edit", label: "Edit" }]}
          searchFrom={2}
          labels={{ search: "Find mode" }}
        />
        <Text>{`Changes: ${changes()}`}</Text>
        <Text>{`Chosen: ${value()}`}</Text>
      </View>
    </Window>
  );
});

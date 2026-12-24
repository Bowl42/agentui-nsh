// Field effort ownership and Auto use the same real model picker as the toolbar.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker, type ModelGroup } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = {
  here: "Effort here",
  elsewhere: "Effort elsewhere",
  auto: "Auto",
  search: "Search always",
  title: "Field model",
  chosen: "Chosen: ",
  resets: "Reset calls: ",
};
const groups: ModelGroup[] = [
  {
    id: "acme",
    label: "acme",
    models: [
      {
        id: "large",
        label: "Large",
        efforts: [
          { value: "low", label: "Low" },
          { value: "medium", label: "Medium" },
          { value: "high", label: "High" },
        ],
        defaultEffort: "medium",
      },
      {
        id: "small",
        label: "Small",
        efforts: [
          { value: "low", label: "Low" },
          { value: "medium", label: "Medium" },
        ],
        defaultEffort: "medium",
      },
    ],
  },
];
mount(() => {
  const model = signal<string | null>("large"),
    effort = signal("high"),
    here = signal(false),
    search = signal(10),
    changes = signal(0);
  return (
    <Window id="main" title={labels.title}>
      <View class="p-4 gap-3">
        <ModelPicker
          testID="picker"
          groups={groups}
          value={model()}
          field
          effort={effort()}
          searchFrom={search()}
          onEffortChange={
            here()
              ? (next) => {
                  effort.set(next);
                  changes.set(changes() + 1);
                }
              : undefined
          }
          onValueChange={(next) => {
            model.set(next);
            effort.set(groups[0]!.models.find((m) => m.id === next)?.defaultEffort ?? "");
          }}
          unset={{ label: labels.auto, onSelect: () => model.set(null) }}
        />
        <Button onPress={() => here.set(true)}>{labels.here}</Button>
        <Button onPress={() => here.set(false)}>{labels.elsewhere}</Button>
        <Button onPress={() => model.set(null)}>{labels.auto}</Button>
        <Button onPress={() => search.set(0)}>{labels.search}</Button>
        <Text>{labels.chosen + model()}</Text>
        <Text>{labels.resets + changes()}</Text>
      </View>
    </Window>
  );
});

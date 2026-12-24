// Native picker navigation across small and searchable model sets.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker, type ModelGroup } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const steps = ["Off", "Low", "Medium", "High", "Max"].map((label) => ({ value: label.toLowerCase(), label }));
mount(() => {
  const mode = signal("single"),
    value = signal<string | null>("alpha"),
    effort = signal("high"),
    events = signal("");
  const groups = (): ModelGroup[] => [
    {
      id: "acme",
      label: "Acme",
      models: [
        { id: "alpha", label: "Alpha", detail: "400k", efforts: steps, defaultEffort: "medium" },
        { id: "beta", label: "Beta", detail: "200k", efforts: steps.slice(1, 4), defaultEffort: "medium" },
        { id: "beta-lite", label: "Beta lite", detail: "100k" },
        { id: "gamma", label: "Gamma", detail: "64k" },
      ],
    },
    ...(mode() === "single"
      ? []
      : [{ id: "local", label: "Local", models: [{ id: "local-beta", label: "Local Beta", detail: "32k" }] }]),
  ];
  return (
    <Window id="main" title="Picker navigation">
      <View class="p-4 gap-4">
        <View class="flex-row gap-2">
          <Button onPress={() => mode.set("flat")}>Few</Button>
          <Button onPress={() => mode.set("many")}>Many</Button>
          <Button onPress={() => mode.set("loading")}>Loading</Button>
        </View>
        <ModelPicker
          testID="picker"
          showGroupIcon
          groups={groups()}
          value={value()}
          effort={effort()}
          searchFrom={mode() === "flat" ? 10 : 0}
          loading={mode() === "loading"}
          onManage={() => {}}
          onValueChange={(id) => {
            value.set(id);
            events.set("model:" + id);
          }}
          onEffortChange={(v) => {
            effort.set(v);
            events.set("effort:" + v);
          }}
        />
        <Text testID="events">{events()}</Text>
      </View>
    </Window>
  );
});

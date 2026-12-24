// All thinking levels, restricted levels, toggle and explicit fallback warning.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { EffortSlider, ModelPicker } from "agentui-nsh";
const all = ["off", "minimal", "low", "medium", "high", "max"].map((value) => ({
  value,
  label: value[0]!.toUpperCase() + value.slice(1),
}));
mount(() => {
  const value = signal("high"),
    on = signal("on");
  return (
    <Window id="main" title="Thinking controls">
      <View class="p-4 gap-4">
        <EffortSlider efforts={all} value={value()} onValueChange={value.set} defaultValue="medium" />
        <EffortSlider efforts={all.slice(2, 5)} value="low" onValueChange={() => {}} defaultValue="medium" />
        <EffortSlider
          toggle
          efforts={[
            { value: "off", label: "Off" },
            { value: "on", label: "On" },
          ]}
          value={on()}
          onValueChange={on.set}
        />
        <EffortSlider
          efforts={all.slice(2, 5)}
          value="medium"
          defaultValue="medium"
          onValueChange={() => {}}
          warning="You picked Max; this model doesn't have it, so it uses its default."
        />
        <ModelPicker
          testID="with"
          groups={[
            {
              id: "acme",
              label: "Acme",
              models: [{ id: "large", label: "Large", efforts: all, defaultEffort: "medium" }],
            },
          ]}
          value="large"
          effort="high"
          onValueChange={() => {}}
        />
        <ModelPicker
          testID="off"
          groups={[{ id: "acme", label: "Acme", models: [{ id: "large", label: "Large", efforts: all }] }]}
          value="large"
          effort="off"
          onValueChange={() => {}}
        />
        <ModelPicker
          testID="none"
          groups={[{ id: "acme", label: "Acme", models: [{ id: "small", label: "Small" }] }]}
          value="small"
          onValueChange={() => {}}
        />
        <ModelPicker
          testID="route"
          groups={[{ id: "route", label: "Route", models: [{ id: "fast", label: "Fast", badge: "Route" }] }]}
          value="fast"
          onValueChange={() => {}}
        />
        <ModelPicker testID="unset" groups={[]} value={null} onValueChange={() => {}} />
        <ModelPicker
          testID="hidden"
          showEffort={false}
          groups={[{ id: "acme", label: "Acme", models: [{ id: "large", label: "Large", efforts: all }] }]}
          value="large"
          effort="high"
          onValueChange={() => {}}
        />
      </View>
    </Window>
  );
});

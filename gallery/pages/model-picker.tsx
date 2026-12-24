// Model states use invented models; exercises stale values, unset and failed pin persistence.
import { signal } from "nsh";
import { ModelPicker, type ModelGroup } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const groups: ModelGroup[] = [
  {
    id: "acme",
    label: "acme",
    models: [
      {
        id: "small",
        label: "Small",
        detail: "128k",
        efforts: [
          { value: "low", label: "Low" },
          { value: "high", label: "High" },
        ],
        defaultEffort: "low",
      },
      { id: "large", label: "Large", disabledReason: "Not in this plan" },
      { id: "fast", label: "Fast" },
    ],
  },
];
function Demo() {
  const value = signal<string | null>("small");
  const effort = signal("high");
  const pinned = signal(false);
  let attempts = 0;
  return (
    <Section title="Model, defaults and recovery">
      <ModelPicker
        testID="model"
        groups={groups}
        value={value()}
        onValueChange={value.set}
        effort={effort()}
        onEffortChange={effort.set}
        source="Project default"
        pinned={pinned()}
        onPinnedChange={async (next) => {
          if (++attempts === 1) throw new Error("Try again");
          pinned.set(next);
        }}
      />
      <Text testID="model-chosen">{value() ?? "auto"}</Text>
      <ModelPicker
        testID="field-model"
        field
        groups={groups}
        value={value()}
        onValueChange={value.set}
        unset={{ label: "Auto", detail: "Small", onSelect: () => value.set(null) }}
        effort="high"
      />
      <ModelPicker
        testID="stale-model"
        groups={groups}
        value="old"
        valueLabel="Previous model"
        onValueChange={value.set}
      />
      <ModelPicker groups={[]} value={null} onValueChange={value.set} />
      <ModelPicker
        groups={groups}
        value="small"
        onValueChange={value.set}
        searchFrom={0}
        error="Couldn't fetch models"
        onRetry={() => {}}
      />
      <ModelPicker groups={[]} value="old" valueLabel="Previous model" loading onValueChange={value.set} />
    </Section>
  );
}
export const page: Page = { id: "model-picker", title: "Model Picker", group: "components", render: Demo };

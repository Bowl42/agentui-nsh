// Source permission/model controls and failed-send state in the actual composer.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerModePicker, ModelPicker, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const labels = {
  error: "Could not reach the server. Your message is back in the box.",
  retry: "Retries: ",
  permissions: "Permissions",
  model: "Model",
};
mount(() => {
  const value = signal<ComposerValue>(["Run the checks"]),
    mode = signal("ask"),
    model = signal("large"),
    retries = signal(0);
  return (
    <Window id="main" title="Composer source states">
      <View class="p-4 gap-3">
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          error={labels.error}
          onRetry={() => retries.set(retries() + 1)}
          tools={
            <ComposerModePicker
              title={labels.permissions}
              modes={[
                { value: "discuss", label: "Discuss" },
                { value: "ask", label: "Ask first" },
                { value: "auto", label: "Full access", tone: "destructive" },
              ]}
              value={mode()}
              onValueChange={mode.set}
            />
          }
          pinned={
            <ModelPicker
              groups={[
                {
                  id: "acme",
                  label: "acme",
                  models: [
                    { id: "large", label: "Large", efforts: [{ value: "high", label: "High" }], defaultEffort: "high" },
                  ],
                },
              ]}
              value={model()}
              onValueChange={model.set}
              labels={{ title: labels.model }}
            />
          }
        />
        <Text>{labels.retry + retries()}</Text>
      </View>
    </Window>
  );
});

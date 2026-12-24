// Source model availability and persistence states with invented models.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const groups = [
  {
    id: "acme",
    label: "acme",
    models: [
      { id: "small", label: "Small" },
      { id: "large", label: "Large", disabledReason: "Not in this plan" },
    ],
  },
];
mount(() => {
  const mode = signal("Default"),
    value = signal("small"),
    retries = signal(0),
    changes = signal(0),
    pinned = signal(false);
  let rejectSave: (() => void) | undefined;
  let resolveSave: (() => void) | undefined;
  return (
    <Window id="main" title="Model states">
      <View class="p-4 gap-4">
        <View class="flex-row flex-wrap gap-2">
          <Each of={["Default", "ValueGone", "ValueDisabled", "NoModels", "FetchFailed", "LoadingValue"]}>
            {(name) => (
              <Button
                onPress={() => {
                  mode.set(name());
                  value.set(
                    name() === "ValueDisabled"
                      ? "large"
                      : name() === "ValueGone" || name() === "LoadingValue"
                        ? "old"
                        : "small",
                  );
                }}
              >
                {name()}
              </Button>
            )}
          </Each>
        </View>
        <ModelPicker
          testID="model-state"
          groups={mode() === "NoModels" || mode() === "LoadingValue" ? [] : groups}
          value={value()}
          valueLabel="Previous model"
          searchFrom={0}
          loading={mode() === "LoadingValue"}
          error={mode() === "FetchFailed" ? "Couldn't fetch the models" : undefined}
          onRetry={() => retries.set(retries() + 1)}
          onValueChange={(next) => {
            value.set(next);
            changes.set(changes() + 1);
          }}
          source="Project default"
          pinned={pinned()}
          onPinnedChange={(next) =>
            new Promise<void>((resolve, reject) => {
              resolveSave = () => {
                pinned.set(next);
                resolve();
              };
              rejectSave = () => reject(new Error("Example save failure"));
            })
          }
          children={
            <View class="flex-row gap-2">
              <Button onPress={() => rejectSave?.()}>Reject save</Button>
              <Button onPress={() => resolveSave?.()}>Complete save</Button>
            </View>
          }
        />
        <Text>{`Changes: ${changes()}`}</Text>
        <Text>{`Retries: ${retries()}`}</Text>
      </View>
    </Window>
  );
});

// Recent model ids coexist with a caller-owned group literally named recent.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const single = signal(false),
    chosen = signal<string | null>("large"),
    managed = signal(0);
  const primary = {
    id: "acme",
    label: "Acme",
    models: [
      { id: "large", label: "Large", detail: "128k · $1" },
      { id: "small", label: "Small", detail: "64k · $0.5" },
      { id: "fast", label: "Fast" },
    ],
  };
  return (
    <Window id="main" title="Recent models">
      <View class="p-4 gap-4">
        <Button
          onPress={() => {
            single.set(true);
            chosen.set("model-0");
          }}
        >
          One long group
        </Button>
        <ModelPicker
          testID="picker"
          value={chosen()}
          onValueChange={chosen.set}
          recent={single() ? ["model-0"] : ["small"]}
          searchFrom={0}
          groupLimit={6}
          groups={
            single()
              ? [
                  {
                    id: "local",
                    label: "Local",
                    models: Array.from({ length: 10 }, (_, i) => ({ id: `model-${i}`, label: `Model ${i}` })),
                  },
                ]
              : [
                  primary,
                  { id: "recent", label: "Recently added", models: [{ id: "new", label: "New" }] },
                  { id: "other", label: "Other", models: [{ id: "other", label: "Other model" }] },
                ]
          }
          onManage={() => managed.set(managed() + 1)}
        />
        <Text>{`Chosen: ${chosen()}`}</Text>
        <Text>{`Managed: ${managed()}`}</Text>
      </View>
    </Window>
  );
});

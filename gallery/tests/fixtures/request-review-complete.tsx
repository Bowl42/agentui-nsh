// Composes long review lists with exact callback reporting, read-only and plain modes.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentRequest, AgentRequestReview } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-2",
  controls = "flex-row gap-2";
mount(() => {
  const selected = signal<string[]>(["call-1", "call-3"]),
    count = signal(12),
    plain = signal(false),
    decided = signal(false),
    calls = signal(0),
    denied = signal(false);
  return (
    <Window id="review" title="Review complete">
      <View class={rootClass}>
        <View class={controls}>
          <Button
            onPress={() => {
              selected.set([]);
              calls.set(0);
            }}
          >
            Empty
          </Button>
          <Button onPress={() => plain.set(true)}>Plain</Button>
          <Button onPress={() => decided.set(true)}>Decide</Button>
          <Button onPress={() => count.set(32)}>More</Button>
        </View>
        <AgentRequest
          testID="request"
          title="Review tool calls"
          collapsible={false}
          decision={decided() ? { summary: "Allowed calls" } : undefined}
          defaultOpen
          actions={[
            { label: "Deny", variant: "outline", onPress: () => denied.set(true) },
            { label: "Allow", onPress: () => decided.set(true) },
          ]}
        >
          <AgentRequestReview
            label="Tool calls"
            // No `readOnly`: agentui reads an explicit `false` as editable even once decided (`readOnly ?? decided`).
            testID="list"
            items={Array.from({ length: count() }, (_, i) => ({
              id: `call-${i + 1}`,
              title: `Read step ${i + 1}`,
              disabled: i === 2,
              meta: [
                {
                  label: "Location",
                  value: i === 1 ? "~/code/app/" + "long_path_".repeat(20) : `~/code/app/src/step-${i + 1}.ts`,
                },
                { label: "Source", value: "linux-box" },
              ],
            }))}
            selected={plain() ? undefined : selected()}
            onSelectedChange={(next) => {
              selected.set(next);
              calls.set(calls() + 1);
            }}
          />
        </AgentRequest>
        <Text>{`IDs ${selected().join(",")}`}</Text>
        <Text>{`Calls ${calls()}`}</Text>
        <Text>{denied() ? "Denied" : "Waiting"}</Text>
      </View>
    </Window>
  );
});

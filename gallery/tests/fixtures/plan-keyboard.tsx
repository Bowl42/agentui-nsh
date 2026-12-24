// Wraps a single PlanCard to verify native keyboard acceptance and returned disclosure focus.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { PlanCard } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
mount(() => {
  const accepted = signal(false),
    calls = signal(0);
  return (
    <Window id="plan" title="Plan keyboard">
      <View class={rootClass}>
        <PlanCard
          testID="plan"
          meta="12:04"
          status={accepted() ? "accepted" : "proposed"}
          onAccept={() => {
            calls.set(calls() + 1);
            accepted.set(true);
          }}
          onRevise={() => {}}
        >
          {"# Update the sample\n\nReplace the shared helpers and verify their callers."}
        </PlanCard>
        <Text>{`Accepts ${calls()}`}</Text>
      </View>
    </Window>
  );
});

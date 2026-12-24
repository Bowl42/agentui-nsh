// Wraps PlanCard with source-story proposals, custom labels and rejected state.
import { mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { PlanCard } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const plan =
  "# Update the acme helpers\n\n" +
  Array.from({ length: 30 }, (_, i) => `Paragraph ${i + 1} preserves the public interface.\n\n`).join("");
function App() {
  const mode = signal("default"),
    saved = signal(0);
  return (
    <Scroll class={rootClass}>
      <Button onPress={() => mode.set("labels")}>Custom words</Button>
      <Button onPress={() => mode.set("rejected")}>Reject initially</Button>
      <Text>{`Saved ${saved()}`}</Text>
      <PlanCard
        testID="plan"
        status={mode() === "rejected" ? "rejected" : "proposed"}
        onAccept={() => {}}
        onRevise={() => {}}
        lines={4}
        labels={
          mode() === "labels"
            ? {
                title: "Suggested outline",
                accept: "Apply outline",
                revise: "Adjust outline",
                clamp: {
                  more: "Read outline",
                  less: "Fold outline",
                  lines: (n) => `${n} rows`,
                  words: (n) => `${n} terms`,
                },
              }
            : undefined
        }
        actions={<Button onPress={() => saved.set(saved() + 1)}>Save to file</Button>}
      >
        {plan}
      </PlanCard>
    </Scroll>
  );
}
mount(() => (
  <Window id="main" title="Plan stories">
    <App />
  </Window>
));

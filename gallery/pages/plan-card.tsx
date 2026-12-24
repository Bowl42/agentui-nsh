// Shows proposed, decided, read-only and labeled plans with caller-owned decisions.
import { View, signal } from "nsh";
import { PlanCard, type PlanCardStatus } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { column: "w-full max-w-160 gap-6" };
const plan =
  "# Update the example\n\nReplace the shared helpers and verify their callers.\n\n" +
  Array.from({ length: 16 }, (_, i) => `- Check example step ${i + 1}.`).join("\n");
function Examples() {
  const status = signal<PlanCardStatus>("proposed");
  const saved = signal(false);
  return (
    <View class={classes.column}>
      <Section title="Decision">
        <PlanCard
          testID="plan-decision"
          status={status()}
          meta="12:04"
          onAccept={() => status.set("accepted")}
          onRevise={() => status.set("revising")}
          actions={
            <Button variant="ghost" size="sm" onPress={() => saved.set(true)}>
              Save plan
            </Button>
          }
        >
          {plan}
        </PlanCard>
        <Text>{saved() ? "Saved" : "Not saved"}</Text>
        <Button variant="outline" size="sm" onPress={() => status.set("proposed")}>
          Reset plan
        </Button>
      </Section>
      <Section title="Rejected">
        <PlanCard status="rejected" title="Alternative plan">
          Use the existing example.
        </PlanCard>
      </Section>
      <Section title="Custom words and read-only">
        <PlanCard
          title="Review outline"
          labels={{
            copy: { copy: "Copy outline" },
            clamp: {
              more: "Read full outline",
              less: "Close outline",
              lines: (n) => `${n} rows`,
              words: (n) => `${n} terms`,
            },
          }}
          lines={4}
        >
          {plan}
        </PlanCard>
      </Section>
    </View>
  );
}
export const page: Page = { id: "plan-card", title: "Plan card", group: "components", render: Examples };

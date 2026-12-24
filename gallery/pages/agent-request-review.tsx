// Agent request review states follow the source selection and read-only stories.
import { signal, View } from "nsh";
import { AgentRequest, AgentRequestReview, type AgentRequestDecision, type AgentRequestReviewItem } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";

export const reviewItems: AgentRequestReviewItem[] = Array.from({ length: 12 }, (_, index) => ({
  id: `call-${index + 1}`,
  title:
    index === 1
      ? "Write ~/code/app/src/generated/__example_value_without_breaks_that_continues_across_the_row__.ts"
      : `Read step ${index + 1}`,
  meta: [
    { label: "Source", value: "linux-box" },
    { label: "Location", value: `~/code/app/src/step-${index + 1}.ts` },
    { value: "read" },
  ],
  disabled: index === 2,
}));
const layout = { controls: "flex-row flex-wrap gap-2", example: "gap-3 min-w-0" };
export function RequestReviewExample() {
  const selected = signal(["call-1", "call-3"]);
  const decision = signal<AgentRequestDecision | undefined>(undefined);
  const readOnly = signal(false);
  const choosing = signal(true);
  const result = signal("");
  return (
    <View class={layout.example}>
      <View class={layout.controls}>
        <Button
          variant="outline"
          onPress={() => {
            selected.set(["call-3"]);
            decision.set(undefined);
            readOnly.set(false);
            choosing.set(true);
            result.set("");
          }}
        >
          Reset review
        </Button>
        <Button variant="outline" onPress={() => readOnly.set(!readOnly())}>
          Toggle read only
        </Button>
        <Button variant="outline" onPress={() => choosing.set(!choosing())}>
          Toggle plain list
        </Button>
      </View>
      <AgentRequest
        testID="request-review"
        title="Allow 12 tool calls?"
        description="Choose those to allow for this session."
        icon="SecurityCheck"
        decision={decision()}
        actions={[
          { label: "Deny", variant: "outline", onPress: () => result.set("Denied") },
          { label: "Allow once", variant: "outline", onPress: () => result.set(`Allowed ${selected().length} once`) },
          {
            label: `Allow ${selected().length} for this session`,
            onPress: () => decision.set({ summary: `Allowed ${selected().length} tool calls for this session` }),
          },
        ]}
      >
        <AgentRequestReview
          testID="review-list"
          label="Tool calls"
          items={reviewItems}
          selected={choosing() ? selected() : undefined}
          readOnly={readOnly() ? true : undefined}
          onSelectedChange={(value) => {
            selected.set(value);
            result.set(value.join(","));
          }}
        />
      </AgentRequest>
      <Text testID="review-result">{result()}</Text>
    </View>
  );
}
export const page: Page = {
  id: "agent-request-review",
  title: "Agent request review",
  group: "components",
  render: () => (
    <Section title="Twelve calls, selection and read-only states">
      <RequestReviewExample />
    </Section>
  ),
};

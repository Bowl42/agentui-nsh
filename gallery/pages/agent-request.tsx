// Agent request cards retain compact, waiting, collapsed, notice and decision states.
import { signal, View } from "nsh";
import {
  AgentRequest,
  AgentRequestContent,
  AgentRequestError,
  AgentRequestOption,
  AgentRequestOptions,
  AgentRequestQuestion,
  type AgentRequestDecision,
} from "agentui-nsh";
import { Checkbox, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const layout = { narrow: "w-80", states: "gap-4", command: "bg-sidebar rounded-(--radius-lg) px-3 py-2" };
export function RequestExample() {
  const decision = signal<AgentRequestDecision | undefined>(undefined);
  const picked = signal(false);
  const result = signal("");
  return (
    <View class={layout.states}>
      <AgentRequest
        testID="request-compact"
        title="Working in another app"
        icon="Loading03"
        actions={[{ label: "Take over", onPress: () => result.set("Taken over") }]}
      />
      <View class={layout.narrow}>
        <AgentRequest
          testID="request-narrow"
          title="Continue in acme?"
          actions={[
            { label: "Cancel", variant: "outline", onPress: () => result.set("Cancelled") },
            { label: "Continue", onPress: () => result.set("Continued") },
          ]}
        />
      </View>
      <AgentRequest
        testID="request-approval"
        title="Allow the example command?"
        description="Review the sample command before continuing."
        icon="SecurityCheck"
        decision={decision()}
        actions={[
          {
            label: "Deny",
            variant: "outline",
            onPress: () => decision.set({ summary: "Denied example command", meta: "By you" }),
          },
          {
            label: "Allow once",
            onPress: () => decision.set({ summary: "Allowed example command", meta: "Once · by you" }),
          },
        ]}
      >
        <AgentRequestContent>
          <View class={layout.command}>
            <Text mono>echo example</Text>
          </View>
          <View class="flex-row items-center gap-2">
            <Checkbox testID="request-choice" checked={picked()} onChange={(event) => picked.set(event.checked)} />
            <Text>Remember this sample choice</Text>
          </View>
        </AgentRequestContent>
      </AgentRequest>
      <AgentRequest
        title="Waiting for permission"
        waiting={{ summary: "Example command", meta: "Waiting for you below" }}
      />
      <AgentRequest
        title="Sign in to continue"
        description="The example session expired."
        collapsible={false}
        actions={[{ label: "Sign in", onPress: () => result.set("Sign in selected") }]}
      >
        <AgentRequestError>Could not reach the server.</AgentRequestError>
      </AgentRequest>
      <AgentRequest
        title="Where should the example go?"
        decision={{ summary: "Example destination: acme", meta: "Answered" }}
        defaultOpen
      >
        <AgentRequestQuestion title="Destination" meta="Answered">
          <AgentRequestOptions>
            <AgentRequestOption chosen description="The selected example">
              acme
            </AgentRequestOption>
            <AgentRequestOption>example.com</AgentRequestOption>
          </AgentRequestOptions>
        </AgentRequestQuestion>
      </AgentRequest>
      <AgentRequest
        testID="request-labels"
        title="Custom collapse labels"
        labels={{ collapse: "Fold request", expand: "Open request" }}
        description="The app supplies these labels."
      />
      <Text>{result()}</Text>
    </View>
  );
}
export const page: Page = {
  id: "agent-request",
  title: "Agent request",
  group: "components",
  render: () => (
    <Section title="Compact requests and full cards">
      <RequestExample />
    </Section>
  ),
};

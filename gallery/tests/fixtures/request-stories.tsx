// Composes native requests with immutable decisions, a noncollapsible notice and translated controls.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentRequest, AgentRequestContent, AgentRequestError } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => (
  <Window id="request-stories" title="Request stories">
    <View class={rootClass}>
      <AgentRequest
        testID="allowed"
        title="Allow the sample command?"
        decision={{ summary: "Allowed echo acme", meta: "Once · by you" }}
        actions={[
          { label: "Allow once", onPress: () => {} },
          { label: "Deny", onPress: () => {} },
        ]}
      >
        <AgentRequestContent>
          <Text mono>echo acme</Text>
        </AgentRequestContent>
      </AgentRequest>
      <AgentRequest
        testID="denied"
        title="Allow the sample check?"
        decision={{ summary: "Denied acme check", meta: "By you" }}
      >
        <AgentRequestContent>
          <Text mono>acme check</Text>
        </AgentRequestContent>
      </AgentRequest>
      <AgentRequest
        testID="notice"
        title="Sign in to go on"
        description="The sample session expired."
        collapsible={false}
        actions={[{ label: "Sign in", onPress: () => {} }]}
      >
        <AgentRequestError>Could not reach the server.</AgentRequestError>
      </AgentRequest>
      <AgentRequest
        testID="labels"
        title="Sample permission"
        description="Custom words"
        labels={{ collapse: "Fold request", expand: "Open request" }}
      />
    </View>
  </Window>
));

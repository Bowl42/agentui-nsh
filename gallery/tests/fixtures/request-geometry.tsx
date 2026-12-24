// Composes approval and compact notices with explicit caller-owned Escape handling.
import { mount, View, signal, keymap, cleanup } from "nsh";
import { Window } from "nsh/desktop";
import { AgentRequest, AgentRequestStatus } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4",
  commandClass = "bg-sidebar rounded-(--radius-lg) px-3 h-[38px] justify-center",
  narrowClass = "w-80";
mount(() => {
  const result = signal("");
  cleanup(keymap.bind({ escape: () => result.set("deny") }));
  return (
    <Window id="geometry" title="Request geometry">
      <View class={rootClass}>
        <AgentRequest
          testID="approve"
          title="Allow the sample command?"
          description="This action cannot be undone."
          status={<AgentRequestStatus>Asked 4s ago</AgentRequestStatus>}
          actions={[
            { label: "Deny", variant: "outline", onPress: () => result.set("deny") },
            { label: "Always allow", variant: "outline", onPress: () => result.set("always") },
            { label: "Allow once", onPress: () => result.set("once") },
          ]}
        >
          <View testID="command" class={commandClass}>
            <Text mono>acme publish</Text>
          </View>
        </AgentRequest>
        <AgentRequest
          testID="compact"
          title="Working in another app"
          actions={[{ label: "Take over", onPress: () => {} }]}
        />
        <View class={narrowClass}>
          <AgentRequest
            testID="narrow"
            title="Working in another app"
            actions={[{ label: "Take over", onPress: () => {} }]}
          />
        </View>
        <AgentRequest
          testID="decided"
          title="Sample command"
          decision={{ summary: "Allowed acme publish", meta: "Once · by you" }}
        />
        <Text>{result()}</Text>
      </View>
    </Window>
  );
});

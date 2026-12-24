// Application approval actions use the request footer while Takeover stays at the conversation foot.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerTakeover, AgentRequest, AgentRequestFooter, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = {
  title: "Allow the agent to run this?",
  once: "Allow once",
  always: "Always allow",
  deny: "Deny",
  status: "Needs your approval",
};
mount(() => {
  const value = signal<ComposerValue>([]);
  return (
    <Window id="main" title="Phone approval">
      <View class="flex-1 p-4">
        <View class="flex-1" />
        <View testID="takeover">
          <ComposerTakeover
            status={labels.status}
            request={
              <AgentRequest title={labels.title} collapsible={false}>
                <Text>git push origin preview</Text>
                <AgentRequestFooter class="w-full flex-col items-stretch px-0">
                  <Button class="h-11 w-full" onPress={() => {}}>
                    {labels.once}
                  </Button>
                  <View class="w-full flex-row gap-2">
                    <Button variant="ghost" class="h-11 flex-1" onPress={() => {}}>
                      {labels.always}
                    </Button>
                    <Button variant="ghost" class="h-11 flex-1" onPress={() => {}}>
                      {labels.deny}
                    </Button>
                  </View>
                </AgentRequestFooter>
              </AgentRequest>
            }
          >
            <Composer value={value()} onValueChange={value.set} onSubmit={() => {}} />
          </ComposerTakeover>
        </View>
      </View>
    </Window>
  );
});

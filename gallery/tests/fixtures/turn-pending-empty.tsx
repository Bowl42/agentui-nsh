import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => (
  <Window id="turn-pending-empty" title="Pending empty turn">
    <View class="flex-1 bg-background p-6 gap-6">
      <View testID="empty-turn">
        <AgentTurn id="empty" status="running" parts={[]} startedAt={Date.now() - 6000} />
      </View>
      <AgentTurn
        id="said"
        status="running"
        parts={[{ type: "content", id: "said-part", content: <Text>Checking the sample project.</Text> }]}
      />
    </View>
  </Window>
));

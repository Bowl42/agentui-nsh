import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentRequest } from "agentui-nsh";
mount(() => (
  <Window id="request-shortcuts" title="Request shortcuts">
    <View class="flex-1 bg-background p-6">
      <AgentRequest
        title="Allow Shell?"
        actions={[
          { label: "Deny", variant: "outline", shortcut: "Esc", testID: "deny", onPress: () => {} },
          { label: "Allow", shortcut: "↵", testID: "allow", onPress: () => {} },
        ]}
      />
    </View>
  </Window>
));

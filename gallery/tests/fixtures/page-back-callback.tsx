import { mount, View, Storage } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppPage } from "agentui-nsh";

mount(() => (
  <Window id="main" title="Page back">
    <AgentAppPage title="Pair a device" back={{ label: "Network", onClick: () => Storage.setItem("back", "1") }}>
      <View testID="body" />
    </AgentAppPage>
  </Window>
));

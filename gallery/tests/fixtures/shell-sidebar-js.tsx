// The Rust AgentApp given a JS app's sidebar: beside the main area, and in the sheet once folded.
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppHeader } from "agentui-nsh";
import { Sidebar } from "agentui-nsh/ui";
import { mount, Text, View } from "nsh";
mount(() => (
  <Window titleBar={{ style: "hidden" }} id="shell-sidebar-js" title="Sidebar">
    <AgentApp sidebar={<Sidebar><View testID="nav"><Text>Projects</Text></View></Sidebar>}>
      <AgentAppHeader title="Main" />
    </AgentApp>
  </Window>
));

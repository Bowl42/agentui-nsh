// Shell-owned header fixture compares breadcrumb typography and frame/card surfaces.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <AgentApp titlebar sidebar={<AgentAppSidebar projects={[]} />}>
      <AgentAppHeader project={{ id: "app", path: "~/code/app" }} title="Review changes" />
    </AgentApp>
  </Window>
));

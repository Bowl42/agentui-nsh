// Source 720pt desktop fixture lets the sidebar yield width to a 420pt main area.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppRail, AgentAppRailItem } from "agentui-nsh";
mount(() => (
  <Window id="main" defaultSize={{ width: 720, height: 900 }}>
    <AgentApp
      minMainWidth={420}
      rail={
        <AgentAppRail label="Areas">
          <AgentAppRailItem label="Chat" icon="BubbleChat" current />
        </AgentAppRail>
      }
      sidebar={<AgentAppSidebar projects={[{ id: "app", path: "~/code/app" }]} />}
    >
      <AgentAppHeader title="Narrow desktop" />
    </AgentApp>
  </Window>
));

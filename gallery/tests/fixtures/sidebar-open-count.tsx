import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppSidebar } from "agentui-nsh";
mount(() => (
  <Window titleBar={{ style: "hidden" }} id="sidebar-open-count" title="Sidebar count" defaultSize={{ width: 1000, height: 600 }}>
    <AgentApp
      sidebar={
        <AgentAppSidebar
          layout="tree"
          defaultProjectsOpen
          projects={[
            {
              id: "app",
              path: "~/code/app",
              conversations: [
                { id: "one", title: "Fix the build", status: "running" },
                { id: "two", title: "Draft notes" },
              ],
            },
          ]}
        />
      }
    >
      <View />
    </AgentApp>
  </Window>
));

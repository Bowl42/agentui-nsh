import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppAreaSidebar } from "agentui-nsh";
mount(() => (
  <Window id="area-sidebar-icons" title="Area icons" defaultSize={{ width: 900, height: 500 }} titleBar={{ style: "hidden" }}>
    <AgentApp
      sidebar={
        <AgentAppAreaSidebar
          sections={[
            {
              label: "Saved",
              items: [
                { id: "endpoint", label: "Compatible endpoint", icon: "Api" },
                { id: "own", label: "This Mac", icon: "Apple" },
                {
                  id: "acme",
                  label: "Acme",
                  icon: <View testID="brand-mark" class="size-4 rounded-full bg-primary" />,
                },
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

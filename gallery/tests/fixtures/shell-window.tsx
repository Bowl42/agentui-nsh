// Real native shell window fixture; verifies hidden titlebar integration instead of embedding in the gallery.
import { mount, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppHeader } from "agentui-nsh";
import { Text, Sidebar, SidebarContent, SidebarMenuButton } from "agentui-nsh/ui";
function Demo() {
  const result = signal("Ready");
  return (
    // agentui's composition: the window's own titlebar hidden, AgentApp's drawn in its place; the
    // room for the window's buttons and the system's items is AgentApp's `titlebarInsets`
    // (agentui's root variables), the app's result in the main area.
    <Window title="Example workspace" id="main" defaultSize={{ width: 900, height: 600 }} titleBar={{ style: "hidden" }}>
      <AgentApp
        titlebar={{ back: { onClick: () => result.set("Back selected") } }}
        titlebarInsets={{ inset: 80, end: 16 }}
        sidebar={
          <Sidebar>
            <SidebarContent>
              <SidebarMenuButton>Example conversation</SidebarMenuButton>
            </SidebarContent>
          </Sidebar>
        }
      >
        <AgentAppHeader title="Example conversation" />
        <Text>{result()}</Text>
      </AgentApp>
    </Window>
  );
}
mount(Demo);

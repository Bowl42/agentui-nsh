// Source PhoneSidebarEscape explicitly focuses its toggle before keyboard activation.
import { mount, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppSidebar } from "agentui-nsh";
import { Button, SidebarTrigger } from "agentui-nsh/ui";
function Example() {
  let toggle: ViewRef | undefined;
  return (
    <AgentApp sidebar={<AgentAppSidebar projects={[{ id: "app", path: "~/code/app" }]} />}>
      <SidebarTrigger
        ref={(ref) => {
          toggle = ref;
        }}
      />
      <Button onPress={() => toggle?.focus()}>Focus sidebar toggle</Button>
    </AgentApp>
  );
}
mount(() => (
  <Window id="main" defaultSize={{ width: 390, height: 844 }}>
    <Example />
  </Window>
));

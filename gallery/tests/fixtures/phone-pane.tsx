// Phone-idiom pane fixture; headless geometry is not a native iOS verification.
import { mount, signal } from "nsh";
import { Text } from "agentui-nsh/ui";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppPanels, AgentAppPanelTrigger } from "agentui-nsh";
function PhonePane() {
  const open = signal(false);
  return (
    <AgentApp sidebar={<AgentAppSidebar projects={[]} />}>
      <AgentAppPanels title="Files" open={open()} onOpenChange={open.set} panel={<Text>app.ts</Text>}>
        <AgentAppHeader title="Review app" actions={<AgentAppPanelTrigger />} />
      </AgentAppPanels>
    </AgentApp>
  );
}
mount(PhonePane);

// A panel's content mounts once: in the docked pane on a wide window, in the sheet on a compact one.
import { cleanup, mount, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppHeader, AgentAppPanels } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
let live = 0;
let peak = 0;
function Panel() {
  live++;
  peak = Math.max(peak, live);
  Storage.setItem("panel-peak", String(peak));
  Storage.setItem("panel-live", String(live));
  cleanup(() => {
    live--;
    Storage.setItem("panel-live", String(live));
  });
  return <Text>Sample panel</Text>;
}
mount(() => {
  const open = signal(false);
  setTimeout(() => open.set(true), 50);
  return (
    <Window titleBar={{ style: "hidden" }} id="main" title="Panels">
      <AgentApp sidebar={<View />} defaultOpen={false}>
        <AgentAppPanels title="Panel" open={open()} onOpenChange={open.set} panel={<Panel />}>
          <AgentAppHeader title="Main" />
          <View />
        </AgentAppPanels>
      </AgentApp>
    </Window>
  );
});

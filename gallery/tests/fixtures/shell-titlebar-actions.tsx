// The Rust AgentApp under a titlebar: the header's and the panel's actions, a JS app's buttons,
// are drawn in the titlebar's row and take presses there.
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppHeader, AgentAppPanels, AgentAppPanelTrigger } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { mount, signal, Text, View } from "nsh";
mount(() => {
  const open = signal(false);
  const heard = signal("none");
  return (
    <Window titleBar={{ style: "hidden" }} id="shell-titlebar-actions" title="Actions" defaultSize={{ width: 1280, height: 800 }}>
      <AgentApp titlebar sidebar={<View />}>
        <AgentAppPanels
          title="Files"
          open={open()}
          onOpenChange={(value) => open.set(value)}
          panel={<Text testID="files">main.rs</Text>}
          actions={
            <Button variant="ghost" size="icon-sm" accessibilityLabel="Refresh" onPress={() => heard.set("Refresh")}>
              R
            </Button>
          }
        >
          <AgentAppHeader
            title="Fix the slow deploy"
            actions={
              <>
                <Button variant="ghost" size="icon-sm" accessibilityLabel="Share" onPress={() => heard.set("Share")}>
                  S
                </Button>
                <AgentAppPanelTrigger />
              </>
            }
          />
          <View class="flex-1">
            <Text>{heard()}</Text>
            <Text>{open() ? "panel open" : "panel closed"}</Text>
          </View>
        </AgentAppPanels>
      </AgentApp>
    </Window>
  );
});

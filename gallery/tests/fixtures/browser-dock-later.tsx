import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppPanelExpand, AgentAppPanels, Browser, useBrowser, type BrowserTab } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const tab = (id: string, pane?: string): BrowserTab => ({
  id,
  pane,
  index: 0,
  pages: [{ id, title: `Page ${id}`, content: { type: "code", code: "const ready = true;", language: "ts" } }],
});
mount(() => {
  const open = signal(true);
  const browser = useBrowser({ defaultValue: { active: "a", tabs: [tab("a"), tab("b")] } });
  return (
    <Window titleBar={{ style: "hidden" }} id="browser-dock-later" title="Browser dock later" defaultSize={{ width: 1200, height: 700 }}>
      <AgentApp sidebar={<View />}>
        <AgentAppPanels
          title="Browser"
          open={open()}
          onOpenChange={open.set}
          defaultSize={640}
          bar={false}
          panel={<Browser browser={browser} actions={<AgentAppPanelExpand />} />}
        >
          <View class="p-4">
            <Button
              testID="split"
              onPress={() =>
                browser.replaceState({
                  active: "a",
                  tabs: [tab("a", "left"), tab("b", "right")],
                  panes: [
                    { id: "left", active: "a" },
                    { id: "right", active: "b" },
                  ],
                })
              }
            >
              Split
            </Button>
          </View>
        </AgentAppPanels>
      </AgentApp>
    </Window>
  );
});

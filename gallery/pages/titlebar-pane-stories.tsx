// A docked pane shares the native titlebar and moves its heading back when the titlebar is disabled.
import { signal, View } from "nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
import {
  AgentAppSidebar,
  AgentApp,
  AgentAppHeader,
  AgentAppPanels,
  AgentAppPanelExpand,
  AgentAppPanelTrigger,
} from "agentui-nsh";
const classes = { body: "p-4 gap-3" };
export function TitlebarPaneStories() {
  const open = signal(true),
    titlebar = signal(true);
  return (
    <AgentApp titlebar={titlebar()} defaultOpen={false} sidebar={<AgentAppSidebar projects={[]} />}>
      <AgentAppPanels
        title="Files"
        open={open()}
        onOpenChange={open.set}
        actions={<AgentAppPanelExpand />}
        panel={
          <View class={classes.body}>
            <Text>app.ts</Text>
            <Input accessibilityLabel="Pane draft" />
          </View>
        }
      >
        <AgentAppHeader title="Review app" actions={<AgentAppPanelTrigger />} />
        <View class={classes.body}>
          <Button onPress={() => titlebar.set(!titlebar())}>Toggle titlebar</Button>
        </View>
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "titlebar-pane-stories",
  title: "Titlebar Pane",
  group: "components",
  fill: true,
  render: TitlebarPaneStories,
};

// Source touch landscape composes a rail, retained navigation and a beside pane.
import { signal, View } from "nsh";
import {
  AgentAppSidebar,
  AgentApp,
  AgentAppHeader,
  AgentAppPanels,
  AgentAppPanelTrigger,
  AgentAppPanelExpand,
  AgentAppRail,
  AgentAppRailItem,
} from "agentui-nsh";
import { Text, Input } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { content: "flex-1 p-4" };
export function ShellLandscape() {
  const open = signal(false);
  return (
    <AgentApp
      minTouchMainWidth={false}
      rail={
        <AgentAppRail label="Areas">
          <AgentAppRailItem label="Projects" icon="Folder01" current />
        </AgentAppRail>
      }
      sidebar={<AgentAppSidebar header={<Text>Acme workspace</Text>} projects={[{ id: "app", path: "~/code/app" }]} />}
    >
      <AgentAppPanels
        title="Files"
        open={open()}
        onOpenChange={open.set}
        actions={<AgentAppPanelExpand />}
        panel={<Text>app.ts</Text>}
      >
        <AgentAppHeader title="Review app" actions={<AgentAppPanelTrigger />} />
        <View class={classes.content}>
          <Input accessibilityLabel="Draft" testID="landscape-draft" />
        </View>
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-landscape",
  title: "Shell Landscape",
  group: "components",
  fill: true,
  render: ShellLandscape,
};

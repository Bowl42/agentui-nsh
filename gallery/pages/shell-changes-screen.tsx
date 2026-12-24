// Caller-owned Changes screen composes shell controls and a parsed review pane with source gutter geometry.
import { signal, View, platform } from "nsh";
import { Text, IconButton } from "agentui-nsh/ui";
import { ChangesPane } from "../changes-pane";
import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppPanels, AgentAppPanelTrigger, AgentAppRail, AgentAppRailItem } from "agentui-nsh";
const classes = {
  main: "flex-1 p-4",
  touchHeader: "h-13 px-1 flex-row items-center",
  heading: "flex-1",
  more: "size-11",
};
/** Gallery-owned file selection and keep action; no persistence or repository operations. */
export function ShellChangesScreen() {
  const open = signal(true);
  const touch = platform.idiom === "phone" || platform.idiom === "pad";
  return (
    <AgentApp
      open={touch || !open()}
      rail={
        <AgentAppRail label="Areas">
          <AgentAppRailItem label="Projects" icon="Folder01" current />
        </AgentAppRail>
      }
      sidebar={<AgentAppSidebar projects={[{ id: "app", path: "~/code/app" }]} conversations={[]} />}
    >
      <AgentAppPanels
        title="Changes"
        open={open()}
        onOpenChange={open.set}
        defaultSize={touch ? 448 : 600}
        minSize={400}
        bar={false}
        panel={<ChangesPane onClose={() => open.set(false)} />}
      >
        <If when={touch} else={<AgentAppHeader title="Review app" actions={<AgentAppPanelTrigger />} />}>
          <View class={classes.touchHeader} testID="changes-main-header">
            <Text class={classes.heading} weight="medium">
              Review app
            </Text>
            <AgentAppPanelTrigger />
            <IconButton label="More" icon="MoreHorizontal" class={classes.more} />
          </View>
        </If>
        <View class={classes.main}>
          <Text>Review the example changes.</Text>
        </View>
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-changes-screen",
  title: "Changes Screen",
  group: "components",
  fill: true,
  render: ShellChangesScreen,
};

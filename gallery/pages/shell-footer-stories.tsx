// Source compact footer fixtures keep five areas together and place optional app actions after them.
import { View, fontScale } from "nsh";
import { IconButton, DropdownMenu, DropdownMenuItem, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppRail, AgentAppRailItem, AgentAppRailFooter } from "agentui-nsh";
const classes = { content: "p-4" };
export function ShellFooterStories(props: { menu?: boolean } = {}) {
  return (
    <AgentApp
      railPlacement="sidebar"
      defaultSidebarWidth={242}
      maxSidebarWidth={242}
      rail={
        <AgentAppRail label="Areas">
          {(["Chat", "Files", "Search", "Jobs", "Settings"] as const).map((label) => (
            <AgentAppRailItem label={label} icon="Folder01" />
          ))}
          <AgentAppRailFooter>
            <If
              when={props.menu}
              else={
                <>
                  <IconButton icon="Moon02" label="Theme" />
                  <IconButton icon="HelpCircle" label="Help" />
                  <IconButton icon="Settings01" label="Account" />
                </>
              }
            >
              <DropdownMenu side="top" align="end" trigger={<IconButton icon="MoreHorizontal" label="More" />}>
                <DropdownMenuItem>Theme</DropdownMenuItem>
                <DropdownMenuItem>Help</DropdownMenuItem>
              </DropdownMenu>
            </If>
          </AgentAppRailFooter>
        </AgentAppRail>
      }
      sidebar={<AgentAppSidebar projects={[{ id: "app", path: "~/code/app" }]} />}
    >
      <AgentAppHeader title="Review app" />
      <View class={classes.content}>
        <Text>{`Text scale: ${fontScale()}`}</Text>
      </View>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-footer-stories",
  title: "Shell Footer Stories",
  group: "components",
  fill: true,
  render: ShellFooterStories,
};

// Sidebar-hosted areas keep names at normal width and compact to named icons without wrapping.
import { signal } from "nsh";
import { Text } from "agentui-nsh/ui";
import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppRail, AgentAppRailItem, AgentAppRailFooter } from "agentui-nsh";
export function RailMenuStories() {
  const area = signal("Chat");
  return (
    <AgentApp
      defaultSidebarWidth={268}
      railPlacement="sidebar"
      rail={
        <AgentAppRail label="Areas">
          <AgentAppRailItem
            icon="BubbleChat"
            label="Chat"
            current={area() === "Chat"}
            onClick={() => area.set("Chat")}
          />
          <AgentAppRailItem
            icon="Folder01"
            label="Files"
            current={area() === "Files"}
            onClick={() => area.set("Files")}
          />
          <AgentAppRailItem icon="Search01" label="Search" onClick={() => area.set("Search")} />
          <AgentAppRailFooter>
            <AgentAppRailItem
              icon="Settings01"
              label="Settings"
              current={area() === "Settings"}
              onClick={() => area.set("Settings")}
            />
          </AgentAppRailFooter>
        </AgentAppRail>
      }
      sidebar={<AgentAppSidebar header={<Text>Acme workspace</Text>} projects={[]} />}
    >
      <AgentAppHeader title={area()} project={{ id: "app", path: "~/code/app" }} />
    </AgentApp>
  );
}
export const page: Page = {
  id: "rail-menu-stories",
  title: "Sidebar Area Menu",
  group: "components",
  fill: true,
  render: RailMenuStories,
};

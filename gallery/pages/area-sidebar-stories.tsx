// Composes native area and conversation sidebars with shared callbacks and fictional destinations.
import { signal, View } from "nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
import { AgentAppAreaSidebar, AgentAppSidebar, AgentAppSidebarTitle, AgentApp, AgentAppHeader } from "agentui-nsh";
const classes = { content: "p-4 gap-2" };
export function AreaSidebarStories() {
  const area = signal("Files"),
    kind = signal("Images"),
    searches = signal(0),
    created = signal(0);
  const search = () => searches.set(searches() + 1);
  const create = () => created.set(created() + 1);
  const header = () => (
    <AgentAppSidebarTitle label="Rename Acme workspace" onClick={() => searches.set(searches() + 1)}>
      Acme workspace
    </AgentAppSidebarTitle>
  );
  return (
    <AgentApp
      sidebar={
        <If
          when={area() === "Files"}
          else={
            <AgentAppSidebar
              header={header()}
              projects={[{ id: "app", path: "~/code/app" }]}
              href={() => "/app"}
              onNewConversation={create}
              onSearch={search}
            />
          }
        >
          <AgentAppAreaSidebar
            header={header()}
            onNewConversation={create}
            onSearch={search}
            sections={[
              {
                label: "Files",
                items: [
                  {
                    id: "images",
                    label: "Images",
                    icon: "Folder01",
                    count: 128,
                    href: "/files/images",
                    current: kind() === "Images",
                    onSelect: () => kind.set("Images"),
                  },
                  {
                    id: "videos",
                    label: "Videos",
                    icon: "Folder01",
                    count: 9,
                    href: "/files/videos",
                    current: kind() === "Videos",
                    onSelect: () => kind.set("Videos"),
                  },
                  {
                    id: "other",
                    label: "Other",
                    icon: "Folder01",
                    href: "/files/other",
                    current: kind() === "Other",
                    onSelect: () => kind.set("Other"),
                  },
                ],
              },
            ]}
          />
        </If>
      }
    >
      <AgentAppHeader title={kind()} />
      <View class={classes.content}>
        <Text>{`Created: ${created()} · Searches: ${searches()} · Selected: ${kind()}`}</Text>
        <Button onPress={() => area.set(area() === "Files" ? "Chat" : "Files")}>Switch area</Button>
      </View>
    </AgentApp>
  );
}
export const page: Page = {
  id: "area-sidebar-stories",
  title: "Area Sidebar Stories",
  group: "components",
  fill: true,
  render: AreaSidebarStories,
};

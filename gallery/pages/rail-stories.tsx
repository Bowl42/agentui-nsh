// Native rail stories separate app routing, toggle actions and plain-sidebar content.
import { signal, View } from "nsh";
import { Text, Icon, Button, Sidebar, SidebarContent, SidebarMenuButton } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppRail, AgentAppRailItem, AgentAppRailFooter, AgentAppRailMenu, AgentAppRailBrand } from "agentui-nsh";
const classes = { content: "p-4 gap-3", brands: "flex-row gap-4" };
export function RailStories() {
  const area = signal("Chat");
  const plain = signal(false);
  const dark = signal(false);
  const searches = signal(0);
  const route = signal("");
  const navigate = (href: string) => {
    route.set(href);
    area.set(href === "/files" ? "Files" : "Chat");
  };
  return (
    <AgentApp
      rail={
        <AgentAppRail label="Areas">
          <AgentAppRailItem
            label="Chat"
            icon="BubbleChat"
            href="/chat"
            current={area() === "Chat"}
            onClick={() => navigate("/chat")}
          />
          <AgentAppRailItem
            label="Files"
            icon="Folder01"
            href="/files"
            current={area() === "Files"}
            onClick={() => navigate("/files")}
          />
          <AgentAppRailItem label="Search" icon="Search01" onClick={() => searches.set(searches() + 1)} />
          <AgentAppRailFooter>
            <AgentAppRailItem label="Dark theme" icon="Moon02" pressed={dark()} onClick={() => dark.set(!dark())} />
            <AgentAppRailItem label="Settings" icon="Settings01" href="/settings" />
          </AgentAppRailFooter>
        </AgentAppRail>
      }
      sidebar={
        <If
          when={area() === "Files"}
          else={
            <AgentAppSidebar
              variant={plain() ? "sidebar" : "inset"}
              header={<Text>Acme workspace</Text>}
              footer={<SidebarMenuButton accessibilityLabel="Account">sam</SidebarMenuButton>}
              projects={[]}
            />
          }
        >
          <Sidebar>
            <SidebarContent>
              <SidebarMenuButton accessibilityLabel="All files">All files</SidebarMenuButton>
            </SidebarContent>
            <AgentAppRailMenu />
          </Sidebar>
        </If>
      }
    >
      <AgentAppHeader title={area()} />
      <View class={classes.content}>
        <Button onPress={() => plain.set(!plain())}>Toggle plain sidebar</Button>
        <Text>{`Route: ${route()} · Searches: ${searches()}`}</Text>
        <View class={classes.brands}>
          <AgentAppRailBrand label="Letters">A</AgentAppRailBrand>
          <AgentAppRailBrand label="Logo">
            <Icon name="Folder01" size="lg" />
          </AgentAppRailBrand>
        </View>
      </View>
    </AgentApp>
  );
}
export const page: Page = {
  id: "rail-stories",
  title: "Rail Stories",
  group: "components",
  fill: true,
  render: () => <RailStories />,
};

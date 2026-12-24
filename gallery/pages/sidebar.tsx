// Native sidebar stories: workspace, selection, scrolling and icon-only collapse.
import { signal, View } from "nsh";
import { DropdownMenu, DropdownMenuItem, Icon, Text, SidebarProvider, Sidebar, SidebarHeader, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarMenuButton, SidebarInset, SidebarTrigger, SidebarInput } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { frame: "h-96", content: "gap-3 p-3", heading: "flex-row items-center gap-2" };
export function SidebarStoryDemo(props: { icons?: boolean }) {
  const workspace = signal("acme");
  const selected = signal("Chats");
  return (
    // agentui's composition: a row's icon and words are its children, its `tooltip` its name while
    // folded to icons; ⌘B is every provider's (agentui's SidebarProvider has no switch for it).
    <SidebarProvider defaultOpen={!props.icons} sheet={false} class={classes.frame}>
      <Sidebar collapsible={props.icons ? "icon" : "offcanvas"} testID={props.icons ? "icon-sidebar" : "sidebar"}>
        <SidebarHeader>
          <If when={!props.icons}>
            {/* The trigger's button is the menu's (agentui's `render={<SidebarMenuButton />}`): the
                row is drawn, DropdownMenu's trigger takes the press and the focus. */}
            <DropdownMenu
              trigger={<SidebarMenuButton pressable={false}>{`Workspace: ${workspace()}`}</SidebarMenuButton>}
            >
              <DropdownMenuItem onPress={() => workspace.set("Example")}>Example</DropdownMenuItem>
            </DropdownMenu>
            <SidebarInput accessibilityLabel="Search chats" placeholder="Search chats" />
          </If>
        </SidebarHeader>
        <SidebarContent testID="sidebar-scroll">
          <SidebarGroup>
            <SidebarGroupLabel>Workspace</SidebarGroupLabel>
            <SidebarMenuButton
              tooltip="Chats"
              isActive={selected() === "Chats"}
              onPress={() => selected.set("Chats")}
            >
              <Icon name="BubbleChat" />
              <Text>Chats</Text>
            </SidebarMenuButton>
            <SidebarMenuButton
              tooltip="Agents"
              isActive={selected() === "Agents"}
              onPress={() => selected.set("Agents")}
            >
              <Icon name="Settings01" />
              <Text>Agents</Text>
            </SidebarMenuButton>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <SidebarInset>
        <View class={classes.content}>
          <View class={classes.heading}>
            <SidebarTrigger testID={props.icons ? "icon-toggle" : "sidebar-toggle"} />
            <Text>{`Selected: ${selected()}`}</Text>
          </View>
        </View>
      </SidebarInset>
    </SidebarProvider>
  );
}
export const page: Page = {
  id: "sidebar",
  title: "Sidebar",
  group: "ui",
  render: () => (
    <>
      <Section title="Default">
        <SidebarStoryDemo />
      </Section>
      <Section title="Collapsible icons">
        <SidebarStoryDemo icons />
      </Section>
    </>
  ),
};

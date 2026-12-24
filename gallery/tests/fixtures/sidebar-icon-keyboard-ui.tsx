// Collapsed icon sidebar begins with Chats, then Agents in native tab order.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Icon, Text, SidebarProvider, Sidebar, SidebarContent, SidebarMenuButton, SidebarInset, SidebarTrigger } from "agentui-nsh/ui";
const classes = { root: "h-full", body: "p-4 gap-4", focus: "focus:opacity-75" };
mount(() => (
  <Window id="main" title="Sidebar icons" defaultSize={{ width: 900, height: 600 }}>
    <SidebarProvider class={classes.root} sheet={false} defaultOpen={false}>
      <Sidebar testID="sidebar" collapsible="icon">
        <SidebarContent>
          <SidebarMenuButton tooltip="Chats" isActive class={classes.focus}>
            <Icon name="BubbleChat" />
            <Text>Chats</Text>
          </SidebarMenuButton>
          <SidebarMenuButton tooltip="Agents" class={classes.focus}>
            <Icon name="Settings01" />
            <Text>Agents</Text>
          </SidebarMenuButton>
        </SidebarContent>
      </Sidebar>
      <SidebarInset>
        <View class={classes.body}>
          <SidebarTrigger testID="toggle" />
          <Text>Conversation</Text>
        </View>
      </SidebarInset>
    </SidebarProvider>
  </Window>
));

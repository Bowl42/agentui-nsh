// A standalone sidebar removes gallery navigation from the source keyboard sequence.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { DropdownMenu, DropdownMenuItem, Button, Text, SidebarProvider, Sidebar, SidebarHeader, SidebarContent, SidebarMenuButton, SidebarInput, SidebarInset, SidebarTrigger } from "agentui-nsh/ui";
const classes = { root: "h-full", body: "p-4 gap-4", focus: "focus:opacity-75" };
mount(() => {
  const workspace = signal("acme");
  return (
    <Window id="main" title="Sidebar keyboard" defaultSize={{ width: 900, height: 600 }}>
      <SidebarProvider class={classes.root} sheet={false}>
        <Sidebar testID="sidebar">
          <SidebarHeader>
            <DropdownMenu trigger={<Button focusStyle={{ opacity: 0.75 }}>{`Workspace: ${workspace()}`}</Button>}>
              <DropdownMenuItem onPress={() => workspace.set("Research")}>Research</DropdownMenuItem>
            </DropdownMenu>
            <SidebarInput accessibilityLabel="Search chats" />
          </SidebarHeader>
          <SidebarContent testID="content">
            <SidebarMenuButton href="#inbox" isActive class={classes.focus}>
              Summarise inbox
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
  );
});

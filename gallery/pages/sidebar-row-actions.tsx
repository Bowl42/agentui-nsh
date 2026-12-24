// Isolates conversation row actions: the status rests at the edge until pointer or keyboard arrives.
import { View } from "nsh";
import { AgentAppConversationRow } from "agentui-nsh";
import { DropdownMenuItem, Button, SidebarProvider } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { root: "p-4 gap-4", row: "w-72" };
export function SidebarRowActionsStory() {
  return (
    <SidebarProvider>
      <View class={classes.root}>
        <Button ref={(ref) => ref.focus()}>Outside</Button>
        <View class={classes.row} testID="action-row">
          <AgentAppConversationRow
            conversation={{ id: "run", title: "Review app", status: "running" }}
            menu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
          />
        </View>
      </View>
    </SidebarProvider>
  );
}
export const page: Page = {
  id: "sidebar-row-actions",
  title: "Sidebar Row Actions",
  group: "components",
  render: SidebarRowActionsStory,
};

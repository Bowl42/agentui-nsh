// The source Sidebar play composes project availability, plain rows, counts and caller navigation.
import { signal, View } from "nsh";
import { FoldProvider, AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
import type { AppCurrent, AppSidebarProject } from "agentui/native";
import { Text, DropdownMenuItem, SidebarMenuButton } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { content: "p-4" };
const projects: AppSidebarProject[] = [
  {
    id: "app",
    path: "~/code/app",
    count: 12,
    conversations: Array.from({ length: 5 }, (_, i) => ({
      id: `chat-${i}`,
      title: i === 0 ? "Fix the slow build" : `Review example ${i}`,
    })),
  },
  { id: "web", path: "~/code/web/api", status: "error" },
  { id: "cli", path: "~/code/cli/api" },
  { id: "notes", path: "~/code/notes", conversations: [{ id: "waiting", title: "Review notes", status: "waiting" }] },
  { id: "legacy", path: "~/code/legacy", unavailable: "The directory is gone" },
];
export function ShellSidebarComplete() {
  const current = signal<AppCurrent>({ conversation: "chat-0" });
  const searches = signal(0);
  const title = () => (current().conversation === "loose" ? "A quick question" : "Fix the slow build");
  return (
    <FoldProvider>
      <AgentApp
        sidebar={
          <AgentAppSidebar
            layout="tree"
            projects={projects}
            conversations={[
              {
                id: "loose",
                title: "A quick question",
                status: current().conversation === "loose" ? undefined : "unread",
              },
            ]}
            current={current()}
            onSelect={(target) => current.set(target)}
            href={(target) =>
              target.conversation ? `#/c/${target.conversation}` : target.project ? `#/p/${target.project}` : undefined
            }
            onNewConversation={() => {}}
            onSearch={() => searches.set(searches() + 1)}
            projectMenu={() => <DropdownMenuItem>Open project</DropdownMenuItem>}
            conversationMenu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
            footer={<SidebarMenuButton accessibilityLabel="sam@example.com">sam@example.com</SidebarMenuButton>}
          />
        }
      >
        <AgentAppHeader
          title={title()}
          project={current().conversation === "loose" ? undefined : { id: "app", path: "~/code/app" }}
        />
        <View class={classes.content}>
          <Text>Searches: {searches()}</Text>
        </View>
      </AgentApp>
    </FoldProvider>
  );
}
export const page: Page = {
  id: "shell-sidebar-complete",
  title: "Sidebar Overview",
  group: "components",
  fill: true,
  render: ShellSidebarComplete,
};

// Touch sidebar rows keep their actions exposed and route creation to the owning project.
import { mount, signal } from "nsh";
import { Text, DropdownMenuItem } from "agentui-nsh/ui";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
function PhoneSidebarActions() {
  const result = signal("Ready");
  return (
    <AgentApp
      sidebar={
        <AgentAppSidebar
          layout="tree"
          projects={[
            { id: "app", path: "~/code/app", conversations: [{ id: "run", title: "Review app", status: "running" }] },
            {
              id: "tools",
              path: "~/code/tools",
              conversations: [{ id: "wait", title: "Review tools", status: "waiting" }],
            },
          ]}
          onNewConversation={(id) => result.set(`New:${id}`)}
          conversationMenu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
        />
      }
    >
      <AgentAppHeader title="Review app" />
      <Text>{result()}</Text>
    </AgentApp>
  );
}
mount(PhoneSidebarActions);

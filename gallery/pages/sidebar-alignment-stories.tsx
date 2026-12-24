// Source trailing-line fixtures align the workspace action, shortcut, project insertion and counts.
import { signal } from "nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
export function SidebarAlignmentStories() {
  const plain = signal(false);
  return (
    <AgentApp
      titlebar={plain()}
      sidebar={
        <AgentAppSidebar
          header={<Text>Acme workspace</Text>}
          projects={[{ id: "app", path: "~/code/app", count: 12 }]}
          conversations={[{ id: "review", title: "Review app", icon: "Folder01" }]}
          onNewConversation={() => {}}
          onSearch={() => {}}
          onAddProject={() => {}}
        />
      }
    >
      <AgentAppHeader title="Review app" />
      <Button onPress={() => plain.set(!plain())}>Toggle plain sidebar</Button>
    </AgentApp>
  );
}
export const page: Page = {
  id: "sidebar-alignment-stories",
  title: "Sidebar Alignment",
  group: "components",
  fill: true,
  render: SidebarAlignmentStories,
};

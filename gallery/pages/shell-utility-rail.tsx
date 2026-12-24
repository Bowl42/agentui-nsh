// Source narrow shell without a supplied rail retains navigation's two utility actions.
import { signal } from "nsh";
import { Text } from "agentui-nsh/ui";
export function ShellUtilityRail() {
  const created = signal(0),
    searched = signal(0);
  return (
    <AgentApp
      sidebar={
        <AgentAppSidebar
          projects={[]}
          onNewConversation={() => created.set(created() + 1)}
          onSearch={() => searched.set(searched() + 1)}
        />
      }
    >
      <AgentAppHeader title="A conversation" />
      <Text>{`New: ${created()} Search: ${searched()}`}</Text>
    </AgentApp>
  );
}

import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
export const page: Page = {
  id: "shell-utility-rail",
  title: "Shell Utility Rail",
  group: "components",
  fill: true,
  render: ShellUtilityRail,
};

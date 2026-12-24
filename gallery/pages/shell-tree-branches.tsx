// Native tree rows keep source elbow geometry, independent parent links and folded urgency.
import { signal } from "nsh";
import { FoldProvider, AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import type { Page } from "../page";
export function ShellTreeBranches() {
  const route = signal("Ready");
  return (
    <FoldProvider>
      <AgentApp
        sidebar={
          <AgentAppSidebar
            layout="tree"
            projects={[
              {
                id: "app",
                path: "~/code/app",
                conversations: [
                  {
                    id: "parent",
                    title: "Review the parser",
                    icon: "Folder01",
                    status: "running",
                    children: [
                      { id: "first", title: "Second opinion", icon: "Folder01" },
                      {
                        id: "waiting",
                        title: "Check requirements",
                        status: "waiting",
                        icon: "Folder01",
                        mark: { icon: "InformationCircle", label: "Waiting on a reply" },
                      },
                      { id: "last", title: "Check the config", icon: "Folder01" },
                    ],
                  },
                  { id: "plain", title: "Fix retry test", icon: "Folder01" },
                ],
              },
            ]}
            current={{ conversation: "last" }}
            href={(target) => (target.conversation ? `#/c/${target.conversation}` : undefined)}
            // A link's press is the app's to route (agentui's `onSelect` with `href`).
            onSelect={(target) => route.set(`#/c/${target.conversation}`)}
          />
        }
      >
        <AgentAppHeader title="Review app" />
        <Text>{route()}</Text>
      </AgentApp>
    </FoldProvider>
  );
}
export const page: Page = {
  id: "shell-tree-branches",
  title: "Tree Branches",
  group: "components",
  fill: true,
  render: ShellTreeBranches,
};

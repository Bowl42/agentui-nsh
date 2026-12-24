// Native two-line conversation rows preserve first-line icon/status alignment and rich detail slots.
import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
export function SidebarDetailStories() {
  return (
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
                  id: "run",
                  title: "Review details",
                  icon: "BubbleChat",
                  detail: "linux-box · example",
                  status: "running",
                  time: "now",
                },
                {
                  id: "rich",
                  title: "Check configuration",
                  icon: "File01",
                  // agentui's detail may be a node (an icon and text); the Rust rows take text.
                  detail: "A long example worktree name that must stay on one line",
                  time: "2h",
                },
                { id: "plain", title: "Older conversation", time: "3d" },
              ],
            },
          ]}
          href={(t) => (t.conversation ? `#/c/${t.conversation}` : undefined)}
        />
      }
    >
      <AgentAppHeader title="Row details" />
    </AgentApp>
  );
}
export const page: Page = {
  id: "sidebar-detail-stories",
  title: "Sidebar Detail Stories",
  group: "components",
  fill: true,
  render: SidebarDetailStories,
};

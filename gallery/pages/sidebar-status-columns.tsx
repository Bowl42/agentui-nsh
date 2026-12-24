// Native conversation status columns share measured time width, including rows with no time.
import type { Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
export function SidebarStatusColumns() {
  return (
    <AgentApp
      sidebar={
        <AgentAppSidebar
          projects={[]}
          shown={7}
          current={{ conversation: "current" }}
          conversations={[
            { id: "a", title: "Check deploy", status: "running", time: "now" },
            { id: "b", title: "Check cache", status: "running", time: "1m" },
            { id: "c", title: "Review limits", status: "waiting", time: "2 hours" },
            { id: "d", title: "Translate example", status: "error", time: "1d" },
            { id: "e", title: "No time kept", status: "running" },
            { id: "current", title: "Current example" },
          ]}
        />
      }
    >
      <AgentAppHeader title="Status columns" />
    </AgentApp>
  );
}
export const page: Page = {
  id: "sidebar-status-columns",
  title: "Sidebar Status Columns",
  group: "components",
  fill: true,
  render: SidebarStatusColumns,
};

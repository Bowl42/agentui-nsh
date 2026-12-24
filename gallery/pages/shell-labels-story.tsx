// Caller-supplied English alternatives exercise every shell label without embedding translations.
import { signal } from "nsh";
import { Text } from "agentui-nsh/ui";
import type { Page } from "../page";
import {
  AgentAppSidebar,
  AgentApp,
  AgentAppPanels,
  AgentAppHeader,
  AgentAppPanelExpand,
  AgentAppPanelClose,
} from "agentui-nsh";
export function ShellLabelsStory() {
  const open = signal(true);
  return (
    <AgentApp sidebar={<AgentAppSidebar projects={[]} labels={{ resize: "Navigation width" }} />}>
      <AgentAppPanels
        title="Files"
        open={open()}
        onOpenChange={open.set}
        labels={{ close: "Dismiss files", resize: "Files width", expand: "Enlarge files", collapse: "Reduce files" }}
        panel={<Text>app.ts</Text>}
        actions={<AgentAppPanelExpand />}
      >
        <AgentAppHeader
          title="A conversation"
          labels={{ toggleSidebar: "Show navigation", breadcrumb: "Conversation path" }}
          actions={<AgentAppPanelClose />}
        />
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-labels-story",
  title: "Shell Labels",
  group: "components",
  fill: true,
  render: ShellLabelsStory,
};

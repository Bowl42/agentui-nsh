// Source Phone flow composes row menus, caller-owned selection and a Browser-owned sheet bar.
import { signal } from "nsh";
import { Browser, useBrowser, AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppPanels, AgentAppPanelTrigger, AgentAppPanelClose } from "agentui-nsh";
import { DropdownMenuItem } from "agentui-nsh/ui";
import type { Page } from "../page";
export function ShellPhoneFlow() {
  const title = signal("Review app"),
    open = signal(false);
  const browser = useBrowser({
    defaultValue: {
      active: "files",
      tabs: [
        {
          id: "files",
          index: 0,
          pages: [
            { id: "files", title: "Files", content: { type: "files", files: [{ id: "app.ts", name: "app.ts" }] } },
          ],
        },
      ],
    },
  });
  return (
    <AgentApp
      sidebar={
        <AgentAppSidebar
          projects={[]}
          conversations={[{ id: "question", title: "A quick question", status: "unread" }]}
          href={() => "#/question"}
          onSelect={() => title.set("A quick question")}
          conversationMenu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
        />
      }
    >
      <AgentAppPanels
        title="Browser"
        open={open()}
        onOpenChange={open.set}
        bar={false}
        panel={<Browser browser={browser} actions={<AgentAppPanelClose />} />}
      >
        <AgentAppHeader title={title()} actions={<AgentAppPanelTrigger />} />
      </AgentAppPanels>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-phone-flow",
  title: "Shell Phone Flow",
  group: "components",
  fill: true,
  render: ShellPhoneFlow,
};

// Caller-owned folds and folder insertion reproduce source shell options without storage logic.
import { signal } from "nsh";
import { FolderPicker, type ViewerFile, AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
import type { AppSidebarProject } from "agentui/native";
import { Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const folder: ViewerFile = {
  id: "~",
  name: "Home",
  directory: true,
  children: [
    {
      id: "~/code",
      name: "code",
      directory: true,
      children: [{ id: "~/code/example", name: "example", directory: true, children: [] }],
    },
  ],
};
export function SidebarOptionsStories() {
  const open = signal<Record<string, boolean>>({ api: true }),
    changed = signal("None"),
    picking = signal(false);
  const projects = signal<AppSidebarProject[]>([
    {
      id: "api",
      path: "~/code/api",
      hint: "Worker",
      meta: "$0.31",
      conversations: Array.from({ length: 8 }, (_, i) => ({ id: `api:${i}`, title: `Conversation ${i + 1}` })),
    },
    { id: "web", path: "~/code/web", conversations: [{ id: "pricing", title: "Pricing page" }] },
  ]);
  return (
    <AgentApp
      sidebar={
        <AgentAppSidebar
          layout="tree"
          header={<Text>Chat</Text>}
          projects={projects()}
          shown={Infinity}
          projectsOpen={open()}
          defaultProjectsOpen={false}
          onProjectOpenChange={(id, value) => {
            open.set({ ...open(), [id]: value });
            changed.set(`${id}: ${value}`);
          }}
          onAddProject={() => picking.set(true)}
        />
      }
    >
      <AgentAppHeader title="Sidebar options" />
      <Text>{`Changed: ${changed()}`}</Text>
      <FolderPicker
        open={picking()}
        onOpenChange={picking.set}
        folder={folder}
        status="On This computer"
        onChoose={(chosen) => {
          projects.set([...projects(), { id: chosen.id, path: chosen.id }]);
          picking.set(false);
        }}
      />
    </AgentApp>
  );
}
export const page: Page = {
  id: "sidebar-options-stories",
  title: "Sidebar Options Stories",
  group: "components",
  fill: true,
  render: SidebarOptionsStories,
};

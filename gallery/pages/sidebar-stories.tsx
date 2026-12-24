// Focused source grouping and arrival stories; destinations and folds are caller-owned.
import { signal, View } from "nsh";
import { FoldProvider, AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
import type { AppCurrent, AppSidebarGroup } from "agentui/native";
import { Button, Text, DropdownMenuItem } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { root: "flex-1 min-h-0", controls: "flex-row flex-wrap gap-2", content: "p-4 gap-2" };
const groups: AppSidebarGroup[] = [
  {
    id: "local",
    label: "Local",
    projects: [
      {
        id: "app",
        path: "~/code/app",
        conversations: [
          {
            id: "parent",
            title: "Review example",
            children: [{ id: "child", title: "Check example", children: [{ id: "spec", title: "Read example spec" }] }],
          },
          { id: "cache", title: "Check cache" },
        ],
      },
    ],
  },
  {
    id: "remote",
    label: "linux-box",
    projects: [
      {
        id: "docs",
        path: "~/code/docs",
        conversations: [
          { id: "notes", title: "Read notes", children: [{ id: "waiting", title: "Check notes", status: "waiting" }] },
        ],
      },
    ],
    conversations: [{ id: "loose", title: "Unassigned example" }],
  },
  {
    id: "offline",
    label: "Offline place",
    unavailable: "Offline",
    projects: [{ id: "archive", path: "~/code/archive" }],
  },
  { id: "empty", label: "Empty place", projects: [] },
];
export function SidebarStories() {
  const mode = signal("Tree"),
    current = signal<AppCurrent>({ conversation: "child" }),
    result = signal("Ready");
  return (
    <FoldProvider>
      <View class={classes.root}>
        <View class={classes.controls}>
          <Each of={["Tree", "List", "One", "Controlled"]}>
            {(m) => <Button onPress={() => mode.set(m())}>{m()}</Button>}
          </Each>
        </View>
        <AgentApp
          minMainWidth={300}
          sidebar={
            <AgentAppSidebar
              groups={mode() === "One" ? groups.slice(0, 1) : groups}
              layout={mode() === "List" ? "list" : "tree"}
              groupBy={mode() === "Controlled" ? "group" : undefined}
              defaultGroupBy="group"
              onGroupByChange={(m) => result.set(`Group ${m}`)}
              current={current()}
              onSelect={(t) => {
                current.set(t);
                // A link's press is the app's to route (agentui's `onSelect` with `href`).
                result.set(mode() === "List" && t.project ? `#${t.project}` : "Selected");
              }}
              href={mode() === "List" ? (t) => (t.project ? `#${t.project}` : undefined) : undefined}
              projectMenu={(p) => (
                <DropdownMenuItem onPress={() => result.set(`Open ${p.id}`)}>Open project</DropdownMenuItem>
              )}
              conversationMenu={(c) => (
                <DropdownMenuItem onPress={() => result.set(`Delete ${c.id}`)}>Delete</DropdownMenuItem>
              )}
              onNewConversation={(p) => result.set(`New ${p ?? "none"}`)}
              onAddProject={(g) => result.set(`Add ${g}`)}
            />
          }
        >
          <AgentAppHeader title="Sidebar stories" />
          <View class={classes.content}>
            <Text testID="sidebar-result">{result()}</Text>
            <Button onPress={() => current.set({ conversation: "notes" })}>To docs</Button>
            <Button onPress={() => current.set({ conversation: "cache" })}>To cache</Button>
            <Button onPress={() => current.set({ conversation: "spec" })}>To spec</Button>
          </View>
        </AgentApp>
      </View>
    </FoldProvider>
  );
}
export const page: Page = {
  id: "sidebar-stories",
  title: "Sidebar Stories",
  group: "components",
  fill: true,
  render: SidebarStories,
};

// Fictional shell fixtures shared by the shell gallery pages; navigation stays local to each demo.
import { signal, View } from "nsh";
import { Composer, type ComposerValue, AgentAppProject, AgentAppSidebar, AgentAppAreaSidebar, AgentApp, AgentAppHeader, AgentAppPanels, AgentAppPanelTrigger, AgentAppPanelExpand, AgentAppStart, AgentAppDock, AgentAppRail, AgentAppRailBrand, AgentAppRailItem, AgentAppRailFooter } from "agentui-nsh";
import type { AppCurrent, AppSidebarGroup } from "agentui/native";
import { Button, Text, Input, DropdownMenuItem } from "agentui-nsh/ui";
export const shellGroups: AppSidebarGroup[] = [
  {
    id: "local",
    label: "Local",
    projects: [
      {
        id: "app",
        path: "~/code/app",
        conversations: [
          {
            id: "review",
            title: "Review the example",
            status: "running",
            icon: "BubbleChat",
            detail: "linux-box",
            time: "now",
            children: [{ id: "check", title: "Check the example", status: "waiting", icon: "BubbleChat" }],
          },
          { id: "plan", title: "Plan the example", time: "2h", icon: "BubbleChat" },
        ],
        count: 8,
      },
    ],
  },
  {
    id: "remote",
    label: "linux-box",
    projects: [
      {
        id: "other",
        path: "~/work/app",
        conversations: [{ id: "notes", title: "Read the notes", status: "unread", icon: "BubbleChat" }],
      },
    ],
    conversations: [{ id: "loose", title: "An unassigned example" }],
  },
  {
    id: "offline",
    label: "Unavailable place",
    unavailable: "Offline",
    projects: [{ id: "docs", path: "~/code/docs" }],
  },
  { id: "empty", label: "Empty place", projects: [] },
];
const classes = { frame: "h-[600px]", content: "p-4 gap-3", footer: "gap-2", status: "px-4" };
export function ShellDemo(props: {
  tree?: boolean;
  grouped?: boolean;
  titlebar?: boolean;
  area?: boolean;
  project?: boolean;
  railInSidebar?: boolean;
}) {
  const current = signal<AppCurrent>({ conversation: "review" });
  const result = signal("Ready");
  const draft = signal<ComposerValue>([]);
  const area = signal(props.area ? "Files" : "Chat");
  const panel = signal(false);
  // The panel's width as the reader leaves it, kept by the app and given back (agentui's).
  const panelSize = signal<number | undefined>(undefined);
  const dark = signal(false);
  const title = () =>
    current().conversation === "check"
      ? "Check the example"
      : current().conversation === "plan"
        ? "Plan the example"
        : "Review the example";
  const header = () => (
    <AgentAppHeader project={{ id: "app", path: "~/code/app" }} title={title()} actions={<AgentAppPanelTrigger />} />
  );
  return (
    <View class={classes.frame}>
        <AgentApp
          minMainWidth={420}
          railPlacement={props.railInSidebar ? "sidebar" : "column"}
          titlebar={
            props.titlebar
              ? {
                  back: { disabled: false, onClick: () => result.set("Back selected") },
                  forward: { disabled: true, onClick: () => result.set("Forward selected") },
                }
              : false
          }
          rail={
            <AgentAppRail label="Areas" header={<AgentAppRailBrand label="acme">A</AgentAppRailBrand>}>
              <AgentAppRailItem
                icon="BubbleChat"
                label="Chat"
                current={area() === "Chat"}
                onClick={() => area.set("Chat")}
              />
              <AgentAppRailItem
                icon="Folder01"
                label="Files"
                current={area() === "Files"}
                onClick={() => area.set("Files")}
              />
              <AgentAppRailFooter>
                <AgentAppRailItem icon="Moon02" label="Dark theme" pressed={dark()} onClick={() => dark.set(!dark())} />
              </AgentAppRailFooter>
            </AgentAppRail>
          }
          sidebar={
            <If
              when={area() === "Files"}
              else={
                <AgentAppSidebar
                  header={<Text weight="medium">acme</Text>}
                  groups={shellGroups}
                  layout={props.tree ? "tree" : "list"}
                  defaultGroupBy={props.grouped ? "group" : "project"}
                  current={current()}
                  onSelect={(target) => {
                    current.set(target);
                    result.set(JSON.stringify(target));
                  }}
                  onNewConversation={(project) => result.set(`New in ${project ?? "none"}`)}
                  projectMenu={(project) => (
                    <DropdownMenuItem
                      onPress={() => {
                        current.set({ project: project.id });
                        result.set(`Opened project ${project.id}`);
                      }}
                    >
                      Open project
                    </DropdownMenuItem>
                  )}
                  conversationMenu={(conversation) => (
                    <DropdownMenuItem onPress={() => result.set(`Rename ${conversation.id}`)}>Rename</DropdownMenuItem>
                  )}
                  onSearch={() => result.set("Search requested")}
                  onAddProject={(group) => result.set(`Add in ${group ?? "none"}`)}
                  footer={
                    <Text size="xs" tone="muted">
                      sam · example.com
                    </Text>
                  }
                />
              }
            >
              <AgentAppAreaSidebar
                sections={[
                  {
                    label: "Files",
                    items: [
                      {
                        id: "images",
                        label: "Images",
                        icon: "Image01",
                        current: true,
                        onSelect: () => result.set("Images selected"),
                      },
                      {
                        id: "documents",
                        label: "Documents",
                        icon: "Folder01",
                        onSelect: () => result.set("Documents selected"),
                      },
                    ],
                  },
                ]}
              />
            </If>
          }
        >
          <AgentAppPanels
            title="Preview"
            actions={<AgentAppPanelExpand />}
            panel={
              <View class={classes.content}>
                <Text>Example preview</Text>
                <Input accessibilityLabel="Panel draft" placeholder="Keep this draft" />
              </View>
            }
            open={panel()}
            onOpenChange={panel.set}
            defaultSize={panelSize()}
            onSizeChange={panelSize.set}
          >
            {header()}
            {/* What the demo did, in the main area (agentui's AgentApp has no status row). */}
            <Text size="xs" class={classes.status}>
              {result()}
            </Text>
            <If
              when={props.project}
              else={<AgentAppStart title={title()} description="A fictional workspace for shell behavior." />}
            >
              <AgentAppProject
                project={shellGroups[0].projects![0]}
                conversations={shellGroups[0].projects![0].conversations ?? []}
                onSelect={current.set}
                onNewConversation={(id) => result.set(`New in ${id}`)}
              />
            </If>
            <AgentAppDock>
              <Composer
                value={draft()}
                onValueChange={draft.set}
                onSubmit={() => {
                  result.set("Message sent");
                  draft.set([]);
                }}
              />
              <If when={props.tree}>
                <Button variant="ghost" onPress={() => current.set({ conversation: "check" })}>
                  Go to child
                </Button>
              </If>
            </AgentAppDock>
          </AgentAppPanels>
        </AgentApp>
    </View>
  );
}

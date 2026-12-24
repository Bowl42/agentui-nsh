// Integrated source shell flow: real Composer, project picking, retained navigation and caller-owned pagination.
import { signal, View } from "nsh";
import { AgentTurn, Composer, composerText, type ComposerValue, AgentAppProject, AgentAppConversations, AgentAppProjectSection, AgentAppSidebar, AgentApp, AgentAppHeader, AgentAppStart, AgentAppDock, ProjectPicker } from "agentui-nsh";
import type { AppConversation, AppSidebarProject, AppCurrent, AppTarget } from "agentui/native";
import { Button, Text, ScrollArea, DropdownMenuItem } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = { thread: "flex-1 min-h-0", column: "w-full self-center p-4", heading: "flex-row items-center gap-2" };
const examples = (prefix: string, n: number): AppConversation[] =>
  Array.from({ length: n }, (_, i) => ({
    id: `${prefix}-${i}`,
    title: i === 0 ? `Review ${prefix}` : `${prefix} conversation ${i + 1}`,
  }));
export function ShellWorkflowStories() {
  const projects = signal<AppSidebarProject[]>([
    { id: "app", path: "~/code/app", conversations: examples("app", 12) },
    { id: "api", path: "~/code/api", hint: "cli", conversations: [] },
    { id: "archive", path: "~/code/archive", unavailable: "Offline" },
  ]);
  const loose = signal(examples("loose", 7)),
    current = signal<AppCurrent>({ conversation: "app-0" }),
    mode = signal("thread"),
    chosen = signal<string | null>("app"),
    value = signal<ComposerValue>([]),
    shown = signal(5),
    busy = signal(false),
    title = signal("Review app"),
    sent = signal("");
  let sequence = 0;
  const href = (target: AppTarget) =>
    "conversation" in target
      ? `#/c/${target.conversation}`
      : "project" in target
        ? `#/p/${target.project}`
        : "#/conversations";
  const navigate = (target: AppTarget) => {
    current.set(target);
    shown.set(5);
    if ("conversation" in target) {
      mode.set("thread");
      title.set(
        [...projects().flatMap((p) => p.conversations ?? []), ...loose()].find((c) => c.id === target.conversation)
          ?.title ?? "",
      );
    } else mode.set("list");
  };
  const start = (project?: string) => {
    chosen.set(project ?? null);
    title.set("New conversation");
    mode.set("new");
  };
  const active = () => projects().find((p) => p.id === (current().project ?? chosen())) ?? projects()[0]!;
  const rows = () => (current().noProject ? loose() : (active().conversations ?? []));
  const load = () => {
    busy.set(true);
    setTimeout(() => {
      shown.set(shown() + 5);
      busy.set(false);
    }, 1500);
  };
  const send = (next: ComposerValue) => {
    const text = composerText(next);
    if (!text) return;
    const row = { id: `created-${++sequence}`, title: text };
    if (chosen())
      projects.set(
        projects().map((p) => (p.id === chosen() ? { ...p, conversations: [row, ...(p.conversations ?? [])] } : p)),
      );
    else loose.set([row, ...loose()]);
    sent.set(text);
    value.set([]);
    current.set({ conversation: row.id });
    title.set(text);
    mode.set("thread");
  };
  return (
    <AgentApp
        sidebar={
          <AgentAppSidebar
            layout="tree"
            projects={projects()}
            conversations={loose()}
            current={current()}
            href={href}
            onSelect={navigate}
            onNewConversation={start}
            projectMenu={(project) => (
              <DropdownMenuItem onPress={() => navigate({ project: project.id })}>Open project</DropdownMenuItem>
            )}
            conversationMenu={(conversation) => (
              <DropdownMenuItem
                onPress={() =>
                  projects.set(
                    projects().map((project) => ({
                      ...project,
                      conversations: project.conversations?.filter((row) => row.id !== conversation.id),
                    })),
                  )
                }
              >
                Delete
              </DropdownMenuItem>
            )}
          />
        }
      >
        <AgentAppHeader
          title={title()}
          project={mode() === "thread" && chosen() ? projects().find((p) => p.id === chosen()) : undefined}
        />
        <If
          when={mode() === "list"}
          else={
            <If
              when={mode() === "new"}
              else={
                <>
                  <ScrollArea class={classes.thread}>
                    <View class={classes.column} style={{ maxWidth: 784 }} testID="workflow-column">
                      <Text>{sent() || "Review the example configuration."}</Text>
                      <AgentTurn
                        id="example-turn"
                        status="done"
                        duration="1s"
                        parts={[
                          { type: "content", id: "answer", content: <Text>The example is ready to review.</Text> },
                        ]}
                      />
                    </View>
                  </ScrollArea>
                  <AgentAppDock>
                    <Composer value={value()} onValueChange={value.set} onSubmit={send} />
                  </AgentAppDock>
                </>
              }
            >
              <AgentAppStart title="Start a conversation">
                <ProjectPicker projects={projects()} value={chosen()} onValueChange={chosen.set} />
                <Composer value={value()} onValueChange={value.set} onSubmit={send} />
              </AgentAppStart>
            </If>
          }
        >
          <If
            when={current().noProject}
            else={
              <AgentAppProject
                project={active()}
                conversations={rows().slice(0, shown())}
                href={href}
                onSelect={navigate}
                onNewConversation={start}
                loadingMore={busy()}
                onLoadMore={shown() < rows().length ? load : undefined}
              >
                <AgentAppProjectSection title="Instructions">
                  <Text>Keep examples small.</Text>
                </AgentAppProjectSection>
              </AgentAppProject>
            }
          >
            <AgentAppConversations
              conversations={rows().slice(0, shown())}
              href={href}
              onSelect={navigate}
              loadingMore={busy()}
              onLoadMore={shown() < rows().length ? load : undefined}
              actions={<Button onPress={() => start()}>New conversation</Button>}
            />
          </If>
        </If>
      </AgentApp>
  );
}
export const page: Page = {
  id: "shell-workflow-stories",
  title: "Shell Workflow Stories",
  group: "components",
  fill: true,
  render: ShellWorkflowStories,
};

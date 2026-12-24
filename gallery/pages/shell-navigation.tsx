// Source shell navigation edge cases with caller-owned creation and unassigned counts.
import { signal, View } from "nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
import { AgentAppSidebar, AgentApp, AgentAppHeader } from "agentui-nsh";
const classes = { content: "p-4 gap-2" };
export function ShellNavigation() {
  const mode = signal("Count only");
  const started = signal("Ready");
  return (
    <AgentApp
      sidebar={
        <If when={mode() !== "No path"}>
          <AgentAppSidebar
            projects={
              mode() === "Creation"
                ? [{ id: "app", path: "~/code/app", conversations: [{ id: "review", title: "Review example" }] }]
                : []
            }
            conversations={[]}
            conversationCount={mode() === "Count only" ? 3 : 0}
            href={() => "#/conversations"}
            current={{ conversation: "review" }}
            layout="tree"
            newConversationProject="none"
            onNewConversation={mode() === "Creation" ? (project) => started.set(project ?? "none") : undefined}
          />
        </If>
      }
    >
      <AgentAppHeader />
      <View class={classes.content}>
        <Each of={["Count only", "None", "Creation", "No path"]}>
          {(name) => <Button onPress={() => mode.set(name())}>{name()}</Button>}
        </Each>
        <Text>{started()}</Text>
      </View>
    </AgentApp>
  );
}
export const page: Page = {
  id: "shell-navigation",
  title: "Shell Navigation",
  group: "components",
  fill: true,
  render: () => <ShellNavigation />,
};

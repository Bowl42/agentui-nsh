// Composes project-page stories with native rows and caller-owned action callbacks.
import { signal, View } from "nsh";
import { Button, Text } from "agentui-nsh/ui";
import { ShellDemo } from "../shell-demo";
import { type Page, Section } from "../page";
import { AgentAppProject, AgentAppConversationList } from "agentui-nsh";
const classes = { example: "h-80", actions: "gap-3" };
function ProjectStates() {
  const result = signal("No action");
  return (
    <>
      <ShellDemo project />
      <Section title="Empty project alone">
        <View class={classes.example} testID="empty-project">
          <AgentAppProject
            project={{ id: "empty", path: "~/code/empty" }}
            conversations={[]}
            onNewConversation={(id) => result.set(`Started ${id}`)}
          />
        </View>
      </Section>
      <Section title="Unavailable project">
        <View class={classes.example} testID="unavailable-project">
          <AgentAppProject
            project={{ id: "offline", path: "~/code/offline", unavailable: "Directory unavailable" }}
            conversations={[]}
            onNewConversation={() => result.set("Unexpected start")}
          />
        </View>
      </Section>
      <Section title="Independent row actions">
        <View class={classes.actions} testID="action-rows">
          <AgentAppConversationList
            conversations={[{ id: "example", title: "Example conversation", description: "3 messages · 2 hours ago" }]}
            onSelect={(target) => result.set(`Selected ${"conversation" in target ? target.conversation : ""}`)}
            conversationActions={(row) => (
              <Button variant="ghost" onPress={() => result.set(`Pinned ${row.id}`)}>
                Pin example
              </Button>
            )}
          />
        </View>
        <Text testID="project-result">{result()}</Text>
      </Section>
      <Section title="Rows without navigation">
        <View testID="passive-rows">
          <AgentAppConversationList conversations={[{ id: "read-only", title: "Read-only example" }]} />
        </View>
      </Section>
    </>
  );
}
export const page: Page = {
  id: "agent-app-project",
  title: "Agent App Project",
  group: "components",
  render: ProjectStates,
};

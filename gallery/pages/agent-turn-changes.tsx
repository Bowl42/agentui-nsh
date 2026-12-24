// Shows source-compatible change disclosure, file summaries and source links with native unified diff rendering.
import { View, signal } from "nsh";
import { AgentTurnChanges, AgentTurnChangesProvider, AgentTurnChangesTrigger, AgentTurnSources } from "agentui-nsh";
import { parseUnifiedDiff } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { column: "w-full max-w-160 gap-6", example: "gap-3" };
const one =
  "--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1 +1,2 @@\n-export const ready = false;\n+export const ready = true;\n+export const name = 'acme';";
const several = one + "\n--- /dev/null\n+++ b/src/example.ts\n@@ -0,0 +1 @@\n+export const example = true;";
function Examples() {
  const opened = signal("");
  return (
    <View class={classes.column}>
      <Section title="Single file">
        <AgentTurnChanges diff={one} lines={3} />
      </Section>
      <Section title="Parsed single file">
        <AgentTurnChanges diff={parseUnifiedDiff(one)} testID="parsed-changes" />
      </Section>
      <Section title="Footer disclosure">
        <AgentTurnChangesProvider diff={several}>
          <View class={classes.example}>
            <Text>The example is ready.</Text>
            <AgentTurnChanges
              testID="changes-card"
              onOpen={opened.set}
              onViewAll={() => opened.set("all files")}
              current={opened()}
            />
            <AgentTurnChangesTrigger testID="changes-trigger" />
          </View>
        </AgentTurnChangesProvider>
        <Text>{`Opened: ${opened()}`}</Text>
      </Section>
      <Section title="Sources">
        <AgentTurnSources
          sources={[
            { href: "https://www.example.com/guide" },
            { href: "https://example.com/reference", title: "Example reference" },
          ]}
        />
      </Section>
      <Section title="Empty changes">
        <AgentTurnChangesProvider diff="">
          <AgentTurnChanges />
          <AgentTurnChangesTrigger />
        </AgentTurnChangesProvider>
        <Text tone="muted">No change summary is rendered for an empty diff.</Text>
      </Section>
    </View>
  );
}
export const page: Page = {
  id: "agent-turn-changes",
  title: "Agent turn changes",
  group: "components",
  render: Examples,
};

// Exercises native keyed turns, streaming completion, steers, failures and lazy steps from agentui stories.
import { signal, View } from "nsh";
import { AgentTurn, AgentTurnResult, Markdown, type AgentTurnHandle, type AgentTurnPart } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { Section, Row, type Page } from "../page";
const classes = { answer: "gap-2", page: "gap-6" };
export const page: Page = {
  id: "agent-turn",
  title: "Agent turn",
  group: "components",
  render: () => {
    let turn: AgentTurnHandle | undefined;
    const startedAt = Date.now();
    const status = signal<"running" | "done" | "stopped">("running");
    const text = signal("Checks passed. The acme example is ready.");
    const answer = (
      <View testID="turn-answer" class={classes.answer}>
        <Markdown streaming={status() === "running"}>{text()}</Markdown>
      </View>
    );
    const parts = (): AgentTurnPart[] => [
      {
        type: "reasoning",
        id: "thought",
        text: "**Checking the example**\n\nInspect the entry point.",
        status: "done",
        duration: "2s",
      },
      {
        type: "tool",
        id: "command",
        kind: "command",
        command: "node check.js",
        status: "done",
        output: "Read configuration\nFound entry\nChecked imports\nChecked types\nPASS\nDone in 1s",
      },
      { type: "content", id: "answer", content: answer },
    ];
    return (
      <View class={classes.page}>
        <Section title="Untouched work folds; opened work stays open">
          <Row>
            <Button testID="turn-finish" onPress={() => status.set("done")}>
              Finish
            </Button>
            <Button onPress={() => status.set("stopped")}>Stop</Button>
            <Button onPress={() => turn?.revealPart("command")}>Find command</Button>
            <Button onPress={() => text.set(text() + " All checks are complete.")}>Append text</Button>
          </Row>
          <AgentTurn
            id="live-turn"
            ref={(handle) => (turn = handle)}
            parts={parts()}
            status={status()}
            startedAt={startedAt}
            duration="4s"
          />
        </Section>
        <Section title="Completed thought without a redundant work heading">
          <AgentTurn
            id="completed-thought"
            status="done"
            duration="12s"
            defaultFolds={{ "completed-thought-detail": true }}
            parts={[
              {
                type: "reasoning",
                id: "completed-thought-detail",
                status: "done",
                duration: "12s",
                text: "The acme config combines the bundles.\n\nSam can split the cache helpers.",
              },
            ]}
          />
        </Section>
        <Section title="Steered and timed separately">
          <AgentTurn
            id="steered-turn"
            status="done"
            duration="8s"
            parts={[
              { type: "tool", id: "read-first", kind: "read", path: "src/app.ts", status: "done" },
              { type: "steer", id: "steer", content: "Keep the sample minimal.", before: "3s", duration: "5s" },
              {
                type: "tool",
                id: "write-next",
                kind: "edit",
                path: "src/app.ts",
                status: "done",
                added: 2,
                removed: 1,
              },
              { type: "content", id: "steered-answer", content: <Markdown>The sample is now smaller.</Markdown> },
            ]}
          />
        </Section>
        <Section title="Failed and disconnected">
          <AgentTurn
            id="failed-turn"
            status="error"
            parts={[
              {
                type: "tool",
                id: "failed-command",
                command: "node check.js",
                kind: "command",
                status: "error",
                exitCode: 1,
                output: "Error: sample missing",
              },
            ]}
          />
          <AgentTurn id="offline-turn" status="running" connection="offline" parts={[]} />
        </Section>
        <Section title="Subagent result">
          <AgentTurnResult>Checked the example and returned the relevant files.</AgentTurnResult>
        </Section>
      </View>
    );
  },
};

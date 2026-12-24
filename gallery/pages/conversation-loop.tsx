// Wires native MessageScroller and conversation controls into a timer-driven display loop.
import { effect, signal, View } from "nsh";
import {
  Composer,
  composerText,
  type ComposerValue,
  AgentTurn,
  AgentRequest,
  MessageError,
  UserMessage,
  UserMessageText,
  Markdown,
  type AgentTurnPart,
} from "agentui-nsh";
import { Button, MessageScroller, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = {
  root: "flex-1 min-h-0 gap-3",
  toolbar: "flex-row flex-wrap items-center gap-2",
  viewport: "flex-1 min-h-0",
  row: "gap-3 p-4",
};
const response =
  "The acme example is ready. The configuration is small, the checks passed, and the next step is your review.";
export const page: Page = {
  id: "conversation-loop",
  title: "Conversation loop",
  group: "components",
  fill: true,
  render: () => {
    const status = signal<"running" | "done" | "error" | "stopped">("running");
    const count = signal(8);
    const request = signal(false);
    const draft = signal<ComposerValue>([]);
    const history = signal<{ id: string; text: string; answer: string; status: "done" | "stopped" | "error" }[]>([]);
    const current = signal("Check the acme example and summarize the result.");
    let sequence = 0;
    effect(() => {
      if (status() !== "running") return;
      const timer = setInterval(() => {
        count.set(Math.min(response.length, count() + 4));
        if (count() >= response.length) status.set("done");
      }, 180);
      return () => clearInterval(timer);
    });
    const answer = (
      <View testID="loop-answer">
        <Markdown streaming={status() === "running"}>{response.slice(0, count())}</Markdown>
      </View>
    );
    const parts = (): AgentTurnPart[] => [
      { type: "tool", id: "loop-check", kind: "command", command: "node check.js", status: "done", output: "PASS" },
      { type: "content", id: "loop-content", content: answer },
    ];
    return (
      <View class={classes.root}>
        <View class={classes.toolbar}>
          <Button onPress={() => status.set("stopped")}>Stop</Button>
          <Button onPress={() => status.set("error")}>Fail</Button>
          <Button
            onPress={() => {
              count.set(8);
              status.set("running");
            }}
          >
            Restart
          </Button>
          <Text tone="muted">{status()}</Text>
        </View>
        <View class={classes.viewport}>
          <MessageScroller
            each={[...history().map((entry) => ({ id: entry.id })), { id: "user" }, { id: "agent" }, { id: "request" }]}
            keyExtractor={(item) => item.id}
            estimatedItemSize={180}
            testID="loop-scroller"
          >
            {(item) => (
              <View class={classes.row}>
                <Each of={history().filter((entry) => entry.id === item().id)}>
                  {(entry) => (
                    <View class={classes.root}>
                      <UserMessage>
                        <UserMessageText>{entry().text}</UserMessageText>
                      </UserMessage>
                      <AgentTurn
                        id={entry().id}
                        status={entry().status}
                        parts={[
                          {
                            type: "content",
                            id: `${entry().id}:answer`,
                            content: <Markdown>{entry().answer}</Markdown>,
                          },
                        ]}
                      />
                    </View>
                  )}
                </Each>
                <If when={item().id === "user"}>
                  <UserMessage>
                    <UserMessageText>{current()}</UserMessageText>
                  </UserMessage>
                </If>
                <If when={item().id === "agent"}>
                  <AgentTurn id="loop-turn" status={status()} parts={parts()} duration="5s" />
                  <If when={status() === "error"}>
                    <MessageError title="The connection ended" status="failed" onRetry={() => status.set("running")} />
                  </If>
                </If>
                <If when={item().id === "request"}>
                  <AgentRequest
                    title="Run the example?"
                    decision={request() ? { summary: "Allowed once" } : undefined}
                    actions={[
                      { label: "Allow once", onPress: () => request.set(true) },
                      { label: "Skip", variant: "ghost", onPress: () => request.set(true) },
                    ]}
                  />
                </If>
              </View>
            )}
          </MessageScroller>
        </View>
        <Composer
          testID="loop-composer"
          value={draft()}
          onValueChange={draft.set}
          status={status() === "running" ? "running" : "ready"}
          onStop={() => status.set("stopped")}
          onSubmit={(value) => {
            history.set([
              ...history(),
              {
                id: `previous-${++sequence}`,
                text: current(),
                answer: response.slice(0, count()),
                status: status() === "error" ? "error" : status() === "done" ? "done" : "stopped",
              },
            ]);
            current.set(composerText(value));
            draft.set([]);
            count.set(0);
            request.set(false);
            status.set("running");
          }}
        />
      </View>
    );
  },
};

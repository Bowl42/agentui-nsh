// Native start-room scrolling and dock placement; the caller owns sending and composer state.
import { View, signal } from "nsh";
import { Textarea, Text, Button } from "agentui-nsh/ui";
import type { Page } from "../page";
import { AgentAppStart, AgentAppDock } from "agentui-nsh";
const classes = {
  root: "flex-1 min-h-0",
  controls: "flex-row gap-2",
  short: "h-60",
  fill: "flex-1 min-h-0",
  composer: "gap-6",
  input: "h-24",
  tall: "h-32",
};
export function StartStories() {
  const mode = signal("Description"),
    sent = signal(false);
  const composer = () => (
    <>
      <If when={mode() === "Send"}>
        <Text tone="muted">Full access is on for this conversation</Text>
      </If>
      <Textarea
        testID="start-message"
        accessibilityLabel="Message"
        class={mode() === "Short" ? classes.tall : classes.input}
      />
      <If when={mode() === "Send"}>
        <Button onPress={() => sent.set(true)}>Send</Button>
      </If>
    </>
  );
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Each of={["Description", "Send", "Short"]}>
          {(m) => (
            <Button
              onPress={() => {
                mode.set(m());
                sent.set(false);
              }}
            >
              {m()}
            </Button>
          )}
        </Each>
      </View>
      <View class={mode() === "Short" ? classes.short : classes.fill} testID="start-frame">
        <If
          when={!sent()}
          else={
            <>
              <View class={classes.fill} />
              <AgentAppDock>
                <View class={classes.composer}>{composer()}</View>
              </AgentAppDock>
            </>
          }
        >
          <AgentAppStart title="What should we work on?" description="Ask a question, or drop files to start from.">
            {composer()}
          </AgentAppStart>
        </If>
      </View>
    </View>
  );
}
export const page: Page = {
  id: "start-stories",
  title: "Start Stories",
  group: "components",
  fill: true,
  render: StartStories,
};

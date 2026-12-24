// Source event pills and divider actions, isolated for desktop and phone geometry.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentEvent, MessageDivider, MessageDividerAction } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-4 bg-background", narrow: "w-full max-w-96" };
export const longTitle =
  "Acme deployment: checking readiness and cache health across every service before completing the rollout";
mount(() => {
  const opened = signal(0);
  return (
    <Window id="main" title="Events and dividers">
      <View class={classes.root} testID="page">
        <View testID="column">
          <AgentEvent testID="monitor" kind="monitor" title="Acme progress" time="14:32" />
        </View>
        <View class={classes.narrow} testID="narrow">
          <AgentEvent testID="long" kind="monitor" title={longTitle} time="14:33" />
        </View>
        <MessageDivider>Yesterday</MessageDivider>
        <MessageDivider
          icon="ArrowShrink02"
          action={
            <MessageDividerAction testID="summary" onPress={() => opened.set(opened() + 1)}>
              View summary
            </MessageDividerAction>
          }
        >
          Context compacted
        </MessageDivider>
        <MessageDivider testID="done" icon="ArrowShrink02">
          Context compacted · 120k → 18k tokens
        </MessageDivider>
        <MessageDivider testID="running" running icon="ArrowShrink02">
          Compacting context…
        </MessageDivider>
        <MessageDivider testID="failed" icon="Alert02">
          Context compaction failed · the summary exceeded the model’s context
        </MessageDivider>
        <Text>{`Opened ${opened()}`}</Text>
      </View>
    </Window>
  );
});

// Shows conversation events, a reachable action and the running state.
import { signal } from "nsh";
import { MessageDivider, MessageDividerAction } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
function Examples() {
  const count = signal(0);
  return (
    <>
      <Section title="Events">
        <MessageDivider>Yesterday</MessageDivider>
        <MessageDivider
          icon="ArrowShrink02"
          action={
            <MessageDividerAction testID="divider:summary" onPress={() => count.set(count() + 1)}>
              View summary
            </MessageDividerAction>
          }
        >
          Context compacted
        </MessageDivider>
        <MessageDivider icon="ArrowShrink02">Branched from an earlier message</MessageDivider>
        <Text>{`Opened ${count()}`}</Text>
      </Section>
      <Section title="Compaction">
        <MessageDivider icon="ArrowShrink02">Context compacted</MessageDivider>
        <MessageDivider testID="divider:running" running icon="ArrowShrink02">
          Compacting context…
        </MessageDivider>
        <MessageDivider icon="Alert02">Context compaction failed</MessageDivider>
      </Section>
    </>
  );
}
export const page: Page = {
  id: "message-divider",
  title: "Message divider",
  group: "components",
  render: () => <Examples />,
};

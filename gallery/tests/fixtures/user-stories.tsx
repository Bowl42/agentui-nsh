// Composes user messages with full-line folds, functional labels and caller-owned author disclosure.
import { mount, signal, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { UserMessage, UserMessageText, UserMessageCommand, MessageMention, MessageMentionLabel } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const prose = Array.from({ length: 24 }, () => "Acme sample line").join("\n");
function App() {
  const opened = signal("none"),
    expanded = signal(false),
    changes = signal(0);
  return (
    <Window id="user-stories" title="User stories">
      <Scroll class={rootClass}>
        <UserMessage testID="command-message">
          <UserMessageCommand testID="command">/compact</UserMessageCommand>
        </UserMessage>
        <UserMessage labels={{ author: "Reader" }} headingLevel={2}>
          <UserMessageText testID="long" onOpen={() => opened.set("reader")}>
            {prose}
          </UserMessageText>
        </UserMessage>
        <UserMessageText
          testID="labels"
          labels={{
            more: "Read all",
            less: "Read less",
            open: "Read separately",
            lines: (n) => `${n} rows`,
            words: (n) => `${n} terms`,
          }}
          onOpen={() => opened.set("custom")}
        >
          {prose}
        </UserMessageText>
        <MessageMention detail="12 pages" onPress={() => opened.set("spec")}>
          <MessageMentionLabel>spec.pdf</MessageMentionLabel>
        </MessageMention>
        <UserMessage
          testID="from"
          from={{ label: "Helper", summary: "\n First report\nSecond report" }}
          open={expanded()}
          onOpenChange={(next) => {
            expanded.set(next);
            changes.set(changes() + 1);
          }}
        >
          <UserMessageText>First report{"\n"}Second report</UserMessageText>
        </UserMessage>
        <Text>{`Opened ${opened()}; changes ${changes()}`}</Text>
      </Scroll>
    </Window>
  );
}
mount(App);

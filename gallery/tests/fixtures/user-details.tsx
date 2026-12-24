// Source user-message scenarios stay isolated so Tab begins at the expected action.
import { mount, View, Storage, signal } from "nsh";
import { Window } from "nsh/desktop";
import { UserMessage, UserMessageText, UserMessageFooter, UserMessageAction, MessageCommand } from "agentui-nsh";
import { Attachment, AttachmentMedia, AttachmentContent, AttachmentTitle, AttachmentDescription, AttachmentTrigger, Text, Icon } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-4 gap-4", column: "w-full max-w-188", end: "self-end" };
Storage.getItem("story").then((story) =>
  mount(() => {
    const action = signal("none");
    return (
      <Window id="user-details" title="User message details">
        <View testID="page" class={classes.root}>
          <View class={classes.column}>
            <If when={story === "grid"}>
              <UserMessage testID="message">
                <UserMessageText testID="bubble">
                  {"The acme build needs a careful review of the same dependency graph and cache configuration. ".repeat(
                    2,
                  )}
                </UserMessageText>
              </UserMessage>
            </If>
            <If when={story === "default"}>
              <UserMessage testID="message">
                <UserMessageText testID="bubble">Make the acme build faster.</UserMessageText>
                <UserMessageFooter testID="footer">
                  <Text>12:03</Text>
                  <UserMessageAction label="Edit" icon="PencilEdit02" onPress={() => action.set("edit")} />
                </UserMessageFooter>
              </UserMessage>
            </If>
            <If when={story === "command"}>
              <UserMessage>
                <UserMessageText testID="bubble">
                  <MessageCommand testID="command">/review</MessageCommand>
                  {" the acme page against the spec."}
                </UserMessageText>
              </UserMessage>
            </If>
            <If when={story === "pasted"}>
              <UserMessage>
                <Attachment testID="pasted" variant="filled" size="sm" class={classes.end}>
                  <AttachmentMedia testID="media">
                    <Icon name="Text" />
                  </AttachmentMedia>
                  <AttachmentContent>
                    <AttachmentTitle>Pasted text</AttachmentTitle>
                    <AttachmentDescription>4,812 lines · 212 KB · log</AttachmentDescription>
                  </AttachmentContent>
                  <AttachmentTrigger label="Open Pasted text" onPress={() => action.set("pasted")} />
                </Attachment>
                <UserMessageText>This is the full log. Find the first failure.</UserMessageText>
              </UserMessage>
            </If>
            <If when={story === "from"}>
              <UserMessage from={{ label: "Helper", summary: "First report\nSecond report" }}>
                <UserMessageText>First report{"\n"}Second report</UserMessageText>
                <UserMessageFooter>
                  <Text>12:03</Text>
                </UserMessageFooter>
              </UserMessage>
            </If>
          </View>
          <Text>{`Action: ${action()}`}</Text>
        </View>
      </Window>
    );
  }),
);

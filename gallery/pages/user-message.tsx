// Shows agentui user-message text, inline parts, authorship and controlled folds.
import { View, signal } from "nsh";
import { UserMessage, UserMessageText, UserMessageFooter, UserMessageAction, UserMessageCommand, MessageMention, MessageMentionLabel, MessageCommand, MessageLink, CopyButton } from "agentui-nsh";
import { Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle, AttachmentTrigger, Text, Icon } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { column: "w-full max-w-188 gap-6" };
const long = Array.from({ length: 24 }, (_, i) => `Example paragraph ${i + 1} for the acme project.`).join("\n");
function Examples() {
  const opened = signal("");
  const expanded = signal(false);
  return (
    <View class={classes.column}>
      <Section title="Short message">
        <UserMessage testID="user-short">
          <UserMessageText>Review the example changes.</UserMessageText>
          <UserMessageFooter>
            <Text size="xs" tone="muted">
              12:03
            </Text>
            <UserMessageAction label="Edit message" icon="PencilEdit02" onPress={() => opened.set("editor")} />
            <CopyButton value="Review the example changes." />
          </UserMessageFooter>
        </UserMessage>
      </Section>
      <Section title="Six-line fold">
        <UserMessage labels={{ author: "Reader" }} headingLevel={2}>
          <UserMessageText
            testID="user-long"
            open={expanded()}
            onOpenChange={expanded.set}
            onOpen={() => opened.set("reader")}
            actions={<CopyButton value={long} />}
            labels={{
              more: "Expand message",
              less: "Fold message",
              lines: (n) => `${n} total lines`,
              words: (n) => `${n} total words`,
            }}
          >
            {long}
          </UserMessageText>
        </UserMessage>
        <Text>{`Opened: ${opened()}`}</Text>
      </Section>
      <Section title="Mentions, commands and links">
        <UserMessage>
          <UserMessageText>
            <MessageCommand>/review</MessageCommand>
            {" the "}
            <MessageMention onPress={() => opened.set("file")} label="Open app.tsx">
              <Icon name="File01" size="sm" />
              <MessageMentionLabel>app.tsx</MessageMentionLabel>
            </MessageMention>
            {" file. Read "}
            <MessageLink href="https://example.com/guide" openWith="app" onOpen={() => opened.set("guide")}>
              example.com/guide
            </MessageLink>
          </UserMessageText>
        </UserMessage>
        <UserMessage>
          <UserMessageCommand>/compact</UserMessageCommand>
        </UserMessage>
      </Section>
      <Section title="Pasted text">
        <UserMessage>
          <Attachment variant="filled" size="sm">
            <AttachmentMedia>
              <Icon name="Text" />
            </AttachmentMedia>
            <AttachmentContent>
              <AttachmentTitle>Pasted text</AttachmentTitle>
              <AttachmentDescription>4,812 lines · 212 KB · log</AttachmentDescription>
            </AttachmentContent>
            <AttachmentTrigger label="Open Pasted text" onPress={() => opened.set("pasted text")} />
          </Attachment>
          <UserMessageText>Find the first failure in the full log.</UserMessageText>
        </UserMessage>
      </Section>
      <Section title="Another author">
        <UserMessage testID="user-from" from={{ label: "Helper", summary: "\n First report line\nSecond report line" }}>
          <UserMessageText>{"First report line\nSecond report line"}</UserMessageText>
          <UserMessageFooter>
            <Text size="xs" tone="muted">
              12:04
            </Text>
          </UserMessageFooter>
        </UserMessage>
      </Section>
    </View>
  );
}
export const page: Page = { id: "user-message", title: "User message", group: "components", render: Examples };

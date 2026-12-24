// Exercises the message wrapper with agentui-inspired variants and sample states.
import { Avatar, Message, MessageAvatar, MessageContent, MessageHeader, MessageFooter, MessageGroup, Bubble, BubbleContent, Text, Button } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "message",
  title: "Message",
  group: "ui",
  render: () => (
    <Section title="Aligned messages with metadata">
      <MessageGroup>
        {(["start", "end"] as const).map((align) => (
          <Message align={align}>
            <MessageAvatar>
              <Avatar name="acme" />
            </MessageAvatar>
            <MessageContent>
              <MessageHeader>acme</MessageHeader>
              <Bubble variant="muted" align={align}>
                <BubbleContent>Review the example application and share the results.</BubbleContent>
              </Bubble>
              <MessageFooter>
                <Text size="xs" tone="muted">
                  Just now
                </Text>
                <Button variant="ghost" size="xs">
                  Reply
                </Button>
              </MessageFooter>
            </MessageContent>
          </Message>
        ))}
        <Message>
          <MessageContent>
            <MessageHeader>acme</MessageHeader>
            <Bubble variant="ghost">
              <BubbleContent>A plain response with no surface.</BubbleContent>
            </Bubble>
          </MessageContent>
        </Message>
      </MessageGroup>
    </Section>
  ),
};

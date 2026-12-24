// Message compositions preserve author columns, footer actions and attached files.
// agentui's composition: a footer and a ghost bubble are read from the message's parts (no hasFooter/ghost props); a status Marker as role group with a polite live region; AttachmentAction a Button with its icon as a child.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  Message,
  MessageGroup,
  MessageAvatar,
  MessageContent,
  MessageHeader,
  MessageFooter,
  Bubble,
  BubbleContent,
  Avatar,
  AvatarFallback,
  Marker,
  MarkerContent,
  Spinner,
  Text,
  Button,
  IconButton,
  Attachment,
  Icon,
  AttachmentContent,
  AttachmentTitle,
  AttachmentDescription,
  AttachmentActions,
  AttachmentAction,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", column: "w-96 gap-3", columns: "flex-row gap-6" };
mount(() => {
  const undo = signal(0),
    good = signal(0),
    download = signal(0);
  return (
    <Window id="main" title="Message stories" defaultSize={{ width: 900, height: 850 }}>
      <View class={classes.root}>
        <View class={classes.columns}>
          <View class={classes.column}>
            <Message testID="sent" align="end">
              <MessageContent>
                <Bubble testID="sent-bubble" align="end" variant="muted">
                  <BubbleContent>Run the eval suite against the new model.</BubbleContent>
                </Bubble>
              </MessageContent>
            </Message>
            <Message testID="received">
              <MessageContent>
                <Bubble testID="received-bubble" variant="muted">
                  <BubbleContent>Starting the run.</BubbleContent>
                </Bubble>
              </MessageContent>
            </Message>
            {(["start", "end"] as const).map((align) => (
              <Message testID={`avatar-row-${align}`} align={align}>
                <MessageAvatar testID={`avatar-${align}`}>
                  <Avatar
                    accessibilityLabel={align === "start" ? "Agent" : "Sam"}
                    fallback={<AvatarFallback>{align === "start" ? "AG" : "SM"}</AvatarFallback>}
                  />
                </MessageAvatar>
                <MessageContent testID={`content-${align}`}>
                  <Bubble align={align} variant="muted">
                    <BubbleContent>{align === "start" ? "The build failed." : "Any idea?"}</BubbleContent>
                  </Bubble>
                </MessageContent>
              </Message>
            ))}
            <MessageGroup testID="group">
              <Message testID="group-first">
                <MessageAvatar />
                <MessageContent testID="group-first-content">
                  <Bubble variant="muted">
                    <BubbleContent>I checked the tool registry.</BubbleContent>
                  </Bubble>
                </MessageContent>
              </Message>
              <Message testID="group-second">
                <MessageAvatar>
                  <Avatar fallback={<AvatarFallback>AG</AvatarFallback>} />
                </MessageAvatar>
                <MessageContent testID="group-second-content">
                  <Bubble variant="muted">
                    <BubbleContent>Every tool declares its input schema.</BubbleContent>
                  </Bubble>
                </MessageContent>
              </Message>
            </MessageGroup>
            <Message>
              <Marker testID="checking" role="group" accessibilityLiveRegion="polite" accessibilityLabel="Checking the logs">
                <Spinner />
                <MarkerContent>Checking the logs...</MarkerContent>
              </Marker>
            </Message>
            <Message>
              <MessageContent>
                <MessageHeader>Sam</MessageHeader>
                <Bubble variant="ghost">
                  <BubbleContent>The search tool timed out after 30s.</BubbleContent>
                </Bubble>
              </MessageContent>
            </Message>
          </View>
          <View class={classes.column}>
            <Message testID="with-footer">
              <MessageAvatar testID="footer-avatar">
                <Avatar fallback={<AvatarFallback>AG</AvatarFallback>} />
              </MessageAvatar>
              <MessageContent testID="footer-content">
                <MessageHeader testID="header">Agent</MessageHeader>
                <Bubble variant="muted" testID="footer-bubble">
                  <BubbleContent>Three runs failed.</BubbleContent>
                </Bubble>
                <MessageFooter testID="footer">
                  <Text>Delivered</Text>
                  <Button size="xs" variant="ghost" onPress={() => undo.set(undo() + 1)}>
                    Undo
                  </Button>
                </MessageFooter>
              </MessageContent>
            </Message>
            <Message>
              <MessageContent>
                <Bubble variant="muted">
                  <BubbleContent>The install failed.</BubbleContent>
                </Bubble>
                <MessageFooter>
                  <IconButton label="Copy" icon="Copy01" />
                  <IconButton label="Good response" icon="ThumbsUp" onPress={() => good.set(good() + 1)} />
                  <IconButton label="Bad response" icon="ThumbsDown" />
                </MessageFooter>
              </MessageContent>
            </Message>
            <Message>
              <MessageContent>
                <Bubble variant="muted">
                  <BubbleContent>Here is the report.</BubbleContent>
                </Bubble>
                <Attachment testID="attachment">
                  <AttachmentContent>
                    <AttachmentTitle>eval-report.pdf</AttachmentTitle>
                    <AttachmentDescription>PDF · 2.4 MB</AttachmentDescription>
                  </AttachmentContent>
                  <AttachmentActions>
                    <AttachmentAction
                      accessibilityLabel="Download eval-report.pdf"
                      size="icon-sm"
                      onPress={() => download.set(download() + 1)}
                    >
                      <Icon name="Download01" />
                    </AttachmentAction>
                  </AttachmentActions>
                </Attachment>
              </MessageContent>
            </Message>
            <Text>Undo: {undo()}</Text>
            <Text>Good: {good()}</Text>
            <Text>Downloads: {download()}</Text>
          </View>
        </View>
      </View>
    </Window>
  );
});

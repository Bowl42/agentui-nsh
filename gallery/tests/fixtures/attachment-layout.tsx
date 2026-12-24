// Exercises attachment part-dependent sizing and native navigation semantics.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle, AttachmentTrigger, Text } from "agentui-nsh/ui";
const rootClass = "p-4 gap-4 bg-background flex-1";
const rowClass = "flex-row gap-4 items-start";
mount(() => {
  const destination = signal("None");
  return (
    <Window id="attachment-layout" title="Attachment layout">
      <View class={rootClass}>
        <Each of={["default", "sm", "xs"] as const}>
          {(size) => (
            <Attachment testID={size()} size={size()}>
              <AttachmentMedia testID={`${size()}-media`} />
              <AttachmentContent>
                <AttachmentTitle>{`${size()} attachment`}</AttachmentTitle>
              </AttachmentContent>
            </Attachment>
          )}
        </Each>
        <View class={rowClass}>
          <Attachment testID="vertical-media" orientation="vertical">
            <AttachmentMedia testID="vertical-media-box" />
          </Attachment>
          <Attachment testID="vertical-content" orientation="vertical">
            <AttachmentMedia testID="vertical-content-box" />
            <AttachmentContent>
              <AttachmentTitle>Report.pdf</AttachmentTitle>
            </AttachmentContent>
          </Attachment>
        </View>
        <Attachment testID="link">
          <AttachmentContent>
            <AttachmentTitle>Tool use guide</AttachmentTitle>
          </AttachmentContent>
          <AttachmentTrigger
            label="Open Tool use guide"
            href="#tool-use"
            openWith="app"
            onOpen={(e) => destination.set(e.href)}
          />
        </Attachment>
        <Text>{`Opened ${destination()}`}</Text>
        <Each of={["idle", "uploading", "processing", "error", "done"] as const}>
          {(state) => (
            <Attachment testID={state()} state={state()} progress={0.64}>
              <AttachmentMedia />
              <AttachmentContent>
                <AttachmentTitle>{`${state()} report.pdf`}</AttachmentTitle>
                <AttachmentDescription />
              </AttachmentContent>
            </Attachment>
          )}
        </Each>
      </View>
    </Window>
  );
});

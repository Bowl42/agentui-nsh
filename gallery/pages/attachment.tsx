// Exercises the attachment wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { Attachment, AttachmentMedia, AttachmentContent, AttachmentTitle, AttachmentDescription, AttachmentAction, AttachmentActions, AttachmentGroup, AttachmentTrigger, Icon, Text } from "agentui-nsh/ui";
import { type Page, Section, Row } from "../page";
export const page: Page = {
  id: "attachment",
  title: "Attachment",
  group: "ui",
  render: () => {
    const opened = signal(false);
    const retried = signal(false);
    return (
      <>
        <Section title="States">
          <AttachmentGroup>
            {(["idle", "uploading", "processing", "error", "done"] as const).map((state) => (
              <Attachment
                state={state === "error" && retried() ? "uploading" : state}
                progress={state === "uploading" ? 0.64 : undefined}
              >
                <AttachmentMedia />
                <AttachmentContent>
                  <AttachmentTitle>example.txt</AttachmentTitle>
                  <AttachmentDescription />
                </AttachmentContent>
                <If when={state === "error" && !retried()}>
                  <AttachmentActions>
                    <AttachmentAction icon="Refresh" label="Retry example.txt" onPress={() => retried.set(true)} />
                  </AttachmentActions>
                </If>
              </Attachment>
            ))}
          </AttachmentGroup>
        </Section>
        <Section title="Sizes and orientations">
          <Row>
            {(["default", "sm", "xs"] as const).map((size) => (
              <Attachment size={size} orientation="vertical">
                <AttachmentMedia>
                  <Icon name="File01" />
                </AttachmentMedia>
                <AttachmentContent>
                  <AttachmentTitle>example.txt</AttachmentTitle>
                  <AttachmentDescription>24 KB</AttachmentDescription>
                </AttachmentContent>
              </Attachment>
            ))}
          </Row>
        </Section>
        <Section title="Filled and tile">
          <Row>
            <Attachment variant="filled">
              <AttachmentMedia>
                <Icon name="File01" />
              </AttachmentMedia>
              <AttachmentContent>
                <AttachmentTitle>Pasted text</AttachmentTitle>
              </AttachmentContent>
              <AttachmentActions>
                <AttachmentAction icon="Copy01" label="Copy sample" onPress={() => opened.set(true)} />
              </AttachmentActions>
            </Attachment>
            <Attachment variant="tile">
              <AttachmentMedia>
                <Icon name="File01" />
              </AttachmentMedia>
              <AttachmentTrigger testID="attachment-open" label="Open example" onPress={() => opened.set(true)} />
            </Attachment>
          </Row>
          <Text>{opened() ? "Opened example" : "Ready"}</Text>
        </Section>
      </>
    );
  },
};

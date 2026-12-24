// Composes source attachment trigger, collection removal and preview-dialog stories.
import { mount, signal, View, Image, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Attachment, AttachmentGroup, AttachmentMedia, AttachmentContent, AttachmentTitle, AttachmentTrigger, AttachmentActions, AttachmentAction, Button, Dialog, Text } from "agentui-nsh/ui";
import picture from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
const imageClass = "w-full h-full";
const groupClass = "w-64";
const triggerClass = "absolute inset-0";
mount(() => {
  const ids = signal([1, 2, 3, 4, 5, 6]);
  const preview = signal<number | null>(null);
  let lastPreview = 1;
  const removed = signal(false);
  const focus = signal("");
  const downloaded = signal("");
  const refs = new Map<number, ViewRef>();
  return (
    <Window id="attachment-interactions" title="Attachment interactions">
      <View class={rootClass}>
        <AttachmentGroup testID="tiles" class={groupClass}>
          <Each of={ids()} key={(id) => id}>
            {(id) => (
              <Attachment testID={`tile-${id()}`} variant="tile">
                <AttachmentMedia testID={`picture-${id()}`} variant="image">
                  <Image src={picture} class={imageClass} />
                </AttachmentMedia>
                <AttachmentContent>
                  <AttachmentTitle>{`Screenshot ${id()}.png`}</AttachmentTitle>
                </AttachmentContent>
                <View class={triggerClass} onFocusIn={() => focus.set(`Screenshot ${id()}.png`)}>
                  <AttachmentTrigger
                    ref={(r) => refs.set(id(), r)}
                    label={`Screenshot ${id()}.png`}
                    onPress={() => {
                      lastPreview = id();
                      preview.set(id());
                    }}
                  />
                </View>
                <AttachmentActions testID={`actions-${id()}`}>
                  <AttachmentAction
                    label={`Remove Screenshot ${id()}.png`}
                    icon="Cancel01"
                    onPress={() => {
                      const old = ids();
                      const at = old.indexOf(id());
                      const next = old.filter((n) => n !== id());
                      ids.set(next);
                      refs.get(next[Math.min(at, next.length - 1)]!)?.focus();
                    }}
                  />
                </AttachmentActions>
              </Attachment>
            )}
          </Each>
        </AttachmentGroup>
        <AttachmentGroup testID="files" class={groupClass}>
          <Each of={[1, 2, 3]}>
            {(id) => (
              <Attachment class="w-64">
                <AttachmentMedia />
                <AttachmentContent>
                  <AttachmentTitle>{`Report ${id()}.pdf`}</AttachmentTitle>
                </AttachmentContent>
                <AttachmentActions>
                  <AttachmentAction
                    label={`Download Report ${id()}.pdf`}
                    icon="Download01"
                    onPress={() => downloaded.set(`Report ${id()}.pdf`)}
                  />
                </AttachmentActions>
              </Attachment>
            )}
          </Each>
        </AttachmentGroup>
        <If when={!removed()} else={<Button onPress={() => removed.set(false)}>Restore attachment</Button>}>
          <Attachment>
            <AttachmentContent>
              <AttachmentTitle>Guide</AttachmentTitle>
            </AttachmentContent>
            <AttachmentTrigger href="#guide" openWith="app" label="Open guide" />
            <AttachmentActions>
              <AttachmentAction label="Remove guide" icon="Cancel01" onPress={() => removed.set(true)} />
            </AttachmentActions>
          </Attachment>
        </If>
        <Text>{`Focused ${focus()}`}</Text>
        <Text>{`Downloaded ${downloaded()}`}</Text>
        <If when={preview() !== null}>
          <Dialog
            title={`Screenshot ${preview()}.png`}
            onOpenChange={(e) => {
              if (!e.open) {
                preview.set(null);
                setTimeout(() => refs.get(lastPreview)?.focus(), 0);
              }
            }}
          >
            <Text>Image preview</Text>
          </Dialog>
        </If>
      </View>
    </Window>
  );
});

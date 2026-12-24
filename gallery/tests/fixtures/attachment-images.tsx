// Exercises native attachment pictures and explicit tile failure descriptions.
import { mount, signal, View, Image } from "nsh";
import { Window } from "nsh/desktop";
import { Attachment, AttachmentMedia, AttachmentTrigger, AttachmentActions, AttachmentAction, Text, Spinner, Icon } from "agentui-nsh/ui";
import picture from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4 gap-4 items-start";
const imageClass = "w-full h-full";
const overlayClass = "absolute inset-0 items-center justify-center bg-background/50";
mount(() => {
  const loaded = signal(false);
  return (
    <Window id="attachment-images" title="Attachment images">
      <View class={rootClass}>
        <Attachment>
          <AttachmentMedia testID="horizontal-image" variant="image">
            <Image src={picture} class={imageClass} onLoad={() => loaded.set(true)} />
          </AttachmentMedia>
        </Attachment>
        <Attachment orientation="vertical">
          <AttachmentMedia testID="vertical-image" variant="image">
            <Image src={picture} class={imageClass} />
          </AttachmentMedia>
        </Attachment>
        <Attachment variant="tile" state="uploading">
          <AttachmentMedia variant="image">
            <Image src={picture} class={imageClass} />
          </AttachmentMedia>
          <View class={overlayClass}>
            <Spinner label="Uploading image" />
          </View>
          <AttachmentTrigger label="Uploading.png" description="Uploading · 64%" />
        </Attachment>
        <Attachment variant="tile" state="error">
          <AttachmentMedia variant="image">
            <Image src={picture} class={imageClass} />
          </AttachmentMedia>
          <View class={overlayClass}>
            <Icon name="Alert02" tone="destructive" />
          </View>
          <AttachmentTrigger label="Failed.png" description="Upload failed. Try again." />
          <AttachmentActions testID="failed-actions">
            <AttachmentAction icon="Refresh" label="Retry Failed.png" />
            <AttachmentAction icon="Cancel01" label="Remove Failed.png" />
          </AttachmentActions>
        </Attachment>
        <Text>{loaded() ? "Picture loaded" : "Waiting for picture"}</Text>
      </View>
    </Window>
  );
});

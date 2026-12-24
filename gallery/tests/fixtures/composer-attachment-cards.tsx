// Image uploads, file cards and a rich inline mention share one disabled-send draft.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const image =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aZ1cAAAAASUVORK5CYII=";
const labels = {
  reason: "Waiting for 1 upload",
  upload: "checkout.png",
  pasted: "Pasted text",
  detail: "214 lines · click to edit",
  failed: "recording.mov",
  error: "64 MB · over the 50 MB limit",
};
mount(() => {
  const value = signal<ComposerValue>([
      {
        type: "attachment",
        id: "upload",
        name: labels.upload,
        preview: image,
        mediaType: "image/png",
        state: "uploading",
        progress: 0.64,
      },
      { type: "attachment", id: "pasted", name: labels.pasted, detail: labels.detail },
      { type: "attachment", id: "failed", name: labels.failed, state: "error", detail: labels.error },
      "Why does ",
      { type: "mention", id: "checkout", trigger: "@", label: "checkout.tsx" },
      " re-render? See ",
      { type: "link", url: "https://example.com/issues/412", title: "example.com/…/issues/412" },
    ]),
    opened = signal("");
  return (
    <Window id="main" title="Attachment cards">
      <View class="p-4 gap-4">
        <Composer
          rich
          oneLine={false}
          attachmentVariant="tiles"
          value={value()}
          onValueChange={value.set}
          submitDisabled
          submitReason={labels.reason}
          onSubmit={() => {}}
          onOpenAttachment={(part) => opened.set(part.id)}
        />
        <Text>{`Opened: ${opened()}`}</Text>
      </View>
    </Window>
  );
});

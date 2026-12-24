// Editable native node views retain image, detail and upload state inside the ordered draft.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, composerText, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const image =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aZ1cAAAAASUVORK5CYII=";
const initial: ComposerValue = [
  "Make ",
  { type: "attachment", id: "hero", name: "hero.png", preview: image },
  "\nmatch ",
  { type: "attachment", id: "spec", name: "spec.pdf", detail: "12 pages" },
  " and ",
  { type: "link", url: "https://example.com/build", title: "Building for Production", detail: "example.com" },
  " and ",
  { type: "quote", source: "Copied text", text: "Use the short heading" },
  " keep ",
  { type: "link", url: "https://example.com/pricing", title: "Pricing" },
  ".",
];
mount(() => {
  const value = signal<ComposerValue>(initial),
    sent = signal(""),
    retried = signal(""),
    batches = signal(0);
  return (
    <Window id="main" title="Editable chips">
      <View class="p-4 gap-4">
        <Button
          onPress={() =>
            value.set([
              { type: "attachment", id: "upload", name: "mock-1.png", state: "uploading", progress: 0.62 },
              " with ",
              { type: "attachment", id: "failed", name: "demo.mov", state: "error", detail: "Too large · 48 MB" },
            ])
          }
        >
          Uploads
        </Button>
        <Button onPress={() => value.set([])}>Empty</Button>
        <Button
          onPress={() =>
            value.set([
              "One line\nthen ",
              ...[1, 2, 3, 4, 5].flatMap((n) => [{ type: "quote" as const, text: `Quote-${n}: release notes` }, " "]),
              "\nlast line",
            ])
          }
        >
          Lines
        </Button>
        <Text testID="border-color" class="text-border">
          Theme border
        </Text>
        <Composer
          rich
          attachmentPlacement="inline"
          value={value()}
          onValueChange={value.set}
          onSubmit={(next) => {
            sent.set(composerText(next));
            value.set([]);
          }}
          pickFiles={async () => [
            new File(["notes"], "notes.pdf", { type: "application/pdf" }),
            new File(["image"], "photo.png", { type: "image/png" }),
          ]}
          onAddFiles={(files) => {
            batches.set(batches() + 1);
            return files.map((file, i) => ({
              type: "attachment",
              id: `picked-${batches()}-${i}`,
              name: file.name,
              ...(file.type.startsWith("image/") ? { preview: image } : {}),
            }));
          }}
          onRetryAttachment={(part) => retried.set(part.id)}
          suggestions={[{ type: "mention", id: "app", label: "app.ts", trigger: "@" }]}
        />
        <Text>{`Batches: ${batches()}`}</Text>
        <Text>{`Sent: ${sent()}`}</Text>
        <Text>{`Retried: ${retried()}`}</Text>
        <Text>{`Draft: ${composerText(value())}`}</Text>
      </View>
    </Window>
  );
});

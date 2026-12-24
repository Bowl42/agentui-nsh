// Restored rich drafts keep duplicate mention identities and file/link order.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, composerText, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const restored: ComposerValue = [
  "Compare ",
  { type: "mention", id: "file", label: "app.ts", trigger: "@" },
  " with ",
  { type: "mention", id: "file", label: "app.ts", trigger: "@" },
  "\nfrom ",
  { type: "mention", id: "session", label: "Release notes", trigger: "#" },
  " and ",
  { type: "attachment", id: "pdf", name: "spec.pdf" },
  " per ",
  { type: "link", url: "https://example.com/guide", title: "Build guide" },
];
mount(() => {
  const value = signal<ComposerValue>(restored),
    opened = signal(""),
    sent = signal(""),
    retried = signal("");
  return (
    <Window id="main" title="Inline atoms">
      <View class="p-4 gap-4">
        <Button onPress={() => value.set(["Before ", { type: "attachment", id: "pdf", name: "spec.pdf" }, " after"])}>
          File draft
        </Button>
        <Button
          onPress={() =>
            value.set(["A ", { type: "link", url: "https://example.com/guide", title: "Build guide" }, " link"])
          }
        >
          Link draft
        </Button>
        <Button
          onPress={() =>
            value.set([
              { type: "attachment", id: "ready", name: "notes.pdf" },
              " ",
              { type: "attachment", id: "failed", name: "demo.mov", state: "error", detail: "Too large · 48 MB" },
            ])
          }
        >
          Failed draft
        </Button>
        <Composer
          rich
          attachmentPlacement="inline"
          value={value()}
          onValueChange={value.set}
          onRetryAttachment={(file) => retried.set(file.id)}
          onOpenAttachment={(file) => opened.set(file.id)}
          onOpenLink={(link) => opened.set(link.url)}
          onSubmit={(next) => sent.set(JSON.stringify(next))}
        />
        <Text testID="plain">{composerText(value())}</Text>
        <Text testID="custom">
          {composerText(value(), (part) =>
            part.type === "link" ? part.url : part.type === "quote" ? part.text : `[${part.id}]`,
          )}
        </Text>
        <Text>{`Opened: ${opened()}`}</Text>
        <Text>{`Retried: ${retried()}`}</Text>
        <If when={retried()}>
          <Text>{`Draft: ${JSON.stringify(value())}`}</Text>
        </If>
        <Text testID="sent">{sent()}</Text>
      </View>
    </Window>
  );
});

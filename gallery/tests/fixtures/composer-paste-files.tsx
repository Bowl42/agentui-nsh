// App-owned file records retain bytes and rejection results without uploading anything.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue, type ComposerActions } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]),
    accepted = signal(""),
    rejected = signal(""),
    body = signal(""),
    sent = signal("");
  const images = signal(false),
    pdf = signal(false),
    take = signal(false),
    plain = signal(false);
  const calls = signal(0);
  let sequence = 0,
    actions: ComposerActions | undefined;
  return (
    <Window id="main" title="Pasted files">
      <View class="p-4 gap-4">
        <View class="flex-row gap-2">
          <Button onPress={() => images.set(true)}>Images only</Button>
          <Button onPress={() => pdf.set(true)}>Images and PDF</Button>
          <Button onPress={() => take.set(true)}>App takes paste</Button>
          <Button onPress={() => plain.set(true)}>Plain editor</Button>
        </View>
        <Composer
          rich={!plain()}
          attachmentPlacement="inline"
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          actions={(next) => (actions = next)}
          accept={images() ? "image/*" : pdf() ? "image/*,.PDF" : undefined}
          error={rejected() ? `${rejected()} cannot be attached.` : undefined}
          pasteAsFile={{ minLength: 20 }}
          pickFiles={async () => [
            new File(["image"], "photo.png", { type: "image/png" }),
            new File(["pdf"], "spec.PDF", { type: "application/pdf" }),
            new File(["text"], "notes.txt", { type: "text/plain" }),
          ]}
          onAddFiles={async (files, denied) => {
            calls.set(calls() + 1);
            accepted.set(files.map((file) => file.name).join(","));
            rejected.set(denied.map((file) => file.name).join(","));
            body.set((await Promise.all(files.map((file) => file.text()))).join("|"));
            return files.map((file) => ({ type: "attachment", id: `file-${sequence++}`, name: file.name }));
          }}
          onPaste={(event) => {
            if (take()) {
              event.preventDefault();
              accepted.set("App handled paste");
            }
          }}
          onSubmit={(next) => sent.set(JSON.stringify(next))}
        />
        <Button onPress={() => actions?.pickFiles()}>Pick shortcut</Button>
        <Text testID={accepted() ? "accepted" : "pending"}>{`Accepted: ${accepted()}`}</Text>
        <Text>{`Rejected: ${rejected()}`}</Text>
        <Text>{`Body: ${body()}`}</Text>
        <Text>{`File batches: ${calls()}`}</Text>
        <Text testID="value">{JSON.stringify(value())}</Text>
        <Text testID="sent">{sent()}</Text>
      </View>
    </Window>
  );
});

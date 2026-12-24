// An indeterminate caller upload keeps the draft editable and explains why Send waits.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([
      { type: "attachment", id: "notes", name: "notes.txt", state: "uploading", progress: null },
      Array(12).fill("A draft line").join("\n"),
    ]),
    pending = signal(true),
    sent = signal(0),
    picked = signal(0);
  return (
    <Window id="main" title="Unknown upload">
      <View class="p-4 gap-4">
        <Composer
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          submitDisabled={pending()}
          submitReason="Waiting for 1 upload"
          onAttach={() => picked.set(picked() + 1)}
          onSubmit={() => sent.set(sent() + 1)}
        />
        <Button onPress={() => pending.set(false)}>Upload ready</Button>
        <Text>{`Sent: ${sent()}`}</Text>
        <Text>{`Picked: ${picked()}`}</Text>
      </View>
    </Window>
  );
});

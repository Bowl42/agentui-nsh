// Caller-owned recorder probes microphone gestures without accessing an audio device.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text, IconButton } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]),
    slow = signal(false),
    send = signal(false),
    cancel = signal(0),
    sent = signal(0);
  return (
    <Window id="main" title="Microphone holds">
      <View class="flex-1 p-4 gap-4">
        <Button onPress={() => slow.set(true)}>Slow startup</Button>
        <Button onPress={() => send.set(true)}>Send held takes</Button>
        <Button onPress={() => value.set(["hello world"])}>Restore draft</Button>
        <Text>{`Cancelled ${cancel()}`}</Text>
        <Text>{`Sent ${sent()}`}</Text>
        <View class="flex-1" />
        <Composer
          rich
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {
            sent.set(sent() + 1);
            value.set([]);
          }}
          tools={<IconButton icon="Settings01" label="Tools" onPress={() => {}} />}
          voiceInput={{
            live: true,
            transcript: "Spoken words",
            get submitOnFinish() {
              return send() ? "hold" : undefined;
            },
            onStart: async () => {
              if (slow()) await new Promise((r) => setTimeout(r, 800));
            },
            onFinish: () => "Spoken words",
            onCancel: () => cancel.set(cancel() + 1),
          }}
        />
      </View>
    </Window>
  );
});

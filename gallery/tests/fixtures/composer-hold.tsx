// Caller-owned recorder with observable start, cancel and submit counts; no microphone capture.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const enabled = signal(true),
    delay = signal(600);
  const limit = signal(false),
    slowFinish = signal(false),
    sentCount = signal(0);
  const value = signal<ComposerValue>(["Draft"]),
    starts = signal(0),
    cancels = signal(0),
    sent = signal(""),
    slow = signal(false);
  return (
    <Window id="main" title="Held dictation">
      <View class="flex-1 p-4 gap-4">
        <Button onPress={() => slow.set(!slow())}>Slow start</Button>
        <Button onPress={() => slowFinish.set(true)}>Slow finish</Button>
        <Button onPress={() => enabled.set(!enabled())}>Toggle holding</Button>
        <Button onPress={() => delay.set(900)}>Longer delay</Button>
        <Button onPress={() => limit.set(true)}>Short recording limit</Button>
        <Text>{`Starts: ${starts()}; Cancels: ${cancels()}`}</Text>
        <Text>{`Sent: ${sent()}`}</Text>
        <Text>{`Sent count: ${sentCount()}`}</Text>
        <View class="flex-1" />
        <Composer
          value={value()}
          onValueChange={value.set}
          holdToTalk={enabled()}
          holdToTalkDelay={delay()}
          onSubmit={(v, detail) => {
            sentCount.set(sentCount() + 1);
            sent.set(`${v.join("")}; talk=${detail.talk}`);
          }}
          voiceInput={{
            get maxDuration() {
              return limit() ? 2 : undefined;
            },
            onStart: async () => {
              starts.set(starts() + 1);
              if (slow()) await new Promise((r) => setTimeout(r, 1200));
            },
            onCancel: () => cancels.set(cancels() + 1),
            onFinish: async () => {
              if (slowFinish()) await new Promise((resolve) => setTimeout(resolve, 1500));
              return "Spoken words";
            },
            transcript: "Spoken words",
          }}
        />
      </View>
    </Window>
  );
});

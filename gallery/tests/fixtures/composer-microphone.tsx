// Caller-controlled microphone startup lets tests observe readiness without device access.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = { ready: "Keep microphone ready", finish: "Microphone opened" };
mount(() => {
  const value = signal<ComposerValue>([]);
  const ready = signal(false);
  const inputs = signal(false);
  const unnamed = signal(false);
  const input = signal("");
  const opened = signal(0);
  const duration = signal<number | undefined>(undefined);
  let resolve: (() => void) | undefined;
  return (
    <Window id="main" title="Microphone">
      <View class="p-4 gap-4">
        <Button onPress={() => ready.set(!ready())}>{labels.ready}</Button>
        <Button onPress={() => resolve?.()}>{labels.finish}</Button>
        <Button onPress={() => inputs.set(true)}>List microphones</Button>
        <Button
          onPress={() => {
            inputs.set(true);
            unnamed.set(true);
            input.set("unplugged");
          }}
        >
          Unnamed microphones
        </Button>
        <Text>{`Opened: ${opened()}`}</Text>
        <Text>{`Input: ${input()}`}</Text>
        <Button onPress={() => duration.set(53)}>Almost at limit</Button>
        <Button onPress={() => duration.set(60)}>Reach limit</Button>
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => value.set([])}
          voiceInput={{
            maxDuration: 60,
            get duration() {
              return duration();
            },
            get inputs() {
              return inputs()
                ? unnamed()
                  ? [
                      { id: "a", label: "" },
                      { id: "b", label: " " },
                    ]
                  : [
                      { id: "built-in", label: "Built-in microphone" },
                      { id: "usb", label: "USB headset" },
                      { id: "loopback", label: "Loopback audio" },
                    ]
                : undefined;
            },
            get input() {
              return input();
            },
            onInputChange: input.set,
            onInputsOpen: () => opened.set(opened() + 1),
            get ready() {
              return ready();
            },
            onStart: () =>
              new Promise<void>((done) => {
                resolve = done;
              }),
            onFinish: () => "check acme",
          }}
        />
      </View>
    </Window>
  );
});

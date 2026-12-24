// Submit controls share circular geometry while color follows send eligibility.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = { ready: "Ready", stop: "Streaming", empty: "Empty" };
mount(() => {
  const value = signal<ComposerValue>(["Hello"]),
    running = signal(false);
  return (
    <Window id="main" title="Submit appearance">
      <View class="p-4 gap-4">
        <View class="flex-row gap-2">
          <Button
            onPress={() => {
              running.set(false);
              value.set(["Hello"]);
            }}
          >
            {labels.ready}
          </Button>
          <Button onPress={() => running.set(true)}>{labels.stop}</Button>
          <Button
            onPress={() => {
              running.set(false);
              value.set([]);
            }}
          >
            {labels.empty}
          </Button>
        </View>
        <Composer
          value={value()}
          onValueChange={value.set}
          status={running() ? "running" : "ready"}
          onSubmit={() => {}}
          onStop={() => {}}
        />
        <Text class="text-primary">Primary reference</Text>
      </View>
    </Window>
  );
});

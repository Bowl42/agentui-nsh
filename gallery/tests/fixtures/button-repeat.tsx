import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Text } from "agentui-nsh/ui";

mount(() => {
  const count = signal(0);
  const other = signal(0);
  return (
    <Window id="main" title="Repeated presses">
      <View class="flex-row gap-2">
        <Button onPress={() => count.set(count() + 1)}>Increment</Button>
        <Button onPress={() => other.set(other() + 1)}>Other</Button>
        <Text>{`Counts ${count()} ${other()}`}</Text>
      </View>
    </Window>
  );
});

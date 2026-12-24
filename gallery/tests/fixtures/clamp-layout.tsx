// Exercises initial clipping, content replacement, width feedback and focus inside rich native children.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Clamp } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const lines = Array.from({ length: 40 }, (_, i) => `Sample line ${i + 1}`).join("\n");
function App() {
  let log: ViewRef | undefined;
  const first = signal<number | undefined>(undefined);
  const changed = signal(false),
    clamped = signal(false),
    transitions = signal(0);
  return (
    <View class={rootClass}>
      <View
        testID="initial"
        onLayout={(e) => {
          if (first() === undefined) first.set(e.bounds.size.height);
        }}
      >
        <Clamp testID="mount">{lines}</Clamp>
      </View>
      <Text testID="first">{`First height: ${first() ?? "pending"}`}</Text>
      <Button onPress={() => changed.set(true)}>Replace content</Button>
      <View testID="resizing" style={{ width: clamped() ? 340 : 300 }}>
        <Clamp
          testID="dynamic"
          onClampedChange={(value) => {
            if (value !== clamped()) transitions.set(transitions() + 1);
            clamped.set(value);
          }}
        >
          {changed() ? "A sample word ".repeat(35) : "Short"}
        </Clamp>
      </View>
      <Text>{`Fold transitions: ${transitions()}`}</Text>
      <Button onPress={() => log?.focus()}>Focus full log</Button>
      <Clamp testID="focus" text={`${lines}\nFull log`}>
        <Text>{lines}</Text>
        <Button
          ref={(r) => {
            log = r;
          }}
        >
          Full log
        </Button>
      </Clamp>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Clamp layout">
    <App />
  </Window>
));

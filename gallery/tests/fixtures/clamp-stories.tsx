// Wraps Clamp with measured plain lines, caller-owned folding and narrow count labels.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Clamp } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4",
  narrowClass = "w-44",
  wideClass = "w-120";
const prose = Array.from({ length: 12 }, () => "Acme sample line").join("\n");
function App() {
  const wide = signal(false);
  const open = signal(true),
    changes = signal(0);
  return (
    <View class={rootClass}>
      <Clamp testID="default" class={wideClass}>
        {prose}
      </Clamp>
      <Clamp testID="short">A short message.</Clamp>
      <Clamp
        testID="labels"
        class={wideClass}
        lines={2}
        labels={{
          more: "Read all lines",
          less: "Fold lines",
          lines: (n) => `${n} rows total`,
          words: (n) => `${n} terms`,
        }}
      >
        {prose}
      </Clamp>
      <Clamp
        testID="controlled"
        class={wideClass}
        open={open()}
        onOpenChange={(next) => {
          open.set(next);
          changes.set(changes() + 1);
        }}
      >
        {prose}
      </Clamp>
      <Text>{`${open() ? "Open" : "Closed"}; changes ${changes()}`}</Text>
      <Button onPress={() => wide.set(!wide())}>Resize counts</Button>
      <Clamp testID="narrow" class={wide() ? wideClass : narrowClass}>
        {prose}
      </Clamp>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Clamp stories">
    <App />
  </Window>
));

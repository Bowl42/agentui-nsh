// Wraps MessageOutline with explicit narrow-column geometry and the source no-pill policy.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MessageOutline } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
function App() {
  const ended = signal(0);
  return (
    <View class={rootClass}>
      <MessageOutline
        testID="outline"
        headings={[
          { id: "one", text: "Summary" },
          { id: "two", text: "Details" },
        ]}
        screens={5}
        below={2}
        side="pill"
        pill={false}
        onSelect={() => {}}
        onEnd={() => ended.set(ended() + 1)}
      />
      <Text>{`End jumps ${ended()}`}</Text>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Outline stories">
    <App />
  </Window>
));

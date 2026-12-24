// Wraps ConversationFind with caller-controlled visibility and source label overrides.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationFind } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
function App() {
  const open = signal(false),
    changes = signal(""),
    custom = signal(false);
  return (
    <View class={rootClass}>
      <Button onPress={() => open.set(true)}>External find</Button>
      <Button onPress={() => custom.set(true)}>Custom labels</Button>
      <Text>{`Changed ${changes()}`}</Text>
      <ConversationFind
        open={open()}
        onOpenChange={(next) => {
          changes.set(String(next));
          open.set(next);
        }}
        items={[
          { id: "one", text: "acme amberneedle" },
          { id: "two", text: "acme second" },
        ]}
        labels={
          custom()
            ? {
                find: "Search messages",
                previous: "Earlier hit",
                next: "Later hit",
                close: "Close finder",
                count: (i, n) => `${i} among ${n}`,
                none: "Nothing found",
              }
            : undefined
        }
      />
    </View>
  );
}
mount(() => (
  <Window id="main" title="Find stories">
    <App />
  </Window>
));

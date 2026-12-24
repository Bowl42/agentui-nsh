// A caller-owned offline frame records remote input without network or filesystem access.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { BrowserRemotePage, type BrowserRemoteInput } from "agentui-nsh";
import { Input, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", page: "flex-1 bg-muted", events: "h-20" };
mount(() => {
  const events = signal<BrowserRemoteInput[]>([]);
  return (
    <Window id="main" title="Remote input">
      <View class={classes.root}>
        <BrowserRemotePage
          title="Browser"
          remote={{
            caret: { x: 40, y: 120, width: 1, height: 20 },
            frame: { width: 800, height: 480, ready: true, surface: <View class={classes.page} /> },
          }}
          onInput={(event) => events.set([...events(), event])}
        />
        <Input testID="outside-input" accessibilityLabel="Outside remote page" />
        <Text testID="events" class={classes.events}>
          {JSON.stringify(
            events()
              .filter((e) => e.type !== "resize" && e.type !== "pointer")
              .map((e) =>
                e.type === "paste"
                  ? { ...e, files: e.files.map((f) => ({ name: f.name, type: f.type, size: f.size })) }
                  : e,
              ),
          )}
        </Text>
      </View>
    </Window>
  );
});

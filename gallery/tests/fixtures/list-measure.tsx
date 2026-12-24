// Native list measurement exercises content changes, reading size and fractional row heights.
import { mount, View, signal, setTheme, token } from "nsh";
import { Window } from "nsh/desktop";
import theme from "../../../theme.json";
// The list is the Rust one (nsh's virtualized list, through its TSX face).
import { VirtualList, type VirtualListActions } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-2", tools: "flex-row gap-2", row: "px-2 py-2", list: "flex-1 min-h-0" };
mount(() => {
  const notes = signal(true),
    fractional = signal(false);
  let actions: VirtualListActions | undefined;
  return (
    <Window id="main" title="Measured list">
      <View class={classes.root}>
        <View class={classes.tools}>
          <Button onPress={() => notes.set(!notes())}>{notes() ? "Hide notes" : "Show notes"}</Button>
          <Button
            onPress={() =>
              setTheme({
                cssVars: {
                  ...theme.cssVars,
                  theme: {
                    ...theme.cssVars.theme,
                    "text-sm": token("text-sm") * 1.5,
                    "leading-sm": token("leading-sm") * 1.5,
                  },
                },
              })
            }
          >
            Large text
          </Button>
          <Button onPress={() => fractional.set(true)}>Fractional</Button>
          <Button onPress={() => actions?.scrollToKey("480")}>Row 480</Button>
          <Button onPress={() => actions?.scrollToKey("0")}>Start</Button>
        </View>
        <VirtualList
          testID="measured-list"
          label="Rows"
          items={Array.from({ length: fractional() ? 500 : 10000 }, (_, i) => i)}
          getKey={String}
          estimateSize={40}
          actionsRef={(value) => {
            actions = value;
          }}
          renderItem={(item) => (
            <View testID={`row-${item()}`} class={classes.row} style={fractional() ? { height: 41.488 } : undefined}>
              <Text>{`Row ${item()}`}</Text>
              <If when={!fractional() && notes()}>
                <Text tone="muted">
                  {item() % 7 === 0
                    ? "A longer description wraps when the list narrows and changes the height of this item."
                    : "A short description."}
                </Text>
              </If>
            </View>
          )}
        />
      </View>
    </Window>
  );
});

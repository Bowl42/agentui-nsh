// Regular grid stories exercise native recycling, keyboard focus and paginated callbacks.
import { mount, View, signal, setTheme, token } from "nsh";
import theme from "../../../theme.json";
import { Window } from "nsh/desktop";
import { VirtualGrid, type VirtualGridActions } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-2", controls: "flex-row gap-2", grid: "flex-1 min-h-0", tile: "p-2 bg-muted" };
mount(() => {
  const width = signal(800),
    count = signal(200),
    batch = signal(0),
    loads = signal(0),
    pages = signal(false),
    hidden = signal(false),
    query = signal(""),
    focused = signal("");
  let actions: VirtualGridActions | undefined;
  const items = () => Array.from({ length: count() }, (_, i) => i).filter((i) => String(i).includes(query()));
  return (
    <Window id="main" title="Grid stories">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button onPress={() => actions?.scrollToKey(String(items().at(-1)))}>End</Button>
          <Button onPress={() => actions?.scrollToKey("0")}>Start</Button>
          <Button onPress={() => batch.set(batch() + 1)}>Reload</Button>
          <Button
            onPress={() => {
              pages.set(true);
              count.set(60);
              loads.set(0);
            }}
          >
            Pages
          </Button>
          <Button onPress={() => width.set(400)}>Narrow</Button>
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
          <Button onPress={() => width.set(800)}>Wide</Button>
          <Button onPress={() => hidden.set(!hidden())}>{hidden() ? "Show" : "Hide"}</Button>
        </View>
        <Input testID="grid-filter" accessibilityLabel="Filter" value={query()} onChange={(e) => query.set(e.value)} />
        <Text>{`Loads ${loads()}; focused ${focused()}`}</Text>
        <View class={classes.grid} style={{ width: width(), display: hidden() ? "none" : "flex" }}>
          <VirtualGrid
            items={items()}
            getKey={String}
            estimateSize={80}
            testID="story-grid"
            minItemWidth={140}
            // The TSX library's padding (agentui's default is none); the tests measure its geometry.
            padding={8}
            endKey={batch()}
            actionsRef={(ref) => (actions = ref)}
            onFocusKey={focused.set}
            onEndReached={() => {
              loads.set(loads() + 1);
              if (pages()) count.set(count() + 60);
            }}
            renderItem={(item) => (
              <View class={classes.tile} style={{ height: 64 + (item() % 3) * 8 }}>
                <Text testID={`caption:${item()}`}>{`Tile ${item()}`}</Text>
              </View>
            )}
          />
        </View>
      </View>
    </Window>
  );
});

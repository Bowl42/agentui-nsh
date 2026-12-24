// Irregular grid fixtures keep source aspect ratios and full-width group headings.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { VirtualGrid } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 gap-2 p-4", tile: "bg-muted p-2", grid: "flex-1" };
type Row = { id: string; heading?: string; ratio: number };
mount(() => {
  const viewable = signal<string[]>([]);
  const headings = signal(false),
    focused = signal("");
  const items = (): Row[] =>
    headings()
      ? [
          { id: "today", heading: "Today", ratio: 1 },
          ...Array.from({ length: 6 }, (_, i) => ({ id: String(i), ratio: 1 })),
          { id: "yesterday", heading: "Yesterday", ratio: 1 },
          ...Array.from({ length: 5 }, (_, i) => ({ id: String(i + 6), ratio: 1 })),
        ]
      : Array.from({ length: 200 }, (_, i) => ({ id: String(i), ratio: i === 3 ? 3 : 1 + (i % 3) * 0.5 }));
  return (
    <Window id="main" title="Irregular grid">
      <View class={classes.root}>
        <Button onPress={() => headings.set(!headings())}>Headings</Button>
        <Text testID="focused">{focused()}</Text>
        <Text testID="viewable">{viewable().join(",")}</Text>
        <View class={classes.grid} style={{ width: 640 }}>
          <VirtualGrid
            testID="irregular-grid"
            // The TSX library's width and padding (agentui's are 160 and none); the tests measure its geometry.
            minItemWidth={140}
            padding={8}
            onViewableItemsChange={(info) => viewable.set(info.viewableItems.map((item) => item.key))}
            items={items()}
            getKey={(item) => item.id}
            layout={headings() ? "grid" : "masonry"}
            fullWidth={(item) => !!item.heading}
            estimateHeight={(item, width) => (item.heading ? 28 : width * item.ratio)}
            onFocusKey={(key) => focused.set(key)}
            renderItem={(item) => (
              <View
                class={classes.tile}
                style={{
                  height: item().heading ? 28 : undefined,
                  aspectRatio: item().heading ? undefined : 1 / item().ratio,
                }}
              >
                <Text>{item().heading ?? `Tile ${item().id}`}</Text>
              </View>
            )}
          />
        </View>
      </View>
    </Window>
  );
});

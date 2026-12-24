// Gallery shows the native virtual grid and its supported interaction states.
import { View, signal } from "nsh";
import { VirtualGrid, type VirtualGridActions } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
const tile = "h-16 p-3 bg-muted rounded-(--radius-md)";
export const page: Page = {
  id: "virtual-grid",
  title: "Virtual grid",
  group: "components",
  render: () => {
    const masonry = signal(false);
    const batch = signal(0),
      loads = signal(0);
    const items = Array.from({ length: 240 }, (_, i) => ({ id: String(i), name: `Tile ${i + 1}` }));
    let actions: VirtualGridActions | undefined;
    return (
      <View class={frame}>
        <Button onPress={() => masonry.set(!masonry())}>{masonry() ? "Regular grid" : "Masonry"}</Button>
        <Button onPress={() => actions?.focusKey("239")}>Jump to last</Button>
        <Button onPress={() => batch.set(batch() + 1)}>Reload page</Button>
        <Text>{`Page requests: ${loads()}`}</Text>
        <VirtualGrid
          items={items}
          layout={masonry() ? "masonry" : "grid"}
          estimateHeight={(item) => 64 + (Number(item.id) % 3) * 32}
          endKey={batch()}
          onEndReached={() => loads.set(loads() + 1)}
          getKey={(item) => item.id}
          actionsRef={(value) => {
            actions = value;
          }}
          estimateSize={64}
          renderItem={(item) => (
            <View class={tile} style={{ height: masonry() ? 64 + (Number(item().id) % 3) * 32 : 64 }}>
              <Text>{item().name}</Text>
            </View>
          )}
        />
      </View>
    );
  },
};

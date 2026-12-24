// Gallery shows the native virtual list and its supported interaction states.
import { View, signal } from "nsh";
import { VirtualList, type VirtualListActions } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-120 gap-2";
const row = "px-3 justify-center";
const heights = ["h-8", "h-10", "h-12"];
const controls = "flex-row gap-2";
export const page: Page = {
  id: "virtual-list",
  title: "Virtual list",
  group: "components",
  render: () => {
    const items = Array.from({ length: 10000 }, (_, i) => ({ id: String(i), name: `Item ${i + 1}` }));
    let actions: VirtualListActions | undefined;
    const result = signal("");
    const hidden = signal(false),
      filter = signal("");
    return (
      <View class={frame}>
        <View class={controls}>
          <Button onPress={() => hidden.set(!hidden())}>{hidden() ? "Show" : "Hide"}</Button>
          <Input
            testID="list-filter"
            accessibilityLabel="Filter"
            value={filter()}
            onValueChange={(e) => filter.set(e.value)}
          />
        </View>
        <Button onPress={() => actions?.scrollToKey("9999")}>Jump to last</Button>
        <Button onPress={() => actions?.scrollToKey("4999")}>Go to item 5000</Button>
        <Button onPress={() => result.set(actions?.scrollToKey("missing") ? "Found" : "No such item.")}>
          Go to missing item
        </Button>
        <Text>{result()}</Text>
        <VirtualList
          testID="virtual-items"
          items={items.filter((item) => item.name.includes(filter()))}
          class={hidden() ? "hidden" : undefined}
          getKey={(item) => item.id}
          actionsRef={(value) => {
            actions = value;
          }}
          estimateSize={32}
          renderItem={(item, index) => <Text class={`${row} ${heights[index() % 3]}`}>{item().name}</Text>}
        />
      </View>
    );
  },
};

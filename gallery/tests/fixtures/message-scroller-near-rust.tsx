import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, MessageScroller, MessageScrollerNear, Text, type MessageScrollerHandle } from "agentui-nsh/ui";
const items = Array.from({ length: 40 }, (_, i) => `m${i}`);
mount(() => {
  const near = signal<Record<string, boolean>>({});
  const ever = signal<Record<string, boolean>>({});
  let scroller: MessageScrollerHandle | undefined;
  return (
    <Window id="message-scroller-near" title="Near" defaultSize={{ width: 600, height: 800 }}>
      <View class="flex-1">
        <View class="h-[200px] flex-row gap-2">
          <Button testID="top" onPress={() => scroller?.scrollToStart()}>
            Top
          </Button>
          <Text testID="near">
            {Object.keys(near())
              .filter((k) => near()[k])
              .sort((a, b) => +a.slice(1) - +b.slice(1))
              .join(",")}
          </Text>
          <Text testID="ever">
            {Object.keys(ever())
              .sort((a, b) => +a.slice(1) - +b.slice(1))
              .join(",")}
          </Text>
        </View>
        <MessageScroller
          ref={(h) => (scroller = h)}
          each={items}
          keyExtractor={(item) => item}
          estimatedItemSize={200}
          class="h-[600px] flex-none"
        >
          {(item) => (
            <MessageScrollerNear
              id={item()}
              margin={400}
              onNearChange={(value, id) => {
                near.set({ ...near(), [id!]: value });
                if (value) ever.set({ ...ever(), [id!]: true });
              }}
            >
              <View class="h-[200px]">
                <Text>{item()}</Text>
              </View>
            </MessageScrollerNear>
          )}
        </MessageScroller>
      </View>
    </Window>
  );
});

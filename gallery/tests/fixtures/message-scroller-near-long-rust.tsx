import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, MessageScroller, MessageScrollerNear, Text, type MessageScrollerHandle } from "agentui-nsh/ui";
mount(() => {
  const near = signal<Record<string, boolean>>({});
  const report = (value: boolean, id: string | undefined) => near.set({ ...near(), [id!]: value });
  let scroller: MessageScrollerHandle | undefined;
  return (
    <Window id="message-scroller-near-long" title="Near long" defaultSize={{ width: 600, height: 800 }}>
      <View class="flex-1">
        <View class="h-[200px] flex-row gap-2">
          <Button testID="end" onPress={() => scroller?.scrollToEnd()}>
            End
          </Button>
          <Text testID="near">
            {Object.keys(near())
              .filter((k) => near()[k])
              .sort()
              .join(",")}
          </Text>
          <MessageScrollerNear id="outside" onNearChange={report} />
        </View>
        <MessageScroller
          ref={(h) => (scroller = h)}
          each={["turn"]}
          keyExtractor={(item) => item}
          initialPosition="start"
          class="h-[600px] flex-none"
        >
          {() => (
            <View class="h-[4000px]">
              <MessageScrollerNear id="first" onNearChange={report}>
                <View class="h-[100px]" />
              </MessageScrollerNear>
              <View class="h-[3700px]" />
              <MessageScrollerNear id="last" onNearChange={report}>
                <View class="h-[100px]" />
              </MessageScrollerNear>
            </View>
          )}
        </MessageScroller>
      </View>
    </Window>
  );
});

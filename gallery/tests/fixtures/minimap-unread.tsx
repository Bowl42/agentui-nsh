// Restores the caller's first unseen turn and supplies its new-message count beside the map.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationMinimap } from "agentui-nsh";
import { MessageScroller, type MessageScrollerHandle } from "agentui-nsh/ui";
import { Button, Text } from "agentui-nsh/ui";
const classes = {
  root: "flex-1 bg-background p-3 flex-row gap-3",
  main: "flex-1 min-w-0",
  row: "h-32 p-3 gap-2",
  rail: "gap-3",
};
const items = Array.from({ length: 12 }, (_, i) => ({ id: `turn-${i}`, label: `Turn ${i + 1}` }));
mount(() => {
  const active = signal("turn-7"),
    atEnd = signal(false),
    handle = signal<MessageScrollerHandle | null>(null);
  return (
    <Window id="unread-map" title="Unseen conversation">
      <View class={classes.root}>
        <View class={classes.main}>
          <MessageScroller
            testID="messages"
            each={items}
            keyExtractor={(item) => item.id}
            initialPosition={{ id: "turn-7", offset: 0 }}
            ref={handle.set}
            onPositionChange={(state) => {
              atEnd.set(state.atEnd);
              active.set(state.atEnd ? "turn-11" : (state.position?.id ?? "turn-7"));
            }}
          >
            {(item) => (
              <View class={classes.row} testID={item().id}>
                <If when={item().id === "turn-7"}>
                  <Text>New</Text>
                </If>
                <Text>{item().label}</Text>
              </View>
            )}
          </MessageScroller>
          <Button onPress={() => handle()?.scrollToEnd()}>{atEnd() ? "Scroll to end" : "Scroll to end · 5 new"}</Button>
        </View>
        <View class={classes.rail}>
          <ConversationMinimap
            items={items}
            activeId={active()}
            scroller={handle() ?? undefined}
            onSelect={active.set}
          />
        </View>
      </View>
    </Window>
  );
});

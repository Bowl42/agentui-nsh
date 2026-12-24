// Integrates explicit minimap placement with AgentApp and the keyed native message scroller.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationMinimap, AgentApp } from "agentui-nsh";
import { Button, Text, MessageScroller, type MessageScrollerHandle } from "agentui-nsh/ui";
const classes = {
  root: "flex-1 bg-background",
  toolbar: "flex-row gap-2 p-3",
  body: "flex-1 min-h-0 flex-row gap-3 p-3",
  column: "flex-1 min-w-0",
  margin: "w-48 gap-3 shrink-0",
  details: "h-32 bg-muted p-3 rounded-(--radius-lg)",
  row: "h-32 p-3 gap-2",
  sidebar: "p-4",
  start: "w-8 shrink-0",
};
const items = Array.from({ length: 12 }, (_, i) => ({
  id: `turn-${i}`,
  label: `Turn ${i + 1}`,
  reply: `Acme reply ${i + 1}`,
  kind: i === 4 ? ("error" as const) : ("message" as const),
}));
mount(() => {
  const active = signal("turn-11"),
    details = signal(true),
    side = signal<"start" | "end">("end"),
    width = signal(0),
    handle = signal<MessageScrollerHandle | null>(null);
  const map = () => (
    <ConversationMinimap
      testID="map"
      items={items}
      activeId={active()}
      side={side()}
      visible={width() >= 960}
      scroller={handle() ?? undefined}
      onSelect={active.set}
    />
  );
  return (
    <Window id="minimap-shell" title="Map in AgentApp">
      <AgentApp
        sidebar={
          <View class={classes.sidebar} testID="sidebar">
            <Text>Acme</Text>
          </View>
        }
      >
        {/* In agentui, AgentAppColumn is capped at 784pt (max-w-column) while the minimap lives in
            the spare margin beside the column; measuring the full main area keeps the margin visible. */}
        <View class={classes.root} onLayout={(e) => width.set(e.bounds.size.width)}>
            <View class={classes.toolbar}>
              <Button onPress={() => details.set(!details())}>Details</Button>
              <Button onPress={() => side.set(side() === "end" ? "start" : "end")}>Switch side</Button>
            </View>
            <View class={classes.body} testID="body">
              <If when={side() === "start"}>
                <View class={classes.start}>{map()}</View>
              </If>
              <View class={classes.column} testID="column">
                <MessageScroller
                  testID="messages"
                  each={items}
                  keyExtractor={(item) => item.id}
                  ref={handle.set}
                  initialPosition="end"
                  onPositionChange={(state) => active.set(state.atEnd ? "turn-11" : (state.position?.id ?? "turn-0"))}
                >
                  {(item) => (
                    <View class={classes.row} testID={`message:${item().id}`}>
                      <Text>{item().label}</Text>
                      <Text>{item().reply}</Text>
                    </View>
                  )}
                </MessageScroller>
              </View>
              <If when={side() === "end"}>
                <View class={classes.margin}>
                  <If when={details()}>
                    <View class={classes.details} role="region" accessibilityLabel="Details" testID="details">
                      <Text>Conversation details</Text>
                    </View>
                  </If>
                  {map()}
                </View>
              </If>
            </View>
          </View>
      </AgentApp>
    </Window>
  );
});

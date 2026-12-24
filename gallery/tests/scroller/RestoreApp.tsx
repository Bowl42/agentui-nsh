// Wraps MessageScroller with controls that exercise restoration and earlier history.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Button,
  MessageScroller,
  Text,
  type MessageScrollerHandle,
  type MessageScrollerPosition,
} from "agentui-nsh/ui";

const layoutClass1 = "flex-1 bg-background";
const layoutClass2 = "flex-row gap-2 p-2";
const layoutClass3 = "p-4";
const items = Array.from({ length: 80 }, (_, i) => ({
  id: `sample-${i}`,
  text: `Sample ${i}. ${"Sample paragraph. ".repeat(1 + (i % 8))}`,
}));
function Example() {
  const rows = signal(items);
  const loaded = signal(false);
  const mounted = signal(true);
  const position = signal<MessageScrollerPosition | null>(null);
  const saved = signal<MessageScrollerPosition | null>(null);
  let handle: MessageScrollerHandle;
  return (
    <View class={layoutClass1}>
      <View class={layoutClass2}>
        <Button
          onPress={async () => {
            saved.set(await handle.measureScrollPosition());
            mounted.set(false);
          }}
        >
          Save and leave
        </Button>
        <Button onPress={() => mounted.set(true)}>Return</Button>
        <Button onPress={() => handle.scrollToMessage("sample-20", { offset: 17 })}>Go to message</Button>
        <Button onPress={() => handle.scrollToEnd()}>To end</Button>
        <Button onPress={() => handle.scrollToStart()}>To start</Button>
      </View>
      <Text>{loaded() ? "History loaded" : "History available"}</Text>
      <Text>{`position ${JSON.stringify(position())}`}</Text>
      <If when={mounted()}>
        <MessageScroller
          each={rows()}
          onLoadMoreAtStart={() => {
            if (!loaded()) {
              loaded.set(true);
              rows.set([
                ...Array.from({ length: 10 }, (_, i) => ({ id: `earlier-${i}`, text: "Earlier sample message." })),
                ...rows(),
              ]);
            }
          }}
          keyExtractor={(m) => m.id}
          ref={(h) => (handle = h)}
          initialPosition={saved() ?? "end"}
          testID="viewport"
          onPositionChange={(s) => position.set(s.position)}
        >
          {(m) => (
            <View class={layoutClass3} testID={m().id}>
              <Text>{m().text}</Text>
            </View>
          )}
        </MessageScroller>
      </If>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Restore reading position">
    <Example />
  </Window>
));

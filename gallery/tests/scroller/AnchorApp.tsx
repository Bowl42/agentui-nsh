// Wraps MessageScroller with sent-message anchors and a streaming reply to test reserved space.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, MessageScroller, Text, type MessageScrollerHandle } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const toolbarClass = "flex-row gap-2 p-2";
const rowClass = "p-3";
function Example() {
  const rows = signal(Array.from({ length: 20 }, (_, i) => ({ id: `sample-${i}`, height: 64 })));
  const anchor = signal<string | undefined>(undefined);
  let handle: MessageScrollerHandle | undefined;
  let sent = 0;
  const send = () => {
    const id = `sent-${++sent}`;
    rows.set([...rows(), { id, height: 64 }, { id: `reply-${sent}`, height: 32 }]);
    anchor.set(id);
  };
  return (
    <View class={rootClass}>
      <View class={toolbarClass}>
        <Button onPress={send}>Send</Button>
        <Button
          onPress={() => rows.set(rows().map((row) => (row.id === `reply-${sent}` ? { ...row, height: 192 } : row)))}
        >
          Grow
        </Button>
        <Button onPress={() => rows.set(rows().map((row) => ({ ...row })))}>Rebuild</Button>
        <Button onPress={() => handle?.scrollToEnd()}>End</Button>
      </View>
      <MessageScroller
        each={rows()}
        keyExtractor={(row) => row.id}
        scrollAnchor={anchor()}
        estimatedItemSize={64}
        ref={(ref) => (handle = ref)}
        testID="viewport"
      >
        {(row) => (
          <View class={rowClass} style={{ height: row().height }} testID={row().id}>
            <Text>{row().id}</Text>
          </View>
        )}
      </MessageScroller>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Sent message anchor">
    <Example />
  </Window>
));

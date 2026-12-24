// Wraps ComposerTakeover and a streaming native list to exercise request-driven viewport changes.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerTakeover } from "agentui-nsh";
import { Button, Text, MessageScroller, type MessageScrollerState } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const requestClass = "h-40 p-4";
const composerClass = "h-12";
const rowClass = "p-4";
function App() {
  const pending = signal(false);
  const turn = signal(0);
  const rows = signal(
    Array.from({ length: 60 }, (_, i) => ({ id: String(i), text: `Acme ${i}\n` + "Sample reply.\n".repeat(8) })),
  );
  const state = signal<MessageScrollerState | null>(null);
  const grow = () =>
    rows.set(
      rows().map((row, i) => (i === rows().length - 1 ? { ...row, text: row.text + "More output.\n".repeat(4) } : row)),
    );
  return (
    <View class={rootClass}>
      <Text>{`distance ${state()?.distance ?? -1}`}</Text>
      <Button
        onPress={() => {
          pending.set(true);
          grow();
        }}
      >
        Request
      </Button>
      <MessageScroller each={rows()} keyExtractor={(row) => row.id} onPositionChange={state.set} testID="viewport">
        {(row) => (
          <View class={rowClass}>
            <Text>{row().text}</Text>
          </View>
        )}
      </MessageScroller>
      <ComposerTakeover
        holdWhileTyping={false}
        request={
          pending() ? (
            <View class={requestClass}>
              <Button
                onPress={() => {
                  pending.set(false);
                  turn.set(turn() + 1);
                  grow();
                }}
              >
                Allow once
              </Button>
            </View>
          ) : undefined
        }
      >
        <View class={composerClass}>
          <Text>{`Completed ${turn()}`}</Text>
        </View>
      </ComposerTakeover>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Takeover scrolling">
    <App />
  </Window>
));

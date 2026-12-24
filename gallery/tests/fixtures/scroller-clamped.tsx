// Wraps real Clamp rows to exercise measurement while scrolling past newly mounted questions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Clamp } from "agentui-nsh";
import { Text, MessageScroller, type MessageScrollerState } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const rowClass = "p-4";
const statusClass = "h-4 overflow-hidden";
function App() {
  const rows = Array.from({ length: 160 }, (_, i) => ({
    id: String(i),
    text: `Question ${i}\n` + "Acme sample question with ordinary words.\n".repeat(30 + (i % 7)),
  }));
  const state = signal<MessageScrollerState | null>(null);
  return (
    <View class={rootClass}>
      <Text class={statusClass}>{`position ${state()?.position?.id ?? ""}`}</Text>
      <MessageScroller each={rows} keyExtractor={(row) => row.id} testID="viewport" onPositionChange={state.set}>
        {(row) => (
          <View class={rowClass}>
            <Clamp lines={6}>{row().text}</Clamp>
          </View>
        )}
      </MessageScroller>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Clamped questions">
    <App />
  </Window>
));

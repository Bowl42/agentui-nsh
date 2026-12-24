// Wraps jump controls with source labels and a long secondary summary.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  MessageScroller,
  MessageScrollerButton,
  Text,
  type MessageScrollerHandle,
  type MessageScrollerState,
} from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const controlsClass = "items-center gap-2";
const focusClass = "focus:bg-muted";
const rowClass = "h-20 p-4";
function App() {
  const items = Array.from({ length: 40 }, (_, i) => i);
  const handle = signal<MessageScrollerHandle | undefined>(undefined);
  const state = signal<MessageScrollerState | null>(null);
  return (
    <View class={rootClass}>
      <View class={controlsClass} testID="controls">
        <MessageScrollerButton
          scroller={handle()}
          state={state()}
          direction="start"
          labels={{ scrollToStart: "First message" }}
        />
        <MessageScrollerButton
          scroller={handle()}
          state={state()}
          summary="3 queued · acme is waiting · a question needs an answer"
          labels={{ scrollToEnd: "Latest message" }}
        />
      </View>
      <MessageScroller
        class={focusClass}
        each={items}
        keyExtractor={(id) => String(id)}
        ref={handle.set}
        onPositionChange={state.set}
        testID="viewport"
      >
        {(item) => (
          <View class={rowClass}>
            <Text>{`Message ${item()}`}</Text>
          </View>
        )}
      </MessageScroller>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Jump controls">
    <App />
  </Window>
));

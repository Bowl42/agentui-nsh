// Wraps native recycling rows to exercise agentui nested-part navigation.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Text, MessageScroller, MessageScrollerPart, type MessageScrollerHandle } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const partClass = "h-20 p-4";
function App() {
  let scroller: MessageScrollerHandle;
  return (
    <View class={rootClass}>
      <Button onPress={() => scroller.scrollToMessage("row-20", { highlight: true })}>Highlight</Button>
      <Button onPress={() => scroller.scrollToMessage("row-20", { part: "step-9" })}>Step 9</Button>
      <Button onPress={() => scroller.scrollToMessage("row-5", { part: "step-2" })}>Other part</Button>
      <MessageScroller
        each={Array.from({ length: 40 }, (_, i) => `row-${i}`)}
        keyExtractor={(id) => id}
        ref={(h) => {
          scroller = h;
        }}
        testID="viewport"
      >
        {(item, _index, handle) => (
          <View>
            <Each of={Array.from({ length: 12 }, (_, i) => i + 1)}>
              {(step) => (
                <MessageScrollerPart
                  scroller={handle}
                  messageId={item()}
                  part={`step-${step()}`}
                  class={partClass}
                  testID={`${item()}:step-${step()}`}
                >
                  <Text>{`${item()} step ${step()}`}</Text>
                </MessageScrollerPart>
              )}
            </Each>
          </View>
        )}
      </MessageScroller>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Part jumps">
    <App />
  </Window>
));

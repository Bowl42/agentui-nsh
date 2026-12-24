// Runs useFollowEnd against native Scroll, distinguishing programmatic movement from input intent.
import { mount, Scroll, signal, View, type ScrollRef } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Text, useFollowEnd } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const toolbarClass = "flex-row gap-2";
const viewportClass = "flex-1";
function App() {
  const follow = useFollowEnd();
  const lines = signal(80);
  let scroll: ScrollRef;
  return (
    <View class={rootClass}>
      <View class={toolbarClass}>
        <Button onPress={() => scroll.scrollTo({ y: 100, animated: false })}>Programmatic up</Button>
        <Button onPress={() => lines.set(lines() + 10)}>Grow</Button>
        <Button onPress={follow.scrollToEnd}>End</Button>
      </View>
      <Text>{follow.atEnd() ? "Following" : "Reading"}</Text>
      <Scroll
        class={viewportClass}
        testID="viewport"
        ref={(node) => {
          scroll = node;
          follow.ref(node);
        }}
        onLayout={follow.onLayout}
        onScroll={follow.onScroll}
        onWheel={follow.onWheel}
        onKeyDown={follow.onKeyDown}
        onScrollDragStart={follow.onScrollDragStart}
        onScrollDragEnd={follow.onScrollDragEnd}
      >
        <View onLayout={follow.onContentLayout}>
          <Text>{"Acme sample line\n".repeat(lines())}</Text>
          <Text testID="end">End marker</Text>
        </View>
      </Scroll>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Following intent">
    <App />
  </Window>
));

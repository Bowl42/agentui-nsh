// Gallery states for use-follow-end, using made-up sample content.
import { Scroll, signal, View } from "nsh";
import { Button, Text, useFollowEnd } from "agentui-nsh/ui";
import { FloatingButton } from "agentui-nsh";
import { type Page } from "../page";

const layoutClass1 = "gap-3";
const layoutClass2 = "h-64 border border-border rounded-(--radius-xl)";
const layoutClass3 = "p-3";
function Example() {
  const count = signal(30);
  const follow = useFollowEnd();
  return (
    <View class={layoutClass1}>
      <Button onPress={() => count.set(count() + 10)}>Append output</Button>
      <Scroll
        testID="inner-scroll"
        class={layoutClass2}
        ref={follow.ref}
        onScroll={follow.onScroll}
        onWheel={follow.onWheel}
        onScrollDragStart={follow.onScrollDragStart}
        onScrollDragEnd={follow.onScrollDragEnd}
        onLayout={follow.onLayout}
        onKeyDown={follow.onKeyDown}
      >
        <View class={layoutClass3} onLayout={follow.onContentLayout}>
          <Text mono>{Array.from({ length: count() }, (_, i) => `Sample output ${i + 1}`).join("\n")}</Text>
        </View>
      </Scroll>
      <FloatingButton visible={!follow.atEnd()} onPress={follow.scrollToEnd} icon="ArrowDown02">
        Jump to end
      </FloatingButton>
    </View>
  );
}
export const page: Page = { id: "use-follow-end", title: "Follow end", group: "ui", render: () => <Example /> };

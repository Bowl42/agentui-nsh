// Wraps Scroll with useFollowEnd to verify agentui end following and reading anchors.
import { mount, Scroll, View, type Bounds } from "nsh";
import { Window } from "nsh/desktop";
import { useFollowEnd } from "agentui-nsh/ui";
import { MessageBody, Shell, track, type ViewProps } from "./shell";

const layoutClass1 = "flex-1";
function Conversation(props: ViewProps) {
  const guard = track();
  const follow = useFollowEnd();
  let y = 0;
  let contentHeight = 0;
  let height = 0;
  const frames = new Map<string, Bounds>();
  const anchor = () => {
    for (const m of props.conversation.messages()) {
      const frame = frames.get(m.id);
      if (frame && frame.origin.y <= y && frame.origin.y + frame.size.height > y)
        return { id: m.id, offset: y - frame.origin.y };
    }
    return null;
  };
  const report = guard(() => {
    const at = anchor();
    props.report({
      anchor: at?.id ?? null,
      offset: at?.offset ?? null,
      distance: contentHeight - height - y,
      y,
      contentHeight,
      following: follow.atEnd(),
    });
  });
  props.register({ anchor, toEnd: follow.scrollToEnd, change: (fn) => fn() });
  return (
    <Scroll
      testID="viewport"
      class={layoutClass1}
      ref={follow.ref}
      onKeyDown={follow.onKeyDown}
      onWheel={follow.onWheel}
      onScrollDragStart={follow.onScrollDragStart}
      onScrollDragEnd={follow.onScrollDragEnd}
      onScroll={(e) => {
        follow.onScroll(e);
        y = e.offset.y;
        height = e.size.height;
        contentHeight = e.contentSize.height;
        report();
      }}
      onLayout={(e) => {
        height = e.bounds.size.height;
        follow.onLayout(e);
        report();
      }}
    >
      <View
        onLayout={(e) => {
          contentHeight = e.bounds.size.height;
          follow.onContentLayout(e);
          report();
        }}
      >
        <Each of={props.conversation.messages()}>
          {(m) => (
            <View
              testID={m().id}
              onLayout={(e) => {
                frames.set(m().id, e.bounds);
                follow.onItemLayout(m().id, e.bounds);
              }}
            >
              <MessageBody message={m} narrow={props.narrow} />
            </View>
          )}
        </Each>
      </View>
    </Scroll>
  );
}
mount(() => (
  <Window id="main" title="Follow end regression">
    <Shell view={Conversation} title="Follow end" />
  </Window>
));

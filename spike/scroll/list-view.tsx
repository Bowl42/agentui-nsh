// The conversation in a virtualized <List>: following and keeping the
// reading position are the list's own (maintainVisibleContentPosition, or
// alignment="bottom"); the app only reads where it is.
import { List, type ListRef, type ScrollEvent, View } from "nsh";
import { MessageBody, track, type ViewProps } from "./shell";

const threshold = 24;

export function ListView(props: ViewProps & { mode: "follow" | "bottom"; keepAtStart?: boolean }) {
  const guard = track();
  const messages = props.conversation.messages;
  let list!: ListRef;
  let anchor: { id: string; offset: number } | null = null;
  let following = true;
  let lastY = 0;
  let distance = 0;
  let y = 0;
  let contentHeight = 0;

  const measure = async () => {
    const at = await list.measureScrollPosition();
    // The view may have gone while the answer was on its way.
    guard(() => {
      const m = at ? messages()[at.index] : undefined;
      anchor = m && at ? { id: m.id, offset: at.offset } : null;
      props.report({
        anchor: anchor?.id ?? null,
        offset: anchor ? Math.round(anchor.offset) : null,
        y: Math.round(y),
        contentHeight: Math.round(contentHeight),
        distance: Math.round(distance),
        following,
      });
    })();
  };

  const onScroll = guard((e: ScrollEvent) => {
    y = e.offset.y;
    contentHeight = e.contentSize.height;
    distance = contentHeight - e.size.height - y;
    const down = y >= lastY;
    lastY = y;
    if (distance <= threshold) {
      if (down) following = true;
    } else if (!(following && down)) following = false;
    void measure();
  });

  props.register({
    anchor: () => anchor,
    change(fn) {
      fn();
      void measure();
    },
    toEnd() {
      following = true;
      list.scrollToEnd({ animated: false });
    },
  });

  return (
    <List
      ref={list}
      testID="viewport"
      each={messages()}
      keyExtractor={(m) => m.id}
      estimatedItemSize={120}
      initialScrollAtEnd
      alignment={props.mode === "bottom" ? "bottom" : undefined}
      maintainVisibleContentPosition={
        props.mode === "follow" ? { autoscrollToBottomThreshold: threshold } : undefined
      }
      // In the spike, history comes from the shell's Prepend button; in the
      // port the loader goes here. Having a handler is also what keeps the
      // rows in place when rows are prepended while the list is at its very
      // start (without one, the new rows show, as in a browser).
      onLoadMoreAtStart={props.keepAtStart === false ? undefined : () => {}}
      onScroll={onScroll}
      onLayout={guard(() => void measure())}
      style={{ flex: 1 }}
    >
      {(m) => (
        <View testID={m().id}>
          <MessageBody message={m} narrow={props.narrow} />
        </View>
      )}
    </List>
  );
}

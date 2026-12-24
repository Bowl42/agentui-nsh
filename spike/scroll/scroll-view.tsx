// The conversation in a <Scroll>: every message mounted, following and
// reading position kept by the app.
//
// Two ways to keep the place when the app changes the data:
// - "layout": after the change is laid out (onLayout), scroll by the
//   difference. One batch later than the change itself.
// - "reveal": in the same turn as the change, reveal a marker placed where
//   the viewport starts (or the end), so the scroll goes out with the
//   change's own layout.
// Changes the app does not make (a window resize rewrapping text) always
// take the "layout" path.
import { type Bounds, Scroll, type ScrollEvent, type ScrollRef, signal, View, type ViewRef } from "nsh";
import type { Message } from "./data";
import { MessageBody, track, type ViewProps } from "./shell";

const threshold = 24;

export function ScrollView(props: ViewProps & { strategy: "layout" | "reveal" }) {
  const guard = track();
  const messages = props.conversation.messages;
  let scroller!: ScrollRef;
  let end!: ViewRef;
  const frames = new Map<string, { top: number; height: number }>();
  const markers = new Map<string, ViewRef>();
  const marker = signal<{ id: string; top: number } | null>(null);

  let y = 0;
  let lastY = 0;
  let viewHeight = 0;
  let contentHeight = 0;
  let following = true;
  /** The reader's place while not following: kept across height changes. */
  let reading: { id: string; offset: number } | null = null;
  let corrections = 0;
  let reveals = 0;

  const anchorAt = (at: number) => {
    for (const m of messages()) {
      const f = frames.get(m.id);
      if (f && f.top + f.height > at) return { id: m.id, offset: at - f.top };
    }
    return null;
  };

  const report = () => {
    const a = anchorAt(y);
    props.report({
      anchor: a?.id ?? null,
      offset: a ? Math.round(a.offset) : null,
      y: Math.round(y),
      contentHeight: Math.round(contentHeight),
      distance: Math.round(contentHeight - viewHeight - y),
      following,
      corrections,
      reveals,
    });
  };

  const scrollTo = (target: number) => {
    const max = Math.max(0, contentHeight - viewHeight);
    const next = Math.min(max, Math.max(0, target));
    if (Math.abs(next - y) <= 0.5) return false;
    y = next;
    lastY = next;
    scroller.scrollTo({ y: next, animated: false });
    return true;
  };

  // After a layout: keep the end, or the reader's place.
  let pending = false;
  const settle = () => {
    if (pending) return;
    pending = true;
    queueMicrotask(
      guard(() => {
        pending = false;
        if (following) {
          if (scrollTo(contentHeight - viewHeight)) corrections++;
        } else if (reading) {
          const f = frames.get(reading.id);
          if (f && scrollTo(f.top + reading.offset)) corrections++;
        }
        report();
      }),
    );
  };

  const onScroll = guard((e: ScrollEvent) => {
    y = e.offset.y;
    viewHeight = e.size.height;
    contentHeight = e.contentSize.height;
    const down = y >= lastY;
    lastY = y;
    const distance = contentHeight - viewHeight - y;
    if (distance <= threshold) {
      if (down) following = true;
    } else if (!(following && down)) {
      following = false;
    }
    if (!following) reading = anchorAt(y);
    report();
  });

  props.register({
    anchor: () => (following ? anchorAt(y) : (reading ?? anchorAt(y))),
    change(fn) {
      if (props.strategy === "layout") return fn();
      if (following) {
        fn();
        end.reveal({ vertical: "end", animated: false });
        reveals++;
        return;
      }
      const a = reading ?? anchorAt(y);
      if (!a) return fn();
      marker.set({ id: a.id, top: a.offset });
      fn();
      markers.get(a.id)?.reveal({ vertical: "start", animated: false });
      reveals++;
    },
    toEnd() {
      following = true;
      reading = null;
      end.reveal({ vertical: "end", animated: false });
    },
  });

  // Open at the end, with the first layout.
  queueMicrotask(guard(() => end.reveal({ vertical: "end", animated: false })));

  const Row = (row: { message: () => Message }) => {
    const id = () => row.message().id;
    return (
      <View
        testID={id()}
        onLayout={guard(({ bounds }: { bounds: Bounds }) => {
          frames.set(id(), { top: bounds.origin.y, height: bounds.size.height });
          settle();
        })}
      >
        <MessageBody message={row.message} narrow={props.narrow} />
        <View
          ref={(r: ViewRef) => markers.set(id(), r)}
          style={{ position: "absolute", pointerEvents: "none", left: 0, width: 1, height: 1, top: marker()?.id === id() ? marker()!.top : 0 }}
        />
      </View>
    );
  };

  return (
    <Scroll
      ref={scroller}
      testID="viewport"
      style={{ flex: 1 }}
      onScroll={onScroll}
      onLayout={guard(({ bounds }: { bounds: Bounds }) => {
        viewHeight = bounds.size.height;
        settle();
      })}
    >
      <View
        onLayout={guard(({ bounds }: { bounds: Bounds }) => {
          contentHeight = bounds.size.height;
          settle();
        })}
      >
        <Each of={messages()}>{(m) => <Row message={m} />}</Each>
        <View ref={end} style={{ height: 1 }} />
      </View>
    </Scroll>
  );
}

// Wraps MessageScroller in a native test window to verify conversation anchoring.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MessageScroller, type MessageScrollerHandle, type MessageScrollerPosition } from "agentui-nsh/ui";
import { MessageBody, Shell, track, type ViewProps } from "./shell";
function Conversation(props: ViewProps) {
  const guard = track();
  let handle: MessageScrollerHandle;
  let anchor: MessageScrollerPosition | null = null;
  return (
    <MessageScroller
      each={props.conversation.messages()}
      keyExtractor={(m) => m.id}
      testID="viewport"
      ref={(h) => {
        handle = h;
        props.register({
          anchor: () => anchor,
          toEnd: () => h.scrollToEnd(),
          change: (fn) => {
            fn();
            void handle.measureScrollPosition();
          },
        });
      }}
      onPositionChange={guard((state) => {
        anchor = state.position;
        props.report({
          anchor: anchor?.id ?? null,
          offset: anchor?.offset ?? null,
          following: state.atEnd,
          distance: state.distance,
          y: state.scrollOffset,
          contentHeight: state.contentHeight,
        });
      })}
    >
      {(m) => (
        <View testID={m().id}>
          <MessageBody message={m} narrow={props.narrow} />
        </View>
      )}
    </MessageScroller>
  );
}
mount(() => (
  <Window id="main" title="Message scroller regression">
    <Shell view={Conversation} title="Message scroller" />
  </Window>
));

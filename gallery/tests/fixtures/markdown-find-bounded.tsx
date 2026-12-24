import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, CodeBlock, MessageScroller, type MessageScrollerHandle } from "agentui-nsh/ui";

const code = Array.from({ length: 5000 }, (_, i) => `const value = ${i};`).join("\n");
mount(() => {
  let handle: MessageScrollerHandle;
  const line = signal<number | undefined>(undefined);
  return (
    <Window id="main" title="Bounded code">
      <View class="flex-1">
        <Button
          onPress={() => {
            handle.scrollToMessage("code");
            line.set(2999);
          }}
        >
          Find line
        </Button>
        <MessageScroller
          each={["start", "code", "tail"]}
          keyExtractor={(id) => id}
          ref={(value) => (handle = value)}
          testID="conversation"
          initialPosition="start"
          autoScroll={false}
        >
          {(id) => (
            <If when={id() === "code"} else={<View class="h-[400px]" />}>
              <View testID="reply">
                <CodeBlock testID="bounded" value={code} maxHeight={300} lineNumbers revealLine={line()} />
              </View>
            </If>
          )}
        </MessageScroller>
      </View>
    </Window>
  );
});

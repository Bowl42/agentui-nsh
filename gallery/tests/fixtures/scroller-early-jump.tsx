// Exercises an agentui message jump from ref assignment before native rows are measured.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MessageScroller, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const rowClass = "p-3";
const rows = Array.from({ length: 100 }, (_, i) => ({
  id: `sample-${i}`,
  text: "Acme sample line\n".repeat(1 + (i % 30)),
}));
mount(() => (
  <Window id="main" title="Jump before measurement">
    <View class={rootClass}>
      <MessageScroller
        each={rows}
        keyExtractor={(row) => row.id}
        ref={(handle) => handle.scrollToMessage("sample-50", { offset: 17 })}
        testID="viewport"
      >
        {(row) => (
          <View testID={row().id} class={rowClass}>
            <Text>{row().text}</Text>
          </View>
        )}
      </MessageScroller>
    </View>
  </Window>
));

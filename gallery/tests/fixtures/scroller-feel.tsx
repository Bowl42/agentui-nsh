// Wraps native List with tall unnamed rows to exercise agentui jumps, rebuilds and reading anchors.
import { LayoutAnimation, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, MessageScroller, Text, type MessageScrollerHandle, type MessageScrollerState, motion, ease } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
const toolbarClass = "flex-row flex-wrap gap-1";
const rowClass = "p-3";
const statusClass = "h-4 max-h-4 shrink-0 overflow-hidden";
const make = (i: number) => ({ key: `row-${i}`, text: `Acme row ${i}\n` + "Sam inspects the sample.\n".repeat(40) });
function App() {
  const items = signal(Array.from({ length: 80 }, (_, i) => make(i)));
  const auto = signal(true);
  const state = signal<MessageScrollerState | null>(null);
  const prependDistance = signal<number | null>(null);
  let armedOffset: number | null = null;
  const onPositionChange = (next: MessageScrollerState) => {
    state.set(next);
    if (armedOffset === null || armedOffset - next.scrollOffset < 150) return;
    const distance = armedOffset - next.scrollOffset;
    armedOffset = null;
    prependDistance.set(distance);
    items.set([...Array.from({ length: 100 }, (_, i) => make(i - 100)), ...items()]);
  };
  let handle: MessageScrollerHandle;
  return (
    <View class={rootClass}>
      <View class={toolbarClass} testID="toolbar">
        <Button
          onPress={() => {
            prependDistance.set(null);
            armedOffset = state()?.scrollOffset ?? null;
          }}
        >
          Prepend during scroll
        </Button>
        <Button onPress={() => handle.scrollToMessage("row-40", { offset: 80 })}>Middle</Button>
        <Button onPress={() => handle.scrollToStart()}>Start</Button>
        <Button onPress={() => handle.focus()}>Focus viewport</Button>
        <Button onPress={() => handle.scrollToEnd()}>End</Button>
        <Button
          onPress={() => {
            auto.set(false);
            handle.scrollToEnd();
          }}
        >
          Hold end
        </Button>
        <Button
          onPress={() => {
            LayoutAnimation.configureNext({ duration: motion.size, update: { type: "bezier", bezier: [...ease.ui] } });
            items.set(
              items().map((m) => (m.key === "row-40" ? { ...m, text: m.text + "Expanded sample\n".repeat(20) } : m)),
            );
          }}
        >
          Animated grow
        </Button>
        <Button
          onPress={() => {
            handle.scrollToEnd();
            items.set(items().map((m) => ({ ...m })));
          }}
        >
          End and rebuild
        </Button>
        <Button
          onPress={() =>
            items.set(
              items().map((m, i) =>
                i === items().length - 1 ? { ...m, text: m.text + "More sample text.\n".repeat(10) } : m,
              ),
            )
          }
        >
          Grow
        </Button>
        <Button onPress={() => items.set([...Array.from({ length: 100 }, (_, i) => make(i - 100)), ...items()])}>
          Prepend
        </Button>
        <Button
          onPress={() => items.set(items().map((m) => (m.key === "row-39" ? { ...m, text: "Folded sample" } : m)))}
        >
          Fold above
        </Button>
        <Button
          onPress={() => items.set(items().map((m) => (m.key === "row-40" ? { ...m, text: "Collapsed sample" } : m)))}
        >
          Clamp current
        </Button>
      </View>
      <Text
        class={statusClass}
      >{`state ${JSON.stringify({ ...state(), prependDistance: prependDistance(), itemCount: items().length })}`}</Text>
      <MessageScroller
        autoScroll={auto()}
        each={items()}
        keyExtractor={(m) => m.key}
        testID="viewport"
        ref={(h) => {
          handle = h;
        }}
        onPositionChange={onPositionChange}
      >
        {(item) => (
          <View class={rowClass} testID={item().key}>
            <Text>{item().text}</Text>
          </View>
        )}
      </MessageScroller>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Scroller feel">
    <App />
  </Window>
));

// Exercises data search through recycled rows and streaming without a new jump.
import { signal, View } from "nsh";
import { ConversationFind, SearchHighlight } from "agentui-nsh";
import { Button, MessageScroller, Text, type MessageScrollerHandle } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { root: "gap-3", list: "h-64", row: "p-3 gap-2 h-24" };
export const page: Page = {
  id: "conversation-find",
  title: "Conversation Find",
  group: "components",
  render: () => {
    const items = signal(
      Array.from({ length: 30 }, (_, i) => ({
        id: `message-${i}`,
        text: i % 10 === 0 ? `acme result ${i}` : `Message ${i}`,
      })),
    );
    const query = signal(""),
      revealed = signal(""),
      closed = signal(0);
    let scroller: MessageScrollerHandle | undefined;
    return (
      <View class={classes.root}>
        <ConversationFind
          items={items()}
          scroller={scroller}
          onMatchChange={(_, q) => query.set(q)}
          onReveal={(m) => revealed.set(m.id)}
          onClose={() => {
            closed.set(closed() + 1);
            scroller?.focus();
          }}
        />
        <Button
          testID="stream-search"
          onPress={() => items.set([...items(), { id: "streamed", text: "acme streamed" }])}
        >
          Stream result
        </Button>
        <Button
          testID="prepend-search"
          onPress={() => items.set([{ id: "earlier", text: "acme earlier" }, ...items()])}
        >
          Prepend result
        </Button>
        <Text testID="found-message">{revealed()}</Text>
        <Text testID="closed-search">{String(closed())}</Text>
        <View class={classes.list} testID="find-viewport">
          <MessageScroller
            ref={(r) => (scroller = r)}
            each={items()}
            keyExtractor={(i) => i.id}
            initialPosition="start"
            autoScroll={false}
          >
            {(item) => (
              <View class={classes.row} testID={`find-row:${item().id}`}>
                <SearchHighlight terms={query() ? [query()] : []}>{item().text}</SearchHighlight>
              </View>
            )}
          </MessageScroller>
        </View>
      </View>
    );
  },
};

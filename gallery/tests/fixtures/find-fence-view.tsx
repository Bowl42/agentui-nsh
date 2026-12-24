// Connects conversation source search to a folded Markdown fence after the enclosing row jump.
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationFind, Markdown, type ConversationMatch } from "agentui-nsh";
import { MessageScroller, type MessageScrollerHandle } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const source =
  "Generated:\n\n```ts\n" +
  Array.from(
    { length: 5000 },
    (_, i) => `export const value${i + 1} = ${i + 1}${i === 2999 ? " // amberneedle" : ""}`,
  ).join("\n") +
  "\n```";
export function mountFence(mode: "first" | "reply" | "header" | "tail" | "far") {
  const single = mode === "tail" || mode === "far";
  const code = single ? source.replace("amberneedle", "z") : source;
  const items = [{ id: "reply", text: code }];
  const rows = (prefix: string, count: number) =>
    Array.from({ length: count }, (_, i) => ({ id: `${prefix}-${i}`, text: `Message ${i}` }));
  if (mode === "far") items.unshift(...rows("before", 60));
  if (single) items.push(...rows("after", 120));
  if (mode === "reply") items.unshift({ id: "prompt", text: "Show the generated code." });
  mount(() => {
    const match = signal<ConversationMatch | null>(null);
    const handle = signal<MessageScrollerHandle | undefined>(undefined);
    return (
      <Window id="main" title="Find folded code">
        <View class={rootClass} testID={`navigation-${code.slice(match()?.start ?? 0, match()?.end ?? 0)}`}>
          <ConversationFind
            defaultOpen
            items={items}
            scroller={handle()}
            onNavigate={match.set}
            onClose={() => match.set(null)}
          />
          <MessageScroller
            each={items}
            header={mode === "header" ? <Text>Conversation</Text> : undefined}
            keyExtractor={(item) => item.id}
            ref={handle.set}
            initialPosition="start"
            testID="conversation"
            autoScroll={false}
          >
            {(item) => (
              <If
                when={item().id === "reply"}
                else={
                  <View testID={item().id} class="h-[200px]">
                    <Text>{item().text}</Text>
                  </View>
                }
              >
                <Markdown testID="markdown" findMatch={match()?.id === "reply" ? match() : null}>
                  {code}
                </Markdown>
              </If>
            )}
          </MessageScroller>
        </View>
      </Window>
    );
  });
}

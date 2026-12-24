// Gallery states for message-scroller, using made-up sample content.
import { signal, View } from "nsh";
import {
  Button,
  MessageScroller,
  MessageScrollerButton,
  Text,
  type MessageScrollerHandle,
  type MessageScrollerState,
} from "agentui-nsh/ui";
import type { Page } from "../page";

const layoutClass1 = "gap-3";
const layoutClass2 = "flex-row gap-2";
const layoutClass3 = "h-96 border border-border rounded-(--radius-xl) overflow-hidden";
const layoutClass4 = "px-4 py-3";
function Example() {
  const messages = signal(
    Array.from({ length: 60 }, (_, i) => ({
      id: `acme-${i}`,
      text: `Message ${i + 1}: ${"Sample output from acme. ".repeat(1 + (i % 5))}`,
    })),
  );
  const state = signal<MessageScrollerState | null>(null);
  const sentAnchor = signal<string | undefined>(undefined);
  let handle: MessageScrollerHandle | undefined;
  const prepend = () =>
    messages.set([
      ...Array.from({ length: 10 }, (_, i) => ({
        id: `earlier-${messages().length}-${i}`,
        text: "Earlier sample message.",
      })),
      ...messages(),
    ]);
  return (
    <View class={layoutClass1}>
      <View class={layoutClass2}>
        <Button
          onPress={() => messages.set([...messages(), { id: `new-${messages().length}`, text: "New sample reply." }])}
        >
          Append
        </Button>
        <Button
          variant="outline"
          onPress={() => {
            const all = messages();
            messages.set([
              ...all.slice(0, -1),
              { ...all[all.length - 1], text: all[all.length - 1].text + " Streaming sample output." },
            ]);
          }}
        >
          Stream
        </Button>
        <Button
          variant="outline"
          onPress={() => {
            const id = `sent-${messages().length}`;
            messages.set([...messages(), { id, text: "A newly sent sample message." }]);
            sentAnchor.set(id);
          }}
        >
          Send anchor
        </Button>
        <Button variant="outline" onPress={prepend}>
          Prepend
        </Button>
        <Button variant="outline" onPress={() => handle?.scrollToEnd()}>
          Jump to end
        </Button>
      </View>
      <Text tone="muted">{state()?.atEnd ? "Following the end" : "Reading earlier messages"}</Text>
      <View class={layoutClass3}>
        <MessageScroller
          each={messages()}
          scrollAnchor={sentAnchor()}
          keyExtractor={(m) => m.id}
          ref={(h) => (handle = h)}
          onPositionChange={state.set}
        >
          {(m) => (
            <View class={layoutClass4}>
              <Text>{m().text}</Text>
            </View>
          )}
        </MessageScroller>
      </View>
      <MessageScrollerButton scroller={handle} state={state()} summary="Latest reply" />
      <Text tone="subtle">Scroll up to pause following. Earlier history keeps the visible message in place.</Text>
    </View>
  );
}
export const page: Page = { id: "message-scroller", title: "Message scroller", group: "ui", render: () => <Example /> };

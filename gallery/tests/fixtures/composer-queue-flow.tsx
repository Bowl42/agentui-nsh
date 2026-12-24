// The application owns queue insertion and immediate interruption.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerQueue, composerText, type ComposerValue, type QueuedMessage } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const items = signal<QueuedMessage[]>([
    { id: "one", text: "Update the notes" },
    { id: "two", text: "Run the tests" },
    { id: "three", text: "Tag the release" },
  ]);
  const value = signal<ComposerValue>([]),
    sent = signal("");
  return (
    <Window id="main" title="Queue flow">
      <View class="p-4 gap-4">
        <ComposerQueue
          items={items()}
          onReorder={(ids) => items.set(ids.map((id) => items().find((item) => item.id === id)!))}
        />
        <Composer
          value={value()}
          onValueChange={value.set}
          status="running"
          followUps
          followUp="queue"
          onSubmit={(next, options) => {
            const text = composerText(next);
            if (options.interrupt) sent.set(text);
            else items.set([...items(), { id: "new", text }]);
            value.set([]);
          }}
        />
        <Text>{`Sent: ${sent()}`}</Text>
        <Text>{`Order: ${items()
          .map((item) => item.id)
          .join(",")}`}</Text>
      </View>
    </Window>
  );
});

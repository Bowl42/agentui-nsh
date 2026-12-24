// Row hover/focus actions and attachment thumbnails use caller-owned queue updates.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerQueue, type QueuedMessage } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const items = signal<QueuedMessage[]>([
      {
        id: "first",
        text: "Use this mock",
        attachments: [
          { id: "image", name: "mock.png", kind: "image" },
          { id: "file", name: "notes.md" },
        ],
      },
      { id: "second", text: "Then open a review" },
      { id: "third", text: "Run the checks" },
    ]),
    sent = signal(""),
    edited = signal("");
  const messageAt = (position: number) => items()[position - 1]!.text;
  return (
    <Window id="main" title="Queue details">
      <View class="p-4 gap-4">
        <ComposerQueue
          items={items()}
          labels={{
            queued: (count) => `Waiting: ${count}`,
            select: (position) => `Select ${messageAt(position)}`,
            move: (position) => `Move ${messageAt(position)}`,
            editing: (position) => `Editing ${messageAt(position)}`,
            announceMoved: (position, count) => `Moved ${messageAt(position)} to ${position} of ${count}`,
          }}
          onEdit={(id) => edited.set(id)}
          onSendNow={(id) => {
            sent.set(id);
            items.set(items().filter((item) => item.id !== id));
          }}
          onRemove={(id) => items.set(items().filter((item) => item.id !== id))}
        />
        <Text>{`Sent: ${sent()}`}</Text>
        <Text>{`Edited: ${edited()}`}</Text>
      </View>
    </Window>
  );
});

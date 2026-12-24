// Demonstrates a caller-owned queue and editing through the same composer.
import { signal, View } from "nsh";
import {
  Composer,
  ComposerQueue,
  composerText,
  type ComposerValue,
  type QueuedMessage,
  type ComposerActions,
} from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
const classes = { root: "gap-4 max-w-192" };
const initial: QueuedMessage[] = [
  { id: "one", text: "Review the release notes" },
  { id: "two", text: "Run the tests" },
  { id: "three", text: "Compact conversation", editable: false, icon: "File01" },
  { id: "four", text: "Check the example", attachments: [{ id: "file", name: "notes.txt" }] },
];
const labels = { pause: "Pause queue", placeholder: "Add a follow-up", sent: "Sent now", order: "Order" };
export function QueueDemo() {
  const items = signal(initial);
  const value = signal<ComposerValue>([]);
  const editing = signal<string | null>(null);
  const paused = signal(false);
  const sent = signal("");
  let actions: ComposerActions | undefined;
  let sequence = 0;
  const remove = (id: string) => items.set(items().filter((item) => item.id !== id));
  return (
    <View class={classes.root}>
      <ComposerQueue
        items={items()}
        editing={editing()}
        paused={paused()}
        onResume={() => paused.set(false)}
        onClear={() => items.set([])}
        onRemove={remove}
        onSendNow={(id) => {
          sent.set(items().find((item) => item.id === id)?.text ?? "");
          remove(id);
        }}
        onReorder={(ids) => items.set(ids.map((id) => items().find((item) => item.id === id)!))}
        onUpdate={(id, text) => items.set(items().map((item) => (item.id === id ? { ...item, text } : item)))}
        onEdit={(id) => {
          editing.set(id);
          value.set([items().find((item) => item.id === id)!.text]);
          actions?.focus();
        }}
      />
      <Composer
        value={value()}
        onValueChange={value.set}
        followUps
        followUp="queue"
        status="running"
        editing={editing() !== null}
        onCancelEdit={() => {
          editing.set(null);
          value.set([]);
        }}
        actions={(next) => {
          actions = next;
        }}
        placeholder={labels.placeholder}
        onSubmit={(next, options) => {
          if (options.interrupt) {
            sent.set(composerText(next));
            value.set([]);
            return;
          }
          if (editing())
            items.set(items().map((item) => (item.id === editing() ? { ...item, text: composerText(next) } : item)));
          else {
            sequence += 1;
            items.set([...items(), { id: `new-${sequence}`, text: composerText(next) }]);
          }
          editing.set(null);
          value.set([]);
        }}
      />
      <Button onPress={() => paused.set(true)}>{labels.pause}</Button>
      <Text>{labels.sent + ": " + sent()}</Text>
      <Text>
        {labels.order +
          ": " +
          items()
            .map((item) => item.id)
            .join(",")}
      </Text>
    </View>
  );
}
export const page: Page = {
  id: "composer-queue",
  title: "Composer Queue",
  group: "components",
  render: () => <QueueDemo />,
};

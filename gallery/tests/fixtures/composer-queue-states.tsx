// Source command, sending and paused queue states with caller-owned callbacks.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerQueue, Composer, type QueuedMessage, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = {
  sending: "Begin sending",
  paused: "Pause",
  reason: "the last turn stopped with an error",
  edit: "Edited: ",
  sent: "Sent now: ",
  first: "Check the plan",
  command: "Compact conversation",
  last: "Run the tests",
};
mount(() => {
  const items = signal<QueuedMessage[]>([
    { id: "first", text: labels.first },
    { id: "command", text: labels.command, editable: false, icon: "Settings01" },
    { id: "last", text: labels.last },
  ]);
  const sending = signal(false),
    paused = signal(false),
    edit = signal(""),
    sent = signal(""),
    value = signal<ComposerValue>([]);
  return (
    <Window id="main" title="Queue states">
      <View class="p-4 gap-3">
        <ComposerQueue
          items={items()}
          sending={sending()}
          paused={paused()}
          pausedReason={labels.reason}
          onResume={() => paused.set(false)}
          onClear={() => items.set([])}
          onEdit={edit.set}
          onUpdate={(id) => edit.set(id)}
          onSendNow={sent.set}
          onRemove={(id) => items.set(items().filter((item) => item.id !== id))}
          // agentui offers the manager where the queue can be reordered (or is long).
          onReorder={() => {}}
        />
        <Composer value={value()} onValueChange={value.set} onSubmit={() => {}} />
        <Button onPress={() => sending.set(true)}>{labels.sending}</Button>
        <Button onPress={() => paused.set(true)}>{labels.paused}</Button>
        <Text>{labels.edit + edit()}</Text>
        <Text>{labels.sent + sent()}</Text>
      </View>
    </Window>
  );
});

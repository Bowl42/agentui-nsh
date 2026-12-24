// Native compact story fixture with a caller-owned idle voice control.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, composerText, ComposerShelf, type ComposerValue } from "agentui-nsh";
import { Button, IconButton, Text } from "agentui-nsh/ui";
const labels = {
  edit: "Edit",
  cancel: "Cancelled",
  attachment: "Attach sample",
  shelf: "Shelf",
  sandbox: "Working in a sandbox",
  voice: "Voice input",
  run: "Run",
  off: "Off",
  on: "On",
  enter: "Enter sends",
  sent: "Sent: ",
};
mount(() => {
  const value = signal<ComposerValue>([]);
  const running = signal(false);
  const oneLine = signal<boolean | undefined>(undefined);
  const enter = signal<boolean | undefined>(undefined);
  const sent = signal("");
  const editing = signal(false);
  const cancelled = signal(false);
  const shelf = signal(false);
  return (
    <Window id="main" title="Composer line">
      <View class="p-4 gap-2">
        <Composer
          editing={editing()}
          onCancelEdit={() => {
            editing.set(false);
            cancelled.set(true);
          }}
          labels={{ update: "Save" }}
          shelves={
            shelf() ? (
              <ComposerShelf>
                <Text>{labels.sandbox}</Text>
              </ComposerShelf>
            ) : undefined
          }
          value={value()}
          onValueChange={value.set}
          oneLine={oneLine()}
          submitOnEnter={enter()}
          status={running() ? "running" : "ready"}
          onStop={() => running.set(false)}
          voice={<IconButton icon="Mic01" label={labels.voice} onPress={() => {}} />}
          onSubmit={(next) => {
            sent.set(composerText(next));
            value.set([]);
          }}
        />
        <Button onPress={() => running.set(true)}>{labels.run}</Button>
        <Button onPress={() => oneLine.set(false)}>{labels.off}</Button>
        <Button onPress={() => oneLine.set(true)}>{labels.on}</Button>
        <Button onPress={() => enter.set(true)}>{labels.enter}</Button>
        <Button
          onPress={() => {
            editing.set(true);
            value.set(["Tag it"]);
          }}
        >
          {labels.edit}
        </Button>
        <Button onPress={() => value.set([{ type: "attachment", id: "notes", name: "notes.txt" }])}>
          {labels.attachment}
        </Button>
        <Button onPress={() => shelf.set(true)}>{labels.shelf}</Button>
        <Text>{cancelled() ? labels.cancel : ""}</Text>
        <Text>{labels.sent + sent()}</Text>
      </View>
    </Window>
  );
});

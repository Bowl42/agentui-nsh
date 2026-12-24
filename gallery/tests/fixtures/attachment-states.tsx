// Native attachment lifecycle fixture: caller controls state, component keeps the title.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";

const labels = { upload: "Upload", process: "Process", finish: "Finish", fail: "Fail", file: "notes.txt" };
mount(() => {
  const value = signal<ComposerValue>([
    { type: "attachment", id: "notes", name: labels.file, state: "uploading", progress: 0.64 },
  ]);
  const state = (next: "uploading" | "processing" | "done" | "error") =>
    value.set([{ type: "attachment", id: "notes", name: labels.file, state: next, detail: next }]);
  return (
    <Window id="main" title="Attachment states">
      <View class="p-4 gap-4">
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          onRetryAttachment={() => state("uploading")}
        />
        <Button onPress={() => state("uploading")}>{labels.upload}</Button>
        <Button onPress={() => state("processing")}>{labels.process}</Button>
        <Button onPress={() => state("done")}>{labels.finish}</Button>
        <Button onPress={() => state("error")}>{labels.fail}</Button>
      </View>
    </Window>
  );
});

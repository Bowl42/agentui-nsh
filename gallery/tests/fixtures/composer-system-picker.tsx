// The default picker uses the native file request and preserves its byte payload.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]),
    body = signal("");
  return (
    <Window id="main" title="File picker">
      <View class="p-4 gap-4">
        <Composer
          rich
          attachmentPlacement="inline"
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          accept="image/*,.PDF"
          onAddFiles={async (files) => {
            body.set((await Promise.all(files.map((file) => file.text()))).join("|"));
            return files.map((file, index) => ({ type: "attachment", id: `file-${index}`, name: file.name }));
          }}
        />
        <Text>{`Bytes: ${body()}`}</Text>
        <Text>{JSON.stringify(value())}</Text>
      </View>
    </Window>
  );
});

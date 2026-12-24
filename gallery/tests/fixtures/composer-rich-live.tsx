// Rich live dictation exercises native positions around text and mention atoms.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, composerText, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]);
  const sent = signal("");
  return (
    <Window id="main" title="Rich live dictation">
      <View class="p-4 gap-4">
        <Button
          onPress={() => value.set([{ type: "mention", id: "app", label: "app.ts", trigger: "@" }, " hello world"])}
        >
          Mention draft
        </Button>
        <Composer
          rich
          value={value()}
          onValueChange={value.set}
          onSubmit={(next) => {
            sent.set(JSON.stringify(next));
            value.set([]);
          }}
          voiceInput={{
            live: true,
            transcript: "Rename the helper",
            interim: "to sendFile",
            onStart: () => {},
            onFinish: () => "Rename the helper to sendFile",
          }}
        />
        <Text testID="draft">{composerText(value())}</Text>
        <Text testID="sent">{sent()}</Text>
      </View>
    </Window>
  );
});

// Sent history is caller-owned; the composer only recalls and edits its values.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue, composerText } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]);
  const sent = signal("");
  return (
    <Window id="main" title="History">
      <View class="p-4 gap-4">
        <Composer
          value={value()}
          onValueChange={value.set}
          history={[["Bump the version"], ["Run the checks"], ["Review the changes"]]}
          onSubmit={(v) => {
            sent.set(composerText(v));
            value.set([]);
          }}
        />
        <Text>{`Sent: ${sent()}`}</Text>
      </View>
    </Window>
  );
});

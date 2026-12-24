// Invented sentinel text exercises caller detection and replacement; no real credential is present.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const sentinel = "example-secret-sentinel";
mount(() => {
  const value = signal<ComposerValue>([`Use ${sentinel}`]),
    saved = signal(0);
  return (
    <Window id="main" title="Secret replacement">
      <View class="p-4 gap-4">
        <Button onPress={() => value.set(["```\n"])}>Code draft</Button>
        <Composer
          rich
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          detectSecret={(text) => (text.includes(sentinel) ? { text: sentinel, name: "EXAMPLE_KEY" } : null)}
          onSaveSecret={() => {
            saved.set(saved() + 1);
            return [{ type: "mention", trigger: "$", id: "secret:example", label: "EXAMPLE_KEY" }];
          }}
          onSubmit={() => {}}
        />
        <Text>{`Saved: ${saved()}`}</Text>
        <Text>{JSON.stringify(value())}</Text>
      </View>
    </Window>
  );
});
